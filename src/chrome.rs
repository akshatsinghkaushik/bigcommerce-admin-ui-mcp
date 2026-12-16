//! Thin, typed wrapper over Tabwing's `chromectl` CLI.
//!
//! Everything goes through the user's own Chrome: their profile, their
//! BigCommerce session, their Agent tab group. No credentials are stored or
//! typed by this tool; a signed-out store shows its login page and the human
//! signs in by hand.

use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::error::{AppError, Result};
use crate::probe;

#[derive(Clone)]
pub struct Chrome {
    pub store: Arc<String>,
    pub origin: Arc<String>,
    tab: Arc<AtomicU32>,
}

impl Chrome {
    pub fn new(store: &str) -> Result<Self> {
        let store = store.trim_end_matches('/').to_string();
        let origin = origin_of(&store)?;
        Ok(Self {
            store: Arc::new(store),
            origin: Arc::new(origin),
            tab: Arc::new(AtomicU32::new(0)),
        })
    }

    pub fn tab(&self) -> Option<u32> {
        match self.tab.load(Ordering::Relaxed) {
            0 => None,
            id => Some(id),
        }
    }

    fn bin() -> String {
        std::env::var("CHROMECTL").unwrap_or_else(|_| "chromectl".to_string())
    }

    fn exec(&self, args: &[&str]) -> Result<String> {
        let mut cmd = Command::new(Self::bin());
        cmd.args(args);
        if let Some(id) = self.tab() {
            cmd.arg("--tab").arg(id.to_string());
        }
        let out = cmd.output().map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                AppError::new(
                    "chromectl_missing",
                    "chromectl is not on PATH. Install Tabwing (~/Code/tabwing/install.sh) and start the extension.",
                )
            } else {
                AppError::new("chromectl_failed", err.to_string())
            }
        })?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).to_string());
        }
        let raw = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let raw = if raw.is_empty() {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        } else {
            raw
        };
        Err(parse_failure(&raw))
    }

    /// Some commands print a human header before their JSON body, so start at
    /// the first brace rather than assuming the whole stdout is JSON.
    fn json(&self, args: &[&str]) -> Result<Value> {
        let mut with_flag: Vec<&str> = args.to_vec();
        with_flag.push("--json");
        let out = self.exec(&with_flag)?;
        let start = out.find(['{', '[']).unwrap_or(0);
        serde_json::from_str(out[start..].trim()).map_err(|_| {
            AppError::new(
                "bad_output",
                format!("could not parse chromectl {} output: {}", args[0], truncate(&out, 200)),
            )
        })
    }

    pub fn status(&self) -> Result<Value> {
        self.json(&["status"])
    }

    /// Find (or open) the one Agent tab this server drives for the store.
    pub fn ensure_tab(&self) -> Result<(u32, bool)> {
        let st = self.status()?;
        if !st.get("connected").and_then(Value::as_bool).unwrap_or(false) {
            return Err(AppError::new(
                "extension_disconnected",
                "Tabwing is not connected. Open Chrome, check the Tabwing extension, then retry.",
            ));
        }
        let empty = Vec::new();
        let tabs = st.get("agentTabs").and_then(Value::as_array).unwrap_or(&empty);
        for t in tabs {
            let url = t.get("url").and_then(Value::as_str).unwrap_or("");
            if url.starts_with(self.origin.as_str())
                && let Some(id) = t.get("tabId").and_then(Value::as_u64) {
                    self.tab.store(id as u32, Ordering::Relaxed);
                    return Ok((id as u32, false));
                }
        }
        self.tab.store(0, Ordering::Relaxed);
        let url = format!("{}/manage/dashboard", self.store);
        let out = self.exec(&["open", &url])?;
        let id = out
            .split("opened tab ")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|n| n.parse::<u32>().ok())
            .ok_or_else(|| AppError::new("open_failed", out.trim().to_string()))?;
        self.tab.store(id, Ordering::Relaxed);
        Ok((id, true))
    }

    /// Run one probe op in the page and unwrap its envelope.
    pub fn op(&self, name: &str, args: Value) -> Result<Value> {
        let expr = probe::call(name, &args);
        let out = self.json(&["eval", &expr])?;
        let mut value = out.get("value").cloned().unwrap_or(out);
        if let Some(s) = value.as_str() {
            value = serde_json::from_str(s).map_err(|_| {
                AppError::new(
                    "bad_output",
                    format!("probe {name} did not return JSON: {}", truncate(s, 200)),
                )
            })?;
        }
        if value.get("ok").and_then(Value::as_bool) == Some(false) {
            return Err(AppError::new(
                "page_error",
                value.get("error").and_then(Value::as_str).unwrap_or("probe failed").to_string(),
            ));
        }
        Ok(value.get("data").cloned().unwrap_or(Value::Null))
    }

    pub fn scan(&self, max: u32, limit: u32, text: bool) -> Result<Value> {
        self.op(
            "scan",
            json!({ "max": max, "limit": limit, "text": if text { "1" } else { "0" } }),
        )
    }

    pub fn sig(&self) -> Result<Value> {
        self.op("sig", json!({}))
    }

    pub fn goto(&self, url: &str) -> Result<()> {
        self.exec(&["goto", url])?;
        self.settle(8000);
        Ok(())
    }

    /// A real mouse press at the element's on-screen centre. The box travels
    /// with the event so Tabwing's overlay outlines what is being pressed.
    pub fn click_point(&self, x: i64, y: i64, bounds: Option<[i64; 4]>) -> Result<()> {
        let point = |kind: &str, button: &str, count: u32| {
            json!({ "type": kind, "x": x, "y": y, "button": button,
                    "buttons": if kind == "mousePressed" { 1 } else { 0 },
                    "clickCount": count })
                .to_string()
        };
        let boxspec = bounds.map(|[l, t, w, h]| format!("{l},{t},{w},{h}"));
        let dispatch = |kind: &str, button: &str, count: u32| -> Result<()> {
            let params = point(kind, button, count);
            let mut args = vec!["cdp", "Input.dispatchMouseEvent", params.as_str()];
            if let Some(spec) = boxspec.as_deref() {
                args.push("--box");
                args.push(spec);
            }
            self.exec(&args)?;
            Ok(())
        };
        dispatch("mouseMoved", "none", 0)?;
        dispatch("mousePressed", "left", 1)?;
        dispatch("mouseReleased", "left", 1)?;
        Ok(())
    }

    pub fn insert_text(&self, text: &str) -> Result<()> {
        let params = json!({ "text": text }).to_string();
        self.exec(&["cdp", "Input.insertText", &params])?;
        Ok(())
    }

    pub fn key(&self, combo: &str) -> Result<()> {
        self.exec(&["key", combo])?;
        Ok(())
    }

    pub fn screenshot(&self, file: &std::path::Path) -> Result<String> {
        let file = file.to_string_lossy().to_string();
        let out = self.exec(&["screenshot", "--out", &file])?;
        let path = out
            .lines()
            .rev()
            .find(|l| l.contains(".png"))
            .map(|l| l.trim().to_string())
            .unwrap_or(file);
        Ok(path)
    }

    /// Wait until the shell and the content frame have both finished loading
    /// and the DOM has stopped changing. A server-rendered iframe inside a
    /// React shell makes `readyState` alone useless.
    pub fn settle(&self, timeout_ms: u64) -> bool {
        let started = Instant::now();
        let mut last = String::new();
        let mut stable = 0;
        while started.elapsed() < Duration::from_millis(timeout_ms) {
            let Ok(s) = self.sig() else {
                sleep(150);
                continue;
            };
            let key = format!(
                "{}|{}|{}",
                s.get("urls").and_then(Value::as_str).unwrap_or(""),
                s.get("n").and_then(Value::as_u64).unwrap_or(0),
                s.get("len").and_then(Value::as_u64).unwrap_or(0)
            );
            let ready = s.get("ready").and_then(Value::as_bool).unwrap_or(false);
            if ready && key == last {
                stable += 1;
            } else {
                stable = 0;
            }
            if stable >= 2 {
                return true;
            }
            last = key;
            sleep(200);
        }
        false
    }
}

pub fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

pub fn origin_of(store: &str) -> Result<String> {
    let trimmed = store.trim_end_matches('/');
    match trimmed.find("://") {
        Some(i) => {
            let rest = &trimmed[i + 3..];
            let end = rest.find('/').map(|e| e + i + 3).unwrap_or(trimmed.len());
            Ok(trimmed[..end].to_string())
        }
        None => Err(AppError::new(
            "no_store",
            "the store URL must include the scheme, for example https://store-abc.mybigcommerce.com",
        )),
    }
}

/// `/manage/products/add` -> ("products", "add"); a foreign host is its own
/// section, which is how a sign-in redirect shows up in the audit log.
pub fn parse_section(url: &str, store: &str) -> (String, String) {
    let origin = origin_of(store).unwrap_or_default();
    if !url.starts_with(&origin) {
        let host = url.split("://").nth(1).and_then(|r| r.split('/').next()).unwrap_or("");
        return (host.to_string(), String::new());
    }
    let path = url.split("://").nth(1).and_then(|r| r.find('/').map(|i| &r[i..])).unwrap_or("/");
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let tail = path.strip_prefix("/manage").unwrap_or(path);
    let mut parts = tail.split('/').filter(|p| !p.is_empty());
    let section = parts.next().unwrap_or("dashboard").to_string();
    let page = parts.collect::<Vec<_>>().join("/");
    (section, page)
}

fn parse_failure(raw: &str) -> AppError {
    if let Some(rest) = raw.strip_prefix("chromectl:") {
        let rest = rest.trim();
        if let Some((code, message)) = rest.split_once(':') {
            let code = code.trim();
            if !code.is_empty() && code.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                return AppError::new(code, message.trim().to_string());
            }
        }
        return AppError::new("chromectl_failed", rest.to_string());
    }
    AppError::new("chromectl_failed", raw.to_string())
}

pub fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    s.chars().take(n).collect::<String>() + "..."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_keeps_scheme_and_host() {
        assert_eq!(origin_of("https://store-abc.mybigcommerce.com/").unwrap(), "https://store-abc.mybigcommerce.com");
        assert_eq!(origin_of("https://store-abc.mybigcommerce.com/manage/products").unwrap(), "https://store-abc.mybigcommerce.com");
    }

    #[test]
    fn origin_without_scheme_is_refused() {
        assert_eq!(origin_of("store-abc.mybigcommerce.com").unwrap_err().code, "no_store");
    }

    #[test]
    fn section_comes_from_the_shell_path() {
        let store = "https://store-abc.mybigcommerce.com";
        assert_eq!(parse_section("https://store-abc.mybigcommerce.com/manage/products/add", store), ("products".into(), "add".into()));
        assert_eq!(parse_section("https://store-abc.mybigcommerce.com/manage/products/import?step=1", store), ("products".into(), "import".into()));
        assert_eq!(parse_section("https://store-abc.mybigcommerce.com/manage", store), ("dashboard".into(), "".into()));
        // A sign-in redirect shows up as its own host, which is what the audit log needs to say.
        assert_eq!(parse_section("https://login.bigcommerce.com/x", store).0, "login.bigcommerce.com");
    }

    #[test]
    fn chromectl_failure_keeps_its_code() {
        let err = parse_failure("chromectl: stale_ref: ref 900 is gone");
        assert_eq!(err.code, "stale_ref");
        assert_eq!(err.message, "ref 900 is gone");
        assert_eq!(parse_failure("boom").code, "chromectl_failed");
    }
}
