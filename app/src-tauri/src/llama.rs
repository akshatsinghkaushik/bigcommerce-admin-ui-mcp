//! The model: a bundled llama.cpp server plus a GGUF file it serves.
//!
//! Nothing is compiled here. `llama-server` is a released binary and the model
//! is a GGUF, both downloaded on demand into the app's data directory, so the
//! app can offer an update for either without shipping a 3 GB bundle.

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use serde_json::{json, Value};

pub const SERVER_PORT: u16 = 8081;
pub const SERVER_RELEASES: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases/latest";
/// Qwen3 4B Instruct, Q4_K_M: the smallest size that holds tool calls reliably.
pub const DEFAULT_MODEL_URL: &str =
    "https://huggingface.co/Qwen/Qwen3-4B-Instruct-GGUF/resolve/main/Qwen3-4B-Instruct-Q4_K_M.gguf";

pub fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_default().join("bigcommerce-manager")
}

pub fn models_dir() -> PathBuf {
    data_dir().join("models")
}

pub fn server_binary() -> PathBuf {
    data_dir().join("llama-server")
}

pub fn model_path() -> PathBuf {
    models_dir().join("model.gguf")
}

pub struct Model {
    child: Mutex<Option<Child>>,
}

impl Model {
    pub fn new() -> Self {
        Self { child: Mutex::new(None) }
    }

    pub fn status(&self) -> Value {
        let mut guard = self.child.lock().ok();
        let running = guard
            .as_mut()
            .and_then(|g| g.as_mut())
            .map(|c| matches!(c.try_wait(), Ok(None)))
            .unwrap_or(false);
        json!({
            "serverBinary": server_binary().exists(),
            "model": model_path().exists(),
            "modelPath": model_path().to_string_lossy(),
            "serverRuns": running,
            "endpoint": format!("http://127.0.0.1:{SERVER_PORT}/v1"),
            "modelUrl": DEFAULT_MODEL_URL,
        })
    }

    /// Start llama-server on the downloaded model, if both halves are present.
    pub fn start(&self) -> Result<String, String> {
        let mut guard = self.child.lock().map_err(|e| e.to_string())?;
        if let Some(child) = guard.as_mut() {
            if matches!(child.try_wait(), Ok(None)) {
                return Ok("already running".into());
            }
        }
        if !server_binary().exists() {
            return Err("llama-server is not installed yet; install it from the app".into());
        }
        if !model_path().exists() {
            return Err("no model yet; download one from the app".into());
        }
        let child = Command::new(server_binary())
            .arg("-m").arg(model_path())
            .arg("--port").arg(SERVER_PORT.to_string())
            .arg("--host").arg("127.0.0.1")
            .arg("--jinja")
            .arg("-c").arg("8192")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        *guard = Some(child);
        Ok(format!("started on port {SERVER_PORT}"))
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
            }
        }
    }

    /// Download a file to a path, reporting bytes as it goes.
    pub async fn download(url: &str, target: &std::path::Path, mut progress: impl FnMut(u64, Option<u64>)) -> Result<(), String> {
        if let Some(dir) = target.parent() {
            tokio::fs::create_dir_all(dir).await.map_err(|e| e.to_string())?;
        }
        let response = reqwest::get(url).await.map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("{url} answered {}", response.status()));
        }
        let total = response.content_length();
        let tmp = target.with_extension("part");
        let mut file = tokio::fs::File::create(&tmp).await.map_err(|e| e.to_string())?;
        let mut stream = response.bytes_stream();
        use futures_util::StreamExt;
        use tokio::io::AsyncWriteExt;
        let mut seen = 0u64;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| e.to_string())?;
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
            seen += chunk.len() as u64;
            progress(seen, total);
        }
        file.flush().await.map_err(|e| e.to_string())?;
        tokio::fs::rename(&tmp, target).await.map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// The newest llama.cpp macOS arm64 asset from the latest release.
pub async fn latest_server_asset() -> Result<(String, String), String> {
    let body: Value = reqwest::get(SERVER_RELEASES)
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let tag = body.get("tag_name").and_then(Value::as_str).unwrap_or("latest").to_string();
    let assets = body.get("assets").and_then(Value::as_array).cloned().unwrap_or_default();
    let want = if cfg!(target_arch = "aarch64") { "macos-arm64" } else { "macos-x64" };
    let asset = assets
        .iter()
        .find(|a| {
            let name = a.get("name").and_then(Value::as_str).unwrap_or("");
            name.contains(want) && name.ends_with(".zip")
        })
        .ok_or_else(|| format!("no {want} archive in release {tag}"))?;
    let url = asset.get("browser_download_url").and_then(Value::as_str).unwrap_or("").to_string();
    Ok((tag, url))
}
