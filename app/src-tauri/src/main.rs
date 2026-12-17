//! Tauri shell: one window, four panes, and a manager process it owns.
//!
//! The window talks to the same `bigcommerce-manager` binary everything else
//! uses, so the app adds a face rather than a second implementation.

mod agent;
mod deps;
mod llama;
mod live;
mod mcp;

use std::sync::Mutex;

use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{Emitter, Manager as _, State};

struct App {
    manager: mcp::Manager,
    model: llama::Model,
    history: Mutex<Vec<Value>>,
}

#[derive(Deserialize)]
struct Settings {
    store: Option<String>,
    binary: Option<String>,
}

fn default_binary() -> std::path::PathBuf {
    // The app is developed beside the manager binary; a bundled copy sits next
    // to the executable once it ships.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join("bigcommerce-manager");
            if beside.exists() {
                return beside;
            }
        }
    }
    std::path::PathBuf::from("bigcommerce-manager")
}

#[tauri::command]
fn boot(settings: Settings, state: State<'_, App>) -> Value {
    let store = settings.store.or_else(|| {
        std::fs::read_to_string(dirs::home_dir().unwrap_or_default().join(".config/bigcommerce-manager/config.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| v.get("storeUrl").and_then(Value::as_str).map(str::to_string))
    });
    let binary = settings.binary.map(std::path::PathBuf::from).unwrap_or_else(default_binary);
    let manager = mcp::Manager::new(binary.clone(), store.clone());
    let status = manager.with(|m| m.call("bc_status", json!({}))).map_err(|e| e.to_string());
    let tools = manager.with(|m| m.tools()).ok().and_then(|r| r.ok()).unwrap_or_default();
    *state.manager.client.lock().unwrap() = manager.client.lock().unwrap().take();
    json!({
        "store": store,
        "binary": binary.to_string_lossy(),
        "status": status.map(|r| r.unwrap_or_default()).unwrap_or_else(|e| e),
        "tools": tools.len(),
        "model": state.model.status(),
        "live": live::state(),
    })
}

#[tauri::command]
fn mcp_tools(state: State<'_, App>) -> Result<Value, String> {
    let tools = state.manager.with(|m| m.tools())??;
    Ok(json!(tools
        .iter()
        .map(|t| json!({
            "name": t.get("name"),
            "title": t.get("title"),
            "description": t.get("description"),
        }))
        .collect::<Vec<_>>()))
}

#[tauri::command]
fn mcp_call(name: String, args: Option<Value>, state: State<'_, App>) -> Value {
    match state.manager.with(|m| m.call(&name, args.unwrap_or(json!({})))) {
        Ok(inner) => match inner {
            Ok(text) => json!({ "ok": true, "text": text }),
            Err(text) => json!({ "ok": false, "text": text }),
        },
        Err(e) => json!({ "ok": false, "text": e }),
    }
}

#[tauri::command]
async fn agent_message(text: String, state: State<'_, App>) -> Result<Value, String> {
    // The manager call is blocking, and the model call is async, so the loop
    // borrows both through the state rather than holding a lock across awaits.
    let mut history = state.history.lock().map_err(|e| e.to_string())?.clone();
    let (reply, steps) = agent::run_turn(&state.manager, &mut history, &text).await?;
    *state.history.lock().map_err(|e| e.to_string())? = history;
    Ok(json!({
        "reply": reply,
        "summary": agent::describe(&steps),
        "steps": steps.iter().map(|s| json!({
            "tool": s.tool, "args": s.args, "ok": s.ok, "summary": s.summary
        })).collect::<Vec<_>>(),
        "live": live::state(),
    }))
}

#[tauri::command]
fn live_state() -> Value {
    live::state()
}

#[tauri::command]
fn artifacts() -> Value {
    live::artifacts()
}

#[tauri::command]
fn model_status(state: State<'_, App>) -> Value {
    state.model.status()
}

#[tauri::command]
fn model_start(state: State<'_, App>) -> Value {
    match state.model.start() {
        Ok(message) => json!({ "ok": true, "message": message, "status": state.model.status() }),
        Err(message) => json!({ "ok": false, "message": message, "status": state.model.status() }),
    }
}

#[tauri::command]
async fn model_download(kind: String, url: Option<String>, app: tauri::AppHandle, state: State<'_, App>) -> Result<Value, String> {
    let target = if kind == "server" { llama::server_binary() } else { llama::model_path() };
    let source = url.clone().unwrap_or_else(|| llama::DEFAULT_MODEL_URL.to_string());
    let handle = app.clone();
    llama::Model::download(&source, &target, |seen, total| {
        let _ = handle.emit("model:progress", json!({ "kind": kind, "seen": seen, "total": total }));
    })
    .await?;
    Ok(state.model.status())
}

#[tauri::command]
fn deps_status() -> Value {
    deps::status()
}

#[tauri::command]
async fn deps_install(kind: String) -> Value {
    match deps::install(&kind).await {
        Ok(value) => value,
        Err(error) => json!({ "ok": false, "message": error }),
    }
}

#[tauri::command]
async fn update_check() -> Value {
    llama::update_check(env!("CARGO_PKG_VERSION")).await
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    std::process::Command::new("open").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn reset_agent(state: State<'_, App>) -> Result<(), String> {
    state.history.lock().map_err(|e| e.to_string())?.clear();
    Ok(())
}

fn main() {
    let binary = default_binary();
    let app = App {
        manager: mcp::Manager::new(binary, None),
        model: llama::Model::new(),
        history: Mutex::new(Vec::new()),
    };
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            boot,
            mcp_tools,
            mcp_call,
            agent_message,
            live_state,
            artifacts,
            model_status,
            model_start,
            model_download,
            open_path,
            update_check,
            deps_status,
            deps_install,
            reset_agent,
        ])
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("BigCommerce Manager");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the app window failed to start");
}
