//! Audit trail and screen recording for one agent run.
//!
//! Every tool call is appended to `audit.jsonl` (what was asked, against which
//! page, what came back). Calls that could have changed something also keep a
//! screenshot of the result. The browser streams screencast frames into
//! `frames/` while the run is live, and `stop` turns those frames into an mp4
//! with their real timings plus a report that reads as a step by step account.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::config;
use crate::error::Result;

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
    seq: u64,
    steps: usize,
    started: String,
    keep_frames: bool,
}

impl Session {
    pub fn create(label: &str) -> Result<Self> {
        let started = iso_now();
        let dir = config::sessions_root().join(format!("{}-{}", stamp_dir(), slugify(label)));
        fs::create_dir_all(dir.join("frames"))?;
        fs::create_dir_all(dir.join("steps"))?;
        fs::write(
            dir.join("session.json"),
            serde_json::to_string_pretty(&json!({ "startedAt": started, "label": label })).unwrap_or_default(),
        )?;
        Ok(Self {
            dir,
            seq: 0,
            steps: 0,
            started,
            keep_frames: config::load().map(|c| c.keep_frames).unwrap_or(false),
        })
    }

    /// Join a run another process created, so a CLI call lands in the same
    /// audit trail and video as the session it belongs to.
    pub fn attach(dir: PathBuf) -> Result<Self> {
        let started = fs::read_to_string(dir.join("session.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| v.get("startedAt").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(iso_now);
        fs::create_dir_all(dir.join("frames"))?;
        fs::create_dir_all(dir.join("steps"))?;
        let seq = count_lines(&dir.join("audit.jsonl"));
        let steps = count_files(&dir.join("steps"));
        Ok(Self {
            dir,
            seq,
            steps,
            started,
            keep_frames: config::load().map(|c| c.keep_frames).unwrap_or(false),
        })
    }

    pub fn next_seq(&self) -> u64 {
        self.seq + 1
    }

    pub fn info(&self) -> Value {
        json!({
            "dir": self.dir.to_string_lossy(),
            "events": self.seq,
            "steps": self.steps,
            "frames": count_files(&self.dir.join("frames")),
            "startedAt": self.started,
        })
    }

    /// Append one tool call, with the screenshot already taken by the caller.
    pub fn event(&mut self, ev: Event, shot: Option<String>) -> Result<()> {
        self.seq += 1;
        if shot.is_some() {
            self.steps += 1;
        }
        let line = json!({
            "seq": self.seq,
            "at": iso_now(),
            "ms": ev.ms,
            "tool": ev.tool,
            "label": ev.label,
            "args": ev.args,
            "ok": ev.ok,
            "section": ev.section,
            "url": ev.url,
            "summary": ev.summary,
            "screenshot": shot,
            "error": ev.error,
        });
        append_line(&self.dir.join("audit.jsonl"), &line.to_string())
    }

    pub fn save_refs(&self, refs: &[Value]) -> Result<()> {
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
        present.sort_by_key(|(_, ts)| *ts);
        if present.len() == 1 {
            let first = present[0].clone();
            present.push((first.0, first.1 + 1000));
        }
        let mut list = String::new();
        for (i, (file, ts)) in present.iter().enumerate() {
            let dur = match present.get(i + 1) {
                Some((_, next)) => ((next.saturating_sub(*ts)) as f64 / 1000.0).clamp(0.1, 30.0),
                None => 0.8,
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
                label = esc(
                    l.get("summary")
                        .and_then(Value::as_str)
                        .or_else(|| l.get("label").and_then(Value::as_str))
                        .unwrap_or("")
                ),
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
        let video = self.build_video();
        let report = self.build_report(store, video.is_some())?;
        Ok(json!({
            "dir": self.dir.to_string_lossy(),
            "video": video.map(|v| v.to_string_lossy().to_string()),
            "report": report.to_string_lossy(),
            "events": self.seq,
            "steps": self.steps,
        }))
    }
}

fn append_line(file: &Path, line: &str) -> Result<()> {
    let mut f = OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(f, "{line}")?;
    Ok(())
}

fn count_lines(file: &Path) -> u64 {
    fs::read_to_string(file)
        .map(|raw| raw.lines().filter(|l| !l.trim().is_empty()).count() as u64)
        .unwrap_or(0)
}

fn count_files(dir: &Path) -> usize {
    fs::read_dir(dir).map(|d| d.filter_map(|e| e.ok()).count()).unwrap_or(0)
}

pub struct Pointer {
    pub dir: PathBuf,
    pub started_ms: u64,
}

fn pointer_path() -> PathBuf {
    config::home().join(".local/state/bigcommerce-admin-ui-mcp/current.json")
}

pub fn read_pointer() -> Option<Pointer> {
    let raw = fs::read_to_string(pointer_path()).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    Some(Pointer { dir: PathBuf::from(v.get("dir")?.as_str()?), started_ms: v.get("startedMs")?.as_u64()? })
}

pub fn write_pointer(dir: &Path) -> Result<()> {
    let path = pointer_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, json!({ "dir": dir.to_string_lossy(), "startedMs": now_ms() }).to_string())?;
    Ok(())
}

fn last_url_path() -> PathBuf {
    config::home().join(".local/state/bigcommerce-admin-ui-mcp/last-url.txt")
}

/// Remember the page so the next process picks up where this one stopped.
/// Each CLI command starts its own browser, and a blank tab is not a session.
pub fn save_last_url(url: &str) {
    let path = last_url_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, url);
}

pub fn load_last_url() -> Option<String> {
    let url = fs::read_to_string(last_url_path()).ok()?;
    let url = url.trim().to_string();
    if url.is_empty() || url.starts_with("about:") { None } else { Some(url) }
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
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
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
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, (rem % 3600) / 60, rem % 60)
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
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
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
    names
        .into_iter()
        .take(limit)
        .map(|n| config::sessions_root().join(n).to_string_lossy().to_string())
        .collect()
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
