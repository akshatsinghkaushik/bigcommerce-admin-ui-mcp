use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{AppError, Result};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct FileConfig {
    #[serde(rename = "storeUrl", default, skip_serializing_if = "Option::is_none")]
    pub store_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<bool>,
    #[serde(rename = "recordIntervalMs", default, skip_serializing_if = "Option::is_none")]
    pub record_interval_ms: Option<u64>,
    #[serde(rename = "keepFrames", default, skip_serializing_if = "Option::is_none")]
    pub keep_frames: Option<bool>,
}

pub struct Config {
    pub store_url: String,
    pub record: bool,
    pub interval_ms: u64,
    pub keep_frames: bool,
    pub session_max_age_ms: u64,
    pub path: PathBuf,
}

impl Config {
    pub fn to_json(&self) -> Value {
        json!({
            "storeUrl": self.store_url,
            "record": self.record,
            "recordIntervalMs": self.interval_ms,
            "keepFrames": self.keep_frames,
            "configPath": self.path.to_string_lossy(),
        })
    }
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string()))
}

pub fn path() -> PathBuf {
    home().join(".config/bigcommerce-admin-ui-mcp/config.json")
}

pub fn load() -> Result<Config> {
    let file_path = path();
    let file: FileConfig = std::fs::read_to_string(&file_path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    let env = |k: &str| std::env::var(k).ok();
    let store_url = env("BC_STORE_URL")
        .or(file.store_url)
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_string();
    Ok(Config {
        store_url,
        record: env("BC_RECORD").map(|v| v != "0").unwrap_or(file.record.unwrap_or(true)),
        interval_ms: env("BC_RECORD_INTERVAL_MS")
            .and_then(|v| v.parse().ok())
            .or(file.record_interval_ms)
            .unwrap_or(1200),
        keep_frames: env("BC_KEEP_FRAMES").map(|v| v == "1").unwrap_or(file.keep_frames.unwrap_or(false)),
        session_max_age_ms: env("BC_SESSION_MAX_AGE_MS")
            .and_then(|v| v.parse().ok())
            .unwrap_or(6 * 60 * 60 * 1000),
        path: file_path,
    })
}

pub fn save_store(url: &str) -> Result<()> {
    let file_path = path();
    if let Some(dir) = file_path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file: FileConfig = std::fs::read_to_string(&file_path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    file.store_url = Some(url.trim_end_matches('/').to_string());
    std::fs::write(&file_path, serde_json::to_string_pretty(&file).unwrap_or_default())?;
    Ok(())
}

pub fn sessions_root() -> PathBuf {
    home().join(".local/share/bigcommerce-admin-ui-mcp/sessions")
}

pub fn no_store_error() -> AppError {
    AppError::new(
        "no_store",
        "No store configured. Run with --store https://store-abc.mybigcommerce.com, set BC_STORE_URL, or call bc_config.",
    )
}
