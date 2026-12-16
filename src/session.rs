//! Audit trail and screen recording for one agent run.
//!
//! Every tool call is appended to `audit.jsonl` (what was asked, against which
//! page, what came back). Mutating calls also keep a screenshot of the result.
//! A background thread grabs a frame on an interval, and `stop` turns those
//! frames into an mp4 with their real timings, plus a report that reads as a
//! step by step account of the run.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::chrome::Chrome;
use crate::config;
use crate::error::{AppError, Result};

const MUTATING: [&str; 6] = ["goto", "click", "type", "select", "key", "scroll"];

pub struct Event {
    pub tool: String,
    pub args: Value,
    pub ok: bool,
    pub ms: u64,
    pub label: String,
    pub section: String,
    pub url: String,
    pub summary: Option<String>,
    pub error: Option<String>,
}

pub struct Session {
    pub dir: PathBuf,
    chrome: Chrome,
    recording: Arc<AtomicBool>,
    seq: AtomicU64,
    frames: Arc<AtomicU64>,
    steps: Mutex<Vec<Value>>,
    shot: Arc<Mutex<()>>,
    keep_frames: bool,
    started: String,
}

impl Session {
    pub fn create(
        label: &str,
        chrome: Chrome,
        record: bool,
        interval_ms: u64,
        keep_frames: bool,
    ) -> Result<Self> {
        let started = iso_now();
        let dir = config::sessions_root().join(format!("{}-{}", stamp_dir(), slugify(label)));
        fs::create_dir_all(dir.join("frames"))?;
        fs::create_dir_all(dir.join("steps"))?;
        fs::write(
            dir.join("session.json"),
            serde_json::to_string_pretty(&json!({ "startedAt": started, "label": label })).unwrap_or_default(),
        )?;
        let session = Self {
            dir,
            chrome,
            recording: Arc::new(AtomicBool::new(false)),
            seq: AtomicU64::new(0),
            frames: Arc::new(AtomicU64::new(0)),
            steps: Mutex::new(Vec::new()),
            shot: Arc::new(Mutex::new(())),
            keep_frames,
            started,
        };
        if record {
            session.start_recording(interval_ms);
        }
        Ok(session)
    }

    /// Join a run another process created (a CLI call after an MCP call), so
    /// the audit trail and the video cover the whole task, not one command.
    pub fn attach(dir: PathBuf, chrome: Chrome, keep_frames: bool) -> Result<Self> {
        let started = fs::read_to_string(dir.join("session.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| v.get("startedAt").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(iso_now);
        fs::create_dir_all(dir.join("frames"))?;
        fs::create_dir_all(dir.join("steps"))?;
        // Continue the counters where the previous process left them, so step
        // numbering in the audit log stays monotonic across a whole run.
        let seq = count_lines(&dir.join("audit.jsonl"));
        let frames = count_lines(&dir.join("frames.jsonl"));
        Ok(Self {
            dir,
            chrome,
            recording: Arc::new(AtomicBool::new(false)),
            seq: AtomicU64::new(seq),
            frames: Arc::new(AtomicU64::new(frames)),
            steps: Mutex::new(Vec::new()),
            shot: Arc::new(Mutex::new(())),
            keep_frames,
            started,
        })
    }

    pub fn resume_recording(&self, interval_ms: u64) {
        self.start_recording(interval_ms);
    }

    fn start_recording(&self, interval_ms: u64) {
        if self.recording.swap(true, Ordering::Relaxed) {
            return;
        }
        let chrome = self.chrome.clone();
        let dir = self.dir.clone();
        let flag = self.recording.clone();
        let frames = self.frames.clone();
        let shot = self.shot.clone();
        std::thread::spawn(move || {
            while flag.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(interval_ms));
                if !flag.load(Ordering::Relaxed) {
                    break;
                }
                let n = frames.fetch_add(1, Ordering::Relaxed) + 1;
                let _guard = shot.lock().unwrap_or_else(|e| e.into_inner());
                let name = format!("{}-{:05}.png", std::process::id(), n);
                let file = dir.join("frames").join(&name);
                if chrome.screenshot(&file).is_ok() {
                    let _ = append_line(
                        &dir.join("frames.jsonl"),
                        &json!({ "file": format!("frames/{name}"), "ts": now_ms() }).to_string(),
                    );
                }
            }
        });
    }

    pub fn recording(&self) -> bool {
        self.recording.load(Ordering::Relaxed)
    }

    pub fn events(&self) -> u64 {
        self.seq.load(Ordering::Relaxed)
    }

    pub fn frames(&self) -> u64 {
        self.frames.load(Ordering::Relaxed)
    }

    pub fn info(&self) -> Value {
        json!({
            "dir": self.dir.to_string_lossy(),
            "recording": self.recording(),
            "events": self.events(),
            "frames": self.frames(),
            "startedAt": self.started,
        })
    }

    /// Append one tool call to the audit trail, screenshotting the outcome when
    /// the call could have changed something.
    pub fn event(&self, ev: Event) -> Result<()> {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let mut screenshot: Option<String> = None;
        if MUTATING.contains(&ev.tool.as_str()) {
            let name = format!(
                "{:03}-{}.png",
                seq,
                slugify(if ev.label.is_empty() { &ev.tool } else { &ev.label })
            );
            let _guard = self.shot.lock().unwrap_or_else(|e| e.into_inner());
            if self.chrome.screenshot(&self.dir.join("steps").join(&name)).is_ok() {
                screenshot = Some(format!("steps/{name}"));
                self.steps.lock().unwrap_or_else(|e| e.into_inner()).push(json!({
                    "seq": seq, "tool": ev.tool, "label": ev.label, "shot": name, "ok": ev.ok, "at": iso_now(),
                }));
            }
        }
        let line = json!({
            "seq": seq,
            "at": iso_now(),
            "ms": ev.ms,
            "tool": ev.tool,
            "args": ev.args,
            "ok": ev.ok,
            "section": ev.section,
            "url": ev.url,
            "summary": ev.summary,
            "screenshot": screenshot,
            "error": ev.error,
        });
        append_line(&self.dir.join("audit.jsonl"), &line.to_string())
    }

    pub fn save_refs(&self, refs: &Vec<Value>) -> Result<()> {
        fs::write(self.dir.join("refs.json"), serde_json::to_string(refs).unwrap_or_default())?;
        Ok(())
    }

    pub fn load_refs(&self) -> Vec<Value> {
        fs::read_to_string(self.dir.join("refs.json"))
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn tail(&self, limit: usize) -> Vec<Value> {
        let Ok(raw) = fs::read_to_string(self.dir.join("audit.jsonl")) else {
            return Vec::new();
        };
        let all: Vec<Value> = raw
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        let skip = all.len().saturating_sub(limit);
        all[skip..].to_vec()
    }

    /// Frames -> mp4, each frame held until the next one was taken.
    fn build_video(&self) -> Option<PathBuf> {
        let raw = fs::read_to_string(self.dir.join("frames.jsonl")).ok()?;
        let mut present: Vec<(String, u64)> = Vec::new();
        for line in raw.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
            let (Some(file), Some(ts)) = (v.get("file").and_then(Value::as_str), v.get("ts").and_then(Value::as_u64))
            else {
                continue;
            };
            if self.dir.join(file).exists() {
                present.push((file.to_string(), ts));
            }
        }
        if present.is_empty() {
            return None;
        }
        if present.len() == 1 {
            let first = present[0].clone();
            present.push((first.0, first.1 + 1000));
        }
        let mut list = String::new();
        for (i, (file, ts)) in present.iter().enumerate() {
            let dur = match present.get(i + 1) {
                Some((_, next)) => ((next.saturating_sub(*ts)) as f64 / 1000.0).clamp(0.1, 30.0),
                None => 0.6,
            };
            list.push_str(&format!("file '{file}'\nduration {dur:.3}\n"));
        }
        let list_path = self.dir.join("frames.txt");
        fs::write(&list_path, list).ok()?;
        let out = self.dir.join("video.mp4");
        let status = std::process::Command::new("ffmpeg")
            .args([
                "-y",
                "-f",
                "concat",
                "-safe",
                "0",
                "-i",
                &list_path.to_string_lossy(),
                // ffmpeg 9 dropped -vsync in favour of -fps_mode.
                "-fps_mode",
                "vfr",
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
                &out.to_string_lossy(),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .ok()?;
        if !status.success() {
            return None;
        }
        if !self.keep_frames {
            let _ = fs::remove_dir_all(self.dir.join("frames"));
        }
        Some(out)
    }

    fn build_report(&self, store: &str, video: bool) -> Result<PathBuf> {
        let lines = self.tail(1000);
        let mut rows = String::new();
        for l in &lines {
            let ok = l.get("ok").and_then(Value::as_bool).unwrap_or(true);
            let at = l.get("at").and_then(Value::as_str).unwrap_or("");
            let shot = l.get("screenshot").and_then(Value::as_str);
            rows.push_str(&format!(
                "<tr{cls}><td>{seq}</td><td>{time}</td><td><b>{tool}</b></td><td>{label}</td><td>{section}</td><td>{result}</td><td>{shot}</td></tr>\n",
                cls = if ok { "" } else { " class=\"bad\"" },
                seq = l.get("seq").and_then(Value::as_u64).unwrap_or(0),
                time = time_of(at),
                tool = esc(l.get("tool").and_then(Value::as_str).unwrap_or("")),
                label = esc(l.get("summary").and_then(Value::as_str).or_else(|| l.get("args").and_then(Value::as_str)).unwrap_or("")),
                section = esc(l.get("section").and_then(Value::as_str).unwrap_or("")),
                result = esc(l.get("error").and_then(Value::as_str).unwrap_or("ok")),
                shot = shot.map(|s| format!("<a href=\"{}\">shot</a>", esc(s))).unwrap_or_default(),
            ));
        }
        let video_link = if video { "<a href=\"video.mp4\">recording</a>" } else { "no recording" };
        let html = format!(
            "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>BigCommerce admin run {name}</title>\n<style>\n:root{{color-scheme:light dark;--fg:#111;--bg:#fff;--mut:#666;--line:#e5e5e5;--bad:#b00020}}\n@media (prefers-color-scheme:dark){{:root{{--fg:#eee;--bg:#161616;--mut:#9a9a9a;--line:#2c2c2c;--bad:#ff6b6b}}}}\nbody{{margin:0;padding:2rem;font:15px/1.5 ui-sans-serif,system-ui,-apple-system,sans-serif;background:var(--bg);color:var(--fg)}}\nh1{{font-size:1.15rem;margin:0 0 .25rem}}\np.meta{{color:var(--mut);margin:0 0 1.5rem}}\ntable{{border-collapse:collapse;width:100%;font-size:13px}}\nth,td{{text-align:left;padding:.4rem .5rem;border-bottom:1px solid var(--line);vertical-align:top}}\nth{{color:var(--mut);font-weight:600}}\ntr.bad td{{color:var(--bad)}}\na{{color:inherit}}\n</style></head><body>\n<h1>BigCommerce control panel run</h1>\n<p class=\"meta\">{store} - {count} audited steps - started {started} - {video}</p>\n<table><thead><tr><th>#</th><th>time</th><th>action</th><th>what</th><th>section</th><th>result</th><th></th></tr></thead>\n<tbody>\n{rows}</tbody></table>\n</body></html>\n",
            name = esc(&self.dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()),
            store = esc(store),
            count = lines.len(),
            started = esc(&self.started),
            video = video_link,
            rows = rows,
        );
        let file = self.dir.join("report.html");
        fs::write(&file, html)?;
        Ok(file)
    }

    pub fn stop(&self, store: &str) -> Result<Value> {
        self.recording.store(false, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(400));
        let video = self.build_video();
        let report = self.build_report(store, video.is_some())?;
        Ok(json!({
            "dir": self.dir.to_string_lossy(),
            "video": video.map(|v| v.to_string_lossy().to_string()),
            "report": report.to_string_lossy(),
            "events": self.events(),
            "frames": self.frames(),
        }))
    }
}

fn count_lines(file: &Path) -> u64 {
    fs::read_to_string(file)
        .map(|raw| raw.lines().filter(|l| !l.trim().is_empty()).count() as u64)
        .unwrap_or(0)
}

fn append_line(file: &Path, line: &str) -> Result<()> {
    let mut f = OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(f, "{line}")?;
    Ok(())
}

pub struct Pointer {
    pub dir: PathBuf,
    pub started_ms: u64,
}

fn pointer_path() -> std::path::PathBuf {
    config::home().join(".local/state/bigcommerce-admin-ui-mcp/current.json")
}

pub fn read_pointer() -> Option<Pointer> {
    let raw = fs::read_to_string(pointer_path()).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    Some(Pointer {
        dir: PathBuf::from(v.get("dir")?.as_str()?),
        started_ms: v.get("startedMs")?.as_u64()?,
    })
}

pub fn write_pointer(dir: &Path) -> Result<()> {
    let path = pointer_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, json!({ "dir": dir.to_string_lossy(), "startedMs": now_ms() }).to_string())?;
    Ok(())
}

pub fn clear_pointer() {
    let _ = fs::remove_file(pointer_path());
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
        if out.len() >= 40 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() { "step".to_string() } else { trimmed }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn stamp_dir() -> String {
    let iso = iso_now();
    let date = iso.split('T').next().unwrap_or("1970-01-01");
    let time: String = iso
        .split('T')
        .nth(1)
        .unwrap_or("000000")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(6)
        .collect();
    format!("{date}-{time}")
}

fn time_of(iso: &str) -> String {
    iso.split('T').nth(1).map(|t| t.chars().take(8).collect()).unwrap_or_default()
}

/// ISO 8601 UTC without pulling in a date library.
pub fn iso_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Howard Hinnant's days-to-civil conversion.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn list_sessions(limit: usize) -> Vec<String> {
    let Ok(entries) = fs::read_dir(config::sessions_root()) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names.reverse();
    names.into_iter().take(limit).map(|n| config::sessions_root().join(n).to_string_lossy().to_string()).collect()
}

impl From<AppError> for std::io::Error {
    fn from(err: AppError) -> Self {
        std::io::Error::other(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_filesystem_safe() {
        assert_eq!(slugify("Click \"Add product\""), "click-add-product");
        assert_eq!(slugify("   "), "step");
        assert_eq!(slugify("a".repeat(80).as_str()).len(), 40);
    }

    #[test]
    fn civil_dates_match_the_epoch() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        // 2026-12-16 is 20803 days after the epoch.
        assert_eq!(civil_from_days(20_803), (2026, 12, 16));
    }

    #[test]
    fn iso_is_iso() {
        let now = iso_now();
        assert_eq!(now.len(), 20, "unexpected shape: {now}");
        assert!(now.ends_with('Z'));
        assert_eq!(now.as_bytes()[4], b'-');
        assert_eq!(now.as_bytes()[10], b'T');
    }

    #[test]
    fn report_escapes_markup_so_a_page_cannot_inject_html() {
        assert_eq!(esc("<script>&\"x\"</script>"), "&lt;script&gt;&amp;&quot;x&quot;&lt;/script&gt;");
    }
}
