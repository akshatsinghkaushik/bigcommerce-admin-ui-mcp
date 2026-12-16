//! The operations, independent of transport: the MCP server and the dev CLI
//! both call these. Each one is audited, and the audit is what makes a run
//! readable afterwards ("it opened Products, clicked Add, filled four fields,
//! saved").

use std::cell::RefCell;
use std::time::Instant;

use serde_json::{Value, json};

use crate::chrome::{Chrome, parse_section};
use crate::config::{self, Config};
use crate::error::{AppError, Result};
use crate::session::{self, Event, Session, list_sessions};

const NAVMAP: &str = include_str!("../knowledge/navmap.json");
const ACCESS: &str = include_str!("../knowledge/access-control.md");

struct RefItem {
    f: u64,
    p: Value,
}

#[derive(Default)]
struct Last {
    url: String,
    section: String,
    page: String,
}

pub struct AdminOps {
    cfg: Config,
    chrome: Chrome,
    session: RefCell<Option<Session>>,
    refs: RefCell<Vec<RefItem>>,
    last: RefCell<Last>,
}

impl AdminOps {
    pub fn new(cfg: Config) -> Result<Self> {
        if cfg.store_url.is_empty() {
            return Err(config::no_store_error());
        }
        Ok(Self {
            chrome: Chrome::new(&cfg.store_url)?,
            cfg,
            session: RefCell::new(None),
            refs: RefCell::new(Vec::new()),
            last: RefCell::new(Last::default()),
        })
    }

    pub fn chrome_ref(&self) -> &Chrome {
        &self.chrome
    }

    pub fn store(&self) -> &str {
        &self.cfg.store_url
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    /* ------------------------------------------------------------- plumbing */

    fn ready(&self) -> Result<()> {
        self.chrome.ensure_tab()?;
        if self.session.borrow().is_none() {
            // Join the run this task already has, if it is recent. A CLI call
            // after an MCP call then lands in the same audit trail and video.
            let age_limit_ms = self.cfg.session_max_age_ms;
            let joined = session::read_pointer()
                .filter(|p| p.dir.exists() && now_ms().saturating_sub(p.started_ms) < age_limit_ms)
                .map(|p| {
                    let s = Session::attach(p.dir, self.chrome.clone(), self.cfg.keep_frames)?;
                    if self.cfg.record {
                        s.resume_recording(self.cfg.interval_ms);
                    }
                    let refs = s.load_refs();
                    Ok::<_, AppError>((s, refs))
                })
                .transpose()?;
            let session = match joined {
                Some((s, refs)) => {
                    *self.refs.borrow_mut() = refs
                        .into_iter()
                        .filter_map(|r| {
                            Some(RefItem {
                                f: r.get("f")?.as_u64()?,
                                p: r.get("p")?.clone(),
                            })
                        })
                        .collect();
                    s
                }
                None => {
                    let label = std::env::var("BC_SESSION_LABEL").unwrap_or_else(|_| "run".to_string());
                    let s = Session::create(
                        &label,
                        self.chrome.clone(),
                        self.cfg.record,
                        self.cfg.interval_ms,
                        self.cfg.keep_frames,
                    )?;
                    session::write_pointer(&s.dir)?;
                    s
                }
            };
            *self.session.borrow_mut() = Some(session);
        }
        if self.last.borrow().url.is_empty() {
            self.touch();
        }
        Ok(())
    }

    /// Refresh where we are, cheaply: one page eval, no element walk.
    fn touch(&self) {
        let Ok(sig) = self.chrome.sig() else { return };
        let urls = sig.get("urls").and_then(Value::as_str).unwrap_or("");
        let url = urls.split('|').next().unwrap_or("").to_string();
        let (section, page) = parse_section(&url, &self.cfg.store_url);
        *self.last.borrow_mut() = Last { url, section, page };
    }

    fn where_am_i(&self) -> String {
        let last = self.last.borrow();
        [last.section.as_str(), last.page.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" / ")
    }

    fn record(&self, ev: Event) {
        if let Some(session) = self.session.borrow().as_ref() {
            let _ = session.event(ev);
        }
    }

    fn trace(&self, tool: &str, args: Value, label: String, f: impl FnOnce(&Self) -> Result<Value>) -> Result<Value> {
        self.ready()?;
        let started = Instant::now();
        match f(self) {
            Ok(mut out) => {
                self.touch();
                let summary = out
                    .get("__summary")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                if let Some(obj) = out.as_object_mut() {
                    obj.remove("__summary");
                }
                self.record(Event {
                    tool: tool.to_string(),
                    args,
                    ok: true,
                    ms: started.elapsed().as_millis() as u64,
                    label,
                    section: self.where_am_i(),
                    url: self.last.borrow().url.clone(),
                    summary,
                    error: None,
                });
                Ok(out)
            }
            Err(err) => {
                self.record(Event {
                    tool: tool.to_string(),
                    args,
                    ok: false,
                    ms: started.elapsed().as_millis() as u64,
                    label,
                    section: self.where_am_i(),
                    url: self.last.borrow().url.clone(),
                    summary: None,
                    error: Some(err.to_string()),
                });
                Err(err)
            }
        }
    }

    /* ----------------------------------------------------------------- read */

    pub fn status(&self) -> Result<Value> {
        self.trace("status", json!({}), "status".into(), |ops| {
            let st = ops.chrome.status()?;
            let scan = ops.chrome.scan(1, 0, false)?;
            let url = scan.get("url").and_then(Value::as_str).unwrap_or("").to_string();
            let (section, page) = parse_section(&url, &ops.cfg.store_url);
            *ops.last.borrow_mut() = Last {
                url: url.clone(),
                section: section.clone(),
                page: page.clone(),
            };
            Ok(json!({
                "store": ops.store(),
                "tabId": ops.chrome.tab(),
                "url": url,
                "section": section,
                "page": page,
                "title": scan.get("title").cloned().unwrap_or(Value::Null),
                "frames": scan.get("frames").cloned().unwrap_or(Value::Null),
                "bridge": {
                    "connected": st.get("connected").cloned().unwrap_or(Value::Bool(false)),
                    "autoAllow": st.get("autoAllow").cloned().unwrap_or(Value::Bool(false)),
                    "pending": st.get("pendingOrigin").cloned().unwrap_or(Value::Null),
                },
                "session": ops.session.borrow().as_ref().map(Session::info),
            }))
        })
    }

    pub fn page(&self, mode: &str, max: u32, limit: u32) -> Result<Value> {
        self.trace("page", json!({ "mode": mode }), "page".into(), |ops| {
            let scan = ops.chrome.scan(max, if mode == "elements" { 0 } else { limit }, mode != "elements")?;
            let url = scan.get("url").and_then(Value::as_str).unwrap_or("").to_string();
            let (section, page) = parse_section(&url, &ops.cfg.store_url);
            *ops.last.borrow_mut() = Last { url: url.clone(), section: section.clone(), page: page.clone() };
            let elements = scan.get("elements").and_then(Value::as_array).cloned().unwrap_or_default();
            {
                let mut refs = ops.refs.borrow_mut();
                refs.clear();
                for e in &elements {
                    refs.push(RefItem {
                        f: e.get("f").and_then(Value::as_u64).unwrap_or(0),
                        p: e.get("p").cloned().unwrap_or(Value::Null),
                    });
                }
            }
            if let Some(session) = ops.session.borrow().as_ref() {
                let persisted: Vec<Value> = ops
                    .refs
                    .borrow()
                    .iter()
                    .map(|r| json!({ "f": r.f, "p": r.p }))
                    .collect();
                let _ = session.save_refs(&persisted);
            }
            let count = elements.len();
            Ok(json!({
                "url": url,
                "title": scan.get("title").cloned().unwrap_or(Value::Null),
                "section": section,
                "page": page,
                "frames": scan.get("frames").cloned().unwrap_or(Value::Null),
                "headings": scan.get("headings").cloned().unwrap_or(Value::Null),
                "elements": if mode == "text" { Value::Array(Vec::new()) } else { Value::Array(elements) },
                "text": if mode == "elements" { Value::String(String::new()) } else { scan.get("text").cloned().unwrap_or(Value::Null) },
                "truncated": count as u32 >= max,
                "__summary": format!("{}{}{}: {} elements", section, if page.is_empty() { "" } else { " / " }, page, count),
            }))
        })
    }

    pub fn read(&self, limit: u32) -> Result<Value> {
        self.trace("read", json!({ "limit": limit }), "read".into(), |ops| {
            let text = ops.chrome.op("text", json!({ "limit": limit }))?;
            let len = text.as_str().map(str::len).unwrap_or(0);
            Ok(json!({ "text": text, "__summary": format!("{len} chars of page text") }))
        })
    }

    pub fn query(&self, selector: &str, limit: u32) -> Result<Value> {
        self.trace("query", json!({ "selector": selector, "limit": limit }), format!("query {selector}"), |ops| {
            let rows = ops.chrome.op("query", json!({ "selector": selector, "limit": limit }))?;
            let n = rows.as_array().map(|a| a.len()).unwrap_or(0);
            Ok(json!({ "rows": rows, "__summary": format!("{n} rows for {selector}") }))
        })
    }

    pub fn find(&self, text: &str) -> Result<Value> {
        self.trace("find", json!({ "text": text }), format!("find {text}"), |ops| {
            let hits = ops.chrome.op("find", json!({ "text": text }))?;
            let n = hits.as_array().map(|a| a.len()).unwrap_or(0);
            Ok(json!({ "hits": hits, "__summary": format!("{n} matches for \"{text}\"") }))
        })
    }

    pub fn wait(
        &self,
        selector: Option<&str>,
        text: Option<&str>,
        url: Option<&str>,
        gone: bool,
        timeout_ms: u64,
    ) -> Result<Value> {
        let args = json!({ "selector": selector, "text": text, "url": url, "gone": gone });
        self.trace("wait", args, "wait".into(), |ops| {
            let started = Instant::now();
            while started.elapsed().as_millis() < timeout_ms as u128 {
                let hit = if let Some(sel) = selector {
                    ops.chrome
                        .op("query", json!({ "selector": sel, "limit": 1 }))
                        .map(|r| r.as_array().map(|a| !a.is_empty()).unwrap_or(false))
                        .unwrap_or(false)
                } else if let Some(t) = text {
                    ops.chrome
                        .op("find", json!({ "text": t }))
                        .map(|r| r.as_array().map(|a| !a.is_empty()).unwrap_or(false))
                        .unwrap_or(false)
                } else if let Some(u) = url {
                    ops.chrome
                        .sig()
                        .map(|s| s.get("urls").and_then(Value::as_str).unwrap_or("").contains(u))
                        .unwrap_or(false)
                } else {
                    return Err(AppError::new("bad_request", "pass selector, text or url"));
                };
                if hit != gone {
                    return Ok(json!({ "found": hit, "ms": started.elapsed().as_millis(), "__summary": if hit { "appeared" } else { "disappeared" } }));
                }
                crate::chrome::sleep(200);
            }
            Ok(json!({ "found": false, "timedOut": true, "ms": started.elapsed().as_millis(), "__summary": "timed out" }))
        })
    }

    /* ---------------------------------------------------------------- write */

    pub fn open(&self, path: Option<&str>) -> Result<Value> {
        self.trace("goto", json!({ "path": path }), "open control panel".into(), |ops| {
            let (tab, opened) = ops.chrome.ensure_tab()?;
            if let Some(p) = path {
                ops.chrome.goto(&absolute_url(ops.store(), p))?;
            }
            ops.touch();
            let last = ops.last.borrow();
            Ok(json!({
                "tabId": tab,
                "opened": opened,
                "url": last.url,
                "section": last.section,
                "__summary": format!("tab {tab} at {}", last.section),
            }))
        })
    }

    pub fn goto(&self, path: &str) -> Result<Value> {
        self.trace("goto", json!({ "path": path }), format!("go to {path}"), |ops| {
            ops.chrome.goto(&absolute_url(ops.store(), path))?;
            ops.touch();
            let last = ops.last.borrow();
            Ok(json!({
                "url": last.url,
                "section": last.section,
                "page": last.page,
                "__summary": format!("went to {}{}", last.section, if last.page.is_empty() { String::new() } else { format!(" / {}", last.page) }),
            }))
        })
    }

    fn resolve_ref(&self, r: &Value) -> Result<Value> {
        let idx = r.as_u64().ok_or_else(|| AppError::new("bad_request", "ref must be a number from a bc_page scan"))? as usize;
        {
            let refs = self.refs.borrow();
            if let Some(hit) = refs.get(idx) {
                return Ok(json!({ "f": hit.f, "p": hit.p }));
            }
        }
        if let Some(session) = self.session.borrow().as_ref()
            && let Some(hit) = session.load_refs().get(idx) {
                return Ok(json!({ "f": hit.get("f"), "p": hit.get("p") }));
            }
        Err(AppError::new(
            "stale_ref",
            format!(
                "ref {idx} is not in the last page scan. Call bc_page again; refs expire when the page changes."
            ),
        ))
    }

    pub fn click(&self, ref_: Option<&Value>, selector: Option<&str>, text: Option<&str>) -> Result<Value> {
        let label = match (ref_, selector, text) {
            (Some(r), _, _) => format!("click ref {}", r),
            (_, Some(s), _) => format!("click {s}"),
            (_, _, Some(t)) => format!("click \"{t}\""),
            _ => "click".to_string(),
        };
        let args = json!({ "ref": ref_, "selector": selector, "text": text });
        self.trace("click", args, label, |ops| {
            let target = match ref_ {
                Some(r) => ops.resolve_ref(r)?,
                None => json!({ "selector": selector, "text": text }),
            };
            let hit = if target.get("p").is_some() {
                ops.chrome.op("locate", target)?
            } else {
                ops.chrome.op("seek", target)?
            };
            if hit.get("ok").and_then(Value::as_bool) != Some(true) {
                return Err(AppError::new(
                    "not_found",
                    hit.get("reason").and_then(Value::as_str).unwrap_or("element not found").to_string(),
                ));
            }
            let x = hit.get("x").and_then(Value::as_i64).unwrap_or(-1);
            let y = hit.get("y").and_then(Value::as_i64).unwrap_or(-1);
            ops.chrome.click_point(x, y, bounds_of(&hit))?;
            ops.chrome.settle(8000);
            let name = hit.get("name").and_then(Value::as_str).unwrap_or("");
            let role = hit.get("role").and_then(Value::as_str).unwrap_or("element");
            Ok(json!({ "clicked": name, "role": role, "x": x, "y": y, "__summary": format!("clicked {role} \"{name}\"") }))
        })
    }

    pub fn type_into(
        &self,
        ref_: Option<&Value>,
        selector: Option<&str>,
        text: Option<&str>,
        value: &str,
        submit: bool,
    ) -> Result<Value> {
        let label = match (ref_, selector, text) {
            (Some(r), _, _) => format!("type into ref {r}"),
            (_, Some(s), _) => format!("type into {s}"),
            (_, _, Some(t)) => format!("type into \"{t}\""),
            _ => "type".to_string(),
        };
        let args = json!({ "ref": ref_, "selector": selector, "text": text, "submit": submit });
        self.trace("type", args, label, |ops| {
            let target = match ref_ {
                Some(r) => ops.resolve_ref(r)?,
                None => json!({ "selector": selector, "text": text }),
            };
            let mut hit = ops.chrome.op("seek", target.clone())?;
            if hit.get("ok").and_then(Value::as_bool) != Some(true) {
                return Err(AppError::new(
                    "not_found",
                    hit.get("reason").and_then(Value::as_str).unwrap_or("field not found").to_string(),
                ));
            }
            let x = hit.get("x").and_then(Value::as_i64).unwrap_or(-1);
            let y = hit.get("y").and_then(Value::as_i64).unwrap_or(-1);
            ops.chrome.click_point(x, y, bounds_of(&hit))?;
            // Replace, do not append: Meta+a does not reach a background tab,
            // so empty the field through its native setter instead.
            let _ = ops.chrome.op(
                "clearField",
                json!({ "f": hit.get("f"), "p": hit.get("p") }),
            );
            ops.chrome.insert_text(value)?;
            if submit {
                ops.chrome.key("Enter")?;
            }
            ops.chrome.settle(8000);
            let name = hit.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            // Read the field back: a controlled input that ignored the
            // keystrokes must look different from one that took them.
            let after = if target.get("p").is_some() {
                ops.chrome.op("locate", target).unwrap_or(Value::Null)
            } else {
                ops.chrome.op("seek", target).unwrap_or(Value::Null)
            };
            hit = after;
            let got = hit.get("value").and_then(Value::as_str).unwrap_or("").to_string();
            Ok(json!({
                "field": name,
                "typed": value,
                "value": got,
                "submitted": submit,
                "__summary": format!("typed into \"{name}\"{}", if submit { " and pressed Enter" } else { "" }),
            }))
        })
    }

    pub fn select(&self, ref_: Option<&Value>, selector: Option<&str>, value: &str) -> Result<Value> {
        let label = format!("select {value} in {}", ref_.map(|r| format!("ref {r}")).or_else(|| selector.map(str::to_string)).unwrap_or_else(|| "field".into()));
        let args = json!({ "ref": ref_, "selector": selector, "value": value });
        self.trace("select", args, label, |ops| {
            let target = match ref_ {
                Some(r) => ops.resolve_ref(r)?,
                None => ops.chrome.op("seek", json!({ "selector": selector }))?,
            };
            let set = ops.chrome.op(
                "setValue",
                json!({ "f": target.get("f"), "p": target.get("p"), "value": value }),
            )?;
            ops.chrome.settle(8000);
            Ok(json!({ "selected": value, "result": set, "__summary": format!("selected \"{value}\"") }))
        })
    }

    pub fn key(&self, combo: &str) -> Result<Value> {
        self.trace("key", json!({ "combo": combo }), format!("press {combo}"), |ops| {
            ops.chrome.key(combo)?;
            ops.chrome.settle(8000);
            Ok(json!({ "key": combo, "__summary": format!("pressed {combo}") }))
        })
    }

    pub fn scroll(&self, direction: &str, amount: Option<i64>) -> Result<Value> {
        self.trace("scroll", json!({ "direction": direction, "amount": amount }), format!("scroll {direction}"), |ops| {
            let r = ops
                .chrome
                .op("scroll", json!({ "dir": direction, "amount": amount }))?;
            let pct = r.get("pct").and_then(Value::as_i64).unwrap_or(0);
            Ok(json!({ "scroll": r, "__summary": format!("scrolled to {pct}%") }))
        })
    }

    pub fn screenshot(&self, label: &str) -> Result<Value> {
        self.trace("screenshot", json!({ "label": label }), format!("screenshot {label}"), |ops| {
            let session = ops.session.borrow();
            let dir = session.as_ref().map(|s| s.dir.clone()).unwrap_or_else(config::sessions_root);
            let name = format!("{:03}-{}.png", session.as_ref().map(Session::events).unwrap_or(0) + 1, crate::session::slugify(label));
            let file = dir.join("steps").join(name);
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let path = ops.chrome.screenshot(&file)?;
            Ok(json!({ "file": path, "__summary": format!("screenshot {label}") }))
        })
    }

    /* ------------------------------------------------------------- session */

    pub fn control(&self, action: &str, label: Option<&str>) -> Result<Value> {
        match action {
            "stop" => {
                // A CLI `session stop` arrives in a fresh process: adopt the
                // current run before finalising it.
                if self.session.borrow().is_none()
                    && let Some(p) = session::read_pointer()
                        && p.dir.exists() {
                            let s = Session::attach(p.dir, self.chrome.clone(), self.cfg.keep_frames)?;
                            *self.session.borrow_mut() = Some(s);
                        }
                let session = self.session.borrow_mut().take();
                session::clear_pointer();
                match session {
                    Some(s) => s.stop(self.store()),
                    None => Ok(json!({ "stopped": false, "reason": "no active session" })),
                }
            }
            "start" => {
                self.ready()?;
                let s = self.session.borrow();
                Ok(json!({
                    "started": true,
                    "dir": s.as_ref().map(|x| x.dir.to_string_lossy().to_string()),
                    "recording": s.as_ref().map(Session::recording),
                }))
            }
            "log" => {
                let s = self.session.borrow();
                Ok(json!({
                    "dir": s.as_ref().map(|x| x.dir.to_string_lossy().to_string()),
                    "lines": s.as_ref().map(|x| x.tail(50)).unwrap_or_default(),
                }))
            }
            "list" => Ok(json!({ "sessions": list_sessions(10) })),
            _ => {
                self.ready()?;
                let s = self.session.borrow();
                Ok(json!({
                    "active": s.is_some(),
                    "label": label,
                    "session": s.as_ref().map(Session::info),
                    "recent": s.as_ref().map(|x| x.tail(5)).unwrap_or_default(),
                    "last": ops_last(self),
                }))
            }
        }
    }

    /* ----------------------------------------------------------- knowledge */

    pub fn nav(&self, query: Option<&str>) -> Result<Value> {
        let map: Value = serde_json::from_str(NAVMAP).unwrap_or_else(|_| json!({ "sections": [] }));
        let q = query.map(|s| s.to_lowercase()).unwrap_or_default();
        let mut sections = Vec::new();
        for section in map.get("sections").and_then(Value::as_array).cloned().unwrap_or_default() {
            let name = section.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            let pages: Vec<Value> = section
                .get("pages")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|p| {
                    if q.is_empty() {
                        return true;
                    }
                    let hay = format!(
                        "{} {} {} {}",
                        name,
                        p.get("name").and_then(Value::as_str).unwrap_or(""),
                        p.get("path").and_then(Value::as_str).unwrap_or(""),
                        p.get("note").and_then(Value::as_str).unwrap_or("")
                    )
                    .to_lowercase();
                    hay.contains(&q)
                })
                .collect();
            if q.is_empty() || !pages.is_empty() {
                let mut s = section.clone();
                if let Some(obj) = s.as_object_mut() {
                    obj.insert("pages".into(), Value::Array(pages));
                }
                sections.push(s);
            }
        }
        Ok(json!({
            "generatedAt": map.get("generatedAt"),
            "store": map.get("store"),
            "sections": sections,
        }))
    }

    pub fn access(&self, role: Option<&str>) -> Value {
        match role {
            None | Some("") => json!({ "markdown": ACCESS }),
            Some(r) => {
                let low = ACCESS.to_lowercase();
                match low.find(&r.to_lowercase()) {
                    None => json!({ "markdown": ACCESS, "note": format!("no section headed \"{r}\"") }),
                    Some(i) => {
                        let start = ACCESS[..i].rfind("\n#").map(|s| s + 1).unwrap_or(0);
                        let end = ACCESS[i..].find("\n## ").map(|e| i + e).unwrap_or(ACCESS.len());
                        json!({ "markdown": &ACCESS[start..end] })
                    }
                }
            }
        }
    }

    pub fn save_store(&self, url: &str) -> Result<Value> {
        config::save_store(url)?;
        Ok(json!({ "storeUrl": url.trim_end_matches('/') }))
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn ops_last(ops: &AdminOps) -> Value {
    let last = ops.last.borrow();
    json!({ "url": last.url, "section": last.section, "page": last.page })
}

/// `box` from the probe is [left, top, width, height] in viewport pixels.
fn bounds_of(hit: &Value) -> Option<[i64; 4]> {
    let b = hit.get("box")?.as_array()?;
    if b.len() != 4 {
        return None;
    }
    let mut out = [0i64; 4];
    for (i, v) in b.iter().enumerate() {
        out[i] = v.as_i64()?;
    }
    Some(out)
}

pub fn absolute_url(store: &str, path: &str) -> String {
    if path.starts_with("http") {
        return path.to_string();
    }
    format!("{}{}{}", store, if path.starts_with('/') { "" } else { "/" }, path)
}

/// Render a page scan the way an agent reads it: a header, then refs, then text.
pub fn format_page(page: &Value, mode: &str) -> String {
    let mut out = String::new();
    let title = page.get("title").and_then(Value::as_str).unwrap_or("BigCommerce");
    let section = page.get("section").and_then(Value::as_str).unwrap_or("");
    let sub = page.get("page").and_then(Value::as_str).unwrap_or("");
    let url = page.get("url").and_then(Value::as_str).unwrap_or("");
    out.push_str(&format!(
        "# {title} : {}{}\n{url}\n",
        if section.is_empty() { "unknown" } else { section },
        if sub.is_empty() { String::new() } else { format!(" / {sub}") }
    ));
    if let Some(frames) = page.get("frames").and_then(Value::as_array) {
        let inner: Vec<String> = frames
            .iter()
            .filter(|f| f.get("depth").and_then(Value::as_u64).unwrap_or(0) > 0)
            .map(|f| {
                f.get("url")
                    .and_then(Value::as_str)
                    .filter(|u| !u.is_empty())
                    .or_else(|| f.get("label").and_then(Value::as_str))
                    .unwrap_or("frame")
                    .to_string()
            })
            .collect();
        if !inner.is_empty() {
            out.push_str(&format!("content frame: {}\n", inner.join(", ")));
        }
    }
    if let Some(heads) = page.get("headings").and_then(Value::as_array) {
        let hs: Vec<&str> = heads.iter().filter_map(|h| h.get("text").and_then(Value::as_str)).collect();
        if !hs.is_empty() {
            out.push_str(&format!("headings: {}\n", hs.join(" | ")));
        }
    }
    if mode != "text" {
        out.push_str("\nelements (ref role \"name\" [state]):\n");
        for e in page.get("elements").and_then(Value::as_array).cloned().unwrap_or_default() {
            let st = e
                .get("state")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(","))
                .unwrap_or_default();
            let href = e.get("href").and_then(Value::as_str).map(|h| format!(" -> {h}")).unwrap_or_default();
            out.push_str(&format!(
                "{}  {} \"{}\"{}{}\n",
                e.get("ref").and_then(Value::as_u64).unwrap_or(0),
                e.get("role").and_then(Value::as_str).unwrap_or(""),
                e.get("name").and_then(Value::as_str).unwrap_or(""),
                if st.is_empty() { String::new() } else { format!(" [{st}]") },
                href
            ));
        }
        if page.get("truncated").and_then(Value::as_bool).unwrap_or(false) {
            out.push_str("... truncated; raise max or use bc_query\n");
        }
    }
    if mode != "elements"
        && let Some(text) = page.get("text").and_then(Value::as_str)
            && !text.is_empty() {
                out.push_str("\n--- page text ---\n");
                out.push_str(text);
                out.push('\n');
            }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute_url_respects_slashes() {
        let store = "https://s.mybigcommerce.com";
        assert_eq!(absolute_url(store, "/manage/products"), "https://s.mybigcommerce.com/manage/products");
        assert_eq!(absolute_url(store, "manage/products"), "https://s.mybigcommerce.com/manage/products");
        assert_eq!(absolute_url(store, "https://x.test/a"), "https://x.test/a");
    }

    #[test]
    fn page_rendering_lists_refs_state_and_text() {
        let page = json!({
            "url": "https://s.mybigcommerce.com/manage/products",
            "title": "",
            "section": "products",
            "page": "add",
            "frames": [
                { "depth": 0, "label": "top", "url": "https://s.mybigcommerce.com/manage/products" },
                { "depth": 1, "label": "content-iframe", "url": "https://s.mybigcommerce.com/admin/index.php?ToDo=viewProducts" }
            ],
            "headings": [{ "text": "Add product" }],
            "elements": [
                { "ref": 0, "role": "textbox", "name": "Product Name *", "state": ["required"] },
                { "ref": 1, "role": "link", "name": "Add", "state": [], "href": "/manage/products/add" }
            ],
            "text": "Add product body",
            "truncated": false
        });
        let out = format_page(&page, "full");
        assert!(out.contains("products / add"), "{out}");
        assert!(out.contains("content-iframe") || out.contains("ToDo=viewProducts"), "{out}");
        assert!(out.contains("0  textbox \"Product Name *\" [required]"), "{out}");
        assert!(out.contains("-> /manage/products/add"), "{out}");
        assert!(out.contains("Add product body"), "{out}");
    }

    #[test]
    fn elements_only_mode_hides_the_text() {
        let page = json!({ "url": "", "section": "orders", "frames": [], "elements": [], "text": "should not appear" });
        assert!(!format_page(&page, "elements").contains("should not appear"));
    }
}
