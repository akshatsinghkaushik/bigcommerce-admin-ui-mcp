//! Watches the public BigCommerce changelog and reports what is new.
//!
//! The docs site publishes its changelog as markdown, which is the only parser
//! this needs. A snapshot lives beside the features inventory, so "what changed
//! since last time" is a set difference rather than a guess.

use std::path::Path;

use serde_json::{Value, json};

use crate::error::{AppError, Result};
use crate::session;

pub const URL: &str = "https://docs.bigcommerce.com/changelog.md";

pub fn run(out_dir: &Path, update: bool) -> Result<Value> {
    let url = std::env::var("BC_CHANGELOG_URL").unwrap_or_else(|_| URL.to_string());
    let body = fetch(&url)?;
    let entries = parse(&body);
    if entries.is_empty() {
        return Err(AppError::new("changelog_empty", format!("no dated entries found at {url}")));
    }
    let snapshot_path = out_dir.join("features").join("_changelog.json");
    let previous: Vec<Value> = std::fs::read_to_string(&snapshot_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| v.get("entries").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    let known: std::collections::HashSet<String> = previous
        .iter()
        .map(|e| {
            format!(
                "{}|{}",
                e.get("date").and_then(Value::as_str).unwrap_or(""),
                e.get("title").and_then(Value::as_str).unwrap_or("")
            )
        })
        .collect();
    let new_entries: Vec<&Value> = entries
        .iter()
        .filter(|e| {
            !known.contains(&format!(
                "{}|{}",
                e.get("date").and_then(Value::as_str).unwrap_or(""),
                e.get("title").and_then(Value::as_str).unwrap_or("")
            ))
        })
        .collect();

    if update || previous.is_empty() {
        std::fs::create_dir_all(out_dir.join("features"))?;
        std::fs::write(
            &snapshot_path,
            serde_json::to_string_pretty(&json!({
                "fetchedAt": session::iso_now(),
                "source": url,
                "entries": entries,
            }))
            .unwrap_or_default(),
        )?;
    }
    Ok(json!({
        "source": url,
        "entries": entries.len(),
        "new": new_entries.iter().map(|e| json!({
            "date": e.get("date"),
            "title": e.get("title"),
        })).collect::<Vec<_>>(),
        "snapshot": snapshot_path.to_string_lossy(),
        "wrote": update || previous.is_empty(),
    }))
}

fn fetch(url: &str) -> Result<String> {
    let out = std::process::Command::new("curl")
        .args(["-sL", "--max-time", "25", url])
        .output()
        .map_err(|e| AppError::new("curl_missing", format!("curl is needed to read the changelog: {e}")))?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err(AppError::new("fetch_failed", format!("could not fetch {url}")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// The file is markdown: a bold date line, then an `##` title.
fn parse(body: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let mut date: Option<String> = None;
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("**") {
            if let Some(inner) = rest.strip_suffix("**") {
                let looks_like_date = inner.len() == 10
                    && inner.as_bytes()[4] == b'-'
                    && inner.as_bytes()[7] == b'-'
                    && inner.chars().all(|c| c.is_ascii_digit() || c == '-');
                if looks_like_date {
                    date = Some(inner.to_string());
                    continue;
                }
            }
        }
        if let Some(title) = trimmed.strip_prefix("## ") {
            if let Some(d) = date.take() {
                let title = title.trim();
                if !title.is_empty() && !title.eq_ignore_ascii_case("Changelog") {
                    out.push(json!({ "date": d, "title": title }));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_date_then_title() {
        let body = "# Changelog\n\n**2026-12-14**\n\n## A new payment method name\n\ntext\n\n**2026-12-10**\n\n## Something else\n";
        let entries = parse(body);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0]["date"], "2026-12-14");
        assert_eq!(entries[0]["title"], "A new payment method name");
        assert_eq!(entries[1]["title"], "Something else");
    }

    #[test]
    fn a_title_without_a_date_is_skipped() {
        let entries = parse("## Orphan title\n\n**2026-12-14**\n\n## Paired\n");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["title"], "Paired");
    }

    #[test]
    fn the_year_index_is_not_an_entry() {
        let body = "**2026-12-14**\n\n## Real entry\n\nBrowse by year: [2025](x)\n";
        assert_eq!(parse(body).len(), 2 - 1);
    }
}
