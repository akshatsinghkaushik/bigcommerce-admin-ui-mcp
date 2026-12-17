//! MCP client for the manager binary.
//!
//! The app does not reimplement driving the control panel: it starts the same
//! `bigcommerce-manager` binary the CLI and every other harness use, and speaks
//! MCP to it over stdio. One code path for the browser, the refs and the audit
//! trail, whichever front end is asking.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Mutex;

use serde_json::{json, Value};

pub struct Mcp {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl Mcp {
    pub fn start(binary: &std::path::Path, store: Option<&str>) -> std::io::Result<Self> {
        let mut cmd = Command::new(binary);
        if let Some(store) = store {
            cmd.env("BC_STORE_URL", store);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = BufReader::new(child.stdout.take().expect("piped stdout"));
        let mut mcp = Self { child, stdin, stdout, next_id: 1 };
        mcp.rpc(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "bigcommerce-manager-app", "version": "0.1.0" }
            }),
        )?;
        mcp.notify("notifications/initialized", json!({}))?;
        Ok(mcp)
    }

    fn send(&mut self, obj: Value) -> std::io::Result<()> {
        writeln!(self.stdin, "{obj}")?;
        self.stdin.flush()
    }

    fn notify(&mut self, method: &str, params: Value) -> std::io::Result<()> {
        self.send(json!({ "jsonrpc": "2.0", "method": method, "params": params }))
    }

    pub fn rpc(&mut self, method: &str, params: Value) -> std::io::Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let mut line = String::new();
            if self.stdout.read_line(&mut line)? == 0 {
                return Err(std::io::Error::other("the manager exited"));
            }
            let Ok(value) = serde_json::from_str::<Value>(line.trim()) else { continue };
            if value.get("id").and_then(Value::as_i64) != Some(id) {
                continue;
            }
            if let Some(error) = value.get("error") {
                return Err(std::io::Error::other(error.to_string()));
            }
            return Ok(value.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// Call one tool and return its text, or its error text. Tool errors are
    /// content, not transport failures, so they come back as an Err string the
    /// agent can read.
    pub fn call(&mut self, name: &str, args: Value) -> Result<String, String> {
        let result = self
            .rpc("tools/call", json!({ "name": name, "arguments": args }))
            .map_err(|e| e.to_string())?;
        let text = result
            .get("content")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(|c| c.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if result.get("isError").and_then(Value::as_bool).unwrap_or(false) {
            Err(text)
        } else {
            Ok(text)
        }
    }

    pub fn tools(&mut self) -> Result<Vec<Value>, String> {
        let result = self.rpc("tools/list", json!({})).map_err(|e| e.to_string())?;
        Ok(result.get("tools").and_then(Value::as_array).cloned().unwrap_or_default())
    }
}

/// The single manager process the app owns, with how it was started so a dead
/// one can be replaced without the caller caring.
pub struct Manager {
    pub binary: std::path::PathBuf,
    pub store: Option<String>,
    pub client: Mutex<Option<Mcp>>,
}

impl Manager {
    pub fn new(binary: std::path::PathBuf, store: Option<String>) -> Self {
        Self { binary, store, client: Mutex::new(None) }
    }

    pub fn with<R>(&self, f: impl FnOnce(&mut Mcp) -> R) -> Result<R, String> {
        let mut guard = self.client.lock().map_err(|e| e.to_string())?;
        if guard.is_none() {
            let mcp = Mcp::start(&self.binary, self.store.as_deref()).map_err(|e| e.to_string())?;
            *guard = Some(mcp);
        }
        Ok(f(guard.as_mut().expect("just started")))
    }

    /// Replace the process, for a restart button or after a crash.
    pub fn restart(&self) -> Result<(), String> {
        let mut guard = self.client.lock().map_err(|e| e.to_string())?;
        if let Some(mut mcp) = guard.take() {
            let _ = mcp.rpc("tools/call", json!({ "name": "bc_session", "arguments": { "action": "stop" } }));
            let _ = mcp.child.kill();
        }
        let mcp = Mcp::start(&self.binary, self.store.as_deref()).map_err(|e| e.to_string())?;
        *guard = Some(mcp);
        Ok(())
    }
}
