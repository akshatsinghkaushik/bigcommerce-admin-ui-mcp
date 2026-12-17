//! Everything the app needs at runtime, and how it obtains each piece itself.
//!
//! Four dependencies, in the order they matter:
//!
//! 1. the manager binary, which ships inside the app bundle and is copied to the
//!    app's data directory on first run so an update can replace it;
//! 2. Chrome, which the manager drives. It cannot be installed silently on every
//!    platform, so the app detects it and opens the right page or names the right
//!    package;
//! 3. `llama-server`, from llama.cpp, beside the app or on PATH, else downloaded;
//! 4. the GGUF model, always downloaded, because it is 4.7 GB.
//!
//! Every check returns the same shape so the setup screen is one list rather than
//! four special cases.

use std::path::PathBuf;

use serde_json::{json, Value};

use crate::llama;

pub fn data_dir() -> PathBuf {
    llama::data_dir()
}

pub fn manager_binary() -> PathBuf {
    data_dir().join(if cfg!(windows) { "bigcommerce-manager.exe" } else { "bigcommerce-manager" })
}

/// Chrome, or Chromium, wherever this platform usually keeps it.
pub fn chrome_path() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("BC_CHROME") {
        let path = PathBuf::from(explicit);
        if path.exists() {
            return Some(path);
        }
    }
    let candidates: Vec<&str> = if cfg!(target_os = "macos") {
        vec![
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
        ]
    } else if cfg!(windows) {
        vec![
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        ]
    } else {
        vec!["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"]
    };
    for candidate in candidates {
        let path = PathBuf::from(candidate);
        if path.exists() {
            return Some(path);
        }
    }
    for name in ["google-chrome", "chromium", "chrome"] {
        if let Some(path) = which(name) {
            return Some(path);
        }
    }
    None
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for candidate in [dir.join(name), dir.join(format!("{name}.exe"))] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Where llama.cpp publishes builds for this platform.
fn llama_asset_hint() -> (&'static str, &'static str) {
    if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            ("llama-server", "macos-arm64")
        } else {
            ("llama-server", "macos-x64")
        }
    } else if cfg!(windows) {
        ("llama-server.exe", "win")
    } else {
        ("llama-server", "ubuntu")
    }
}

/// The Chrome install command or page for this platform, so the app can say
/// something actionable instead of "Chrome is missing".
fn chrome_hint() -> (&'static str, &'static str) {
    if cfg!(target_os = "macos") {
        ("brew install --cask google-chrome", "https://www.google.com/chrome/")
    } else if cfg!(windows) {
        ("winget install --id Google.Chrome", "https://www.google.com/chrome/")
    } else {
        ("sudo apt install google-chrome-stable", "https://www.google.com/chrome/")
    }
}

pub fn status() -> Value {
    let manager = manager_binary();
    let llama_bin = llama::server_binary();
    let chrome = chrome_path();
    let (_, chrome_url) = chrome_hint();
    let (_, llama_asset) = llama_asset_hint();
    json!({
        "platform": format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        "dataDir": data_dir().to_string_lossy(),
        "deps": [
            {
                "name": "manager",
                "ok": manager.exists(),
                "detail": manager.to_string_lossy(),
                "install": "built in",
                "note": "Ships inside the app bundle and is copied to the data directory on first run."
            },
            {
                "name": "chrome",
                "ok": chrome.is_some(),
                "detail": chrome.map(|p| p.to_string_lossy().to_string()).unwrap_or("not found".into()),
                "install": chrome_hint().0,
                "url": chrome_url,
                "note": "The manager drives a real Chrome. The app cannot install it silently on every platform."
            },
            {
                "name": "llama-server",
                "ok": llama_bin.exists(),
                "detail": llama_bin.to_string_lossy(),
                "install": format!("download the {llama_asset} build"),
                "note": "From llama.cpp. A llama-server on PATH is used instead of the app's copy."
            },
            {
                // The file name is fixed, so an older install keeps its 3B
                // under it. The size is what distinguishes the two.
                "name": "model",
                "ok": llama::model_size() >= llama::MODEL_MIN_BYTES,
                "detail": format!("{} ({} MB)", llama::model_path().to_string_lossy(),
                                  llama::model_size() / 1_000_000),
                "install": "download the GGUF",
                "note": "Qwen2.5 7B Instruct, about 4.7 GB, replaced from the model panel."
            }
        ]
    })
}

/// Install or repair one dependency. Chrome is the only one the app hands back
/// to the user, because a silent browser install is not something to do for them.
pub async fn install(kind: &str) -> Result<Value, String> {
    match kind {
        "manager" => {
            // The bundle carries the manager; make sure the data copy exists.
            let target = manager_binary();
            if target.exists() {
                return Ok(json!({ "ok": true, "message": "already installed" }));
            }
            if let Some(bundled) = bundled_manager() {
                if let Some(dir) = target.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                std::fs::copy(&bundled, &target).map_err(|e| e.to_string())?;
                make_executable(&target)?;
                return Ok(json!({ "ok": true, "message": format!("copied from {}", bundled.display()) }));
            }
            Err("the app bundle does not carry the manager binary; build it with `cargo build --release` in the repository root first".into())
        }
        "llama" => {
            let (_, asset_hint) = llama_asset_hint();
            let (tag, url) = llama::latest_server_asset_for(asset_hint).await?;
            let archive = data_dir().join("llama-server.zip");
            llama::Model::download(&url, &archive, |_, _| {}).await?;
            let unpacked = unpack(&archive)?;
            let (binary_name, _) = llama_asset_hint();
            let found = find_file(&unpacked, binary_name)
                .ok_or_else(|| format!("{tag} archive had no {binary_name}"))?;
            let target = data_dir().join(binary_name);
            std::fs::copy(&found, &target).map_err(|e| e.to_string())?;
            make_executable(&target)?;
            Ok(json!({ "ok": true, "message": format!("{tag} installed to {}", target.display()) }))
        }
        "model" => {
            llama::Model::download(llama::DEFAULT_MODEL_URL, &llama::model_path(), |_, _| {}).await?;
            Ok(json!({ "ok": true, "message": "model downloaded" }))
        }
        "chrome" => {
            let (command, url) = chrome_hint();
            Ok(json!({
                "ok": false,
                "message": format!("Chrome has to be installed by the user. Run: {command}"),
                "url": url,
            }))
        }
        other => Err(format!("unknown dependency {other}")),
    }
}

/// The manager that shipped inside the bundle, next to the app executable.
fn bundled_manager() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let names = ["bigcommerce-manager", "bigcommerce-manager.exe"];
    // macOS puts resources in ../Resources, Linux and Windows beside the binary.
    for candidate_dir in [dir.to_path_buf(), dir.join("../Resources"), dir.join("resources")] {
        for name in names {
            let path = candidate_dir.join(name);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn make_executable(path: &std::path::Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(path).map_err(|e| e.to_string())?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn find_file(root: &std::path::Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_file(&path, name) {
                return Some(found);
            }
        } else if path.file_name().and_then(|n| n.to_str()) == Some(name) {
            return Some(path);
        }
    }
    None
}

/// Unzip with the platform tool: `unzip` on unix, PowerShell on Windows. Both
/// are present by default, and neither needs a crate.
fn unpack(archive: &std::path::Path) -> Result<PathBuf, String> {
    let target = archive.with_extension("");
    std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let status = if cfg!(windows) {
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &format!(
                "Expand-Archive -Force -Path '{}' -DestinationPath '{}'",
                archive.display(),
                target.display()
            )])
            .status()
    } else {
        std::process::Command::new("unzip")
            .arg("-qo")
            .arg(archive)
            .arg("-d")
            .arg(&target)
            .status()
    };
    match status {
        Ok(s) if s.success() => Ok(target),
        Ok(s) => Err(format!("unzip exited {s}")),
        Err(e) => Err(e.to_string()),
    }
}
