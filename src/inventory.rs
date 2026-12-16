//! Walks every control panel route and writes a feature inventory.
//!
//! This is the "be exhaustive" half of the docs: it visits each page in the map,
//! records what the page offers (actions, fields, their options), and marks the
//! page honestly. What it cannot do is the one thing a driver cannot fake, an
//! action that needs a human at the keyboard, so those pages say so.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use crate::error::Result;
use crate::paths;
use crate::ops::AdminOps;
use crate::session;

/// What the inventory says about one page.
#[derive(Clone, Copy, PartialEq)]
enum Status {
    /// The page loads and its controls resolve: the driver can act here.
    Supported,
    /// Reachable, but something needs work before an agent can finish a task.
    Wip,
    /// Known from the map or the docs, not exercised here.
    Todo,
}

impl Status {
    fn tag(self) -> &'static str {
        match self {
            Status::Supported => "[Supported]",
            Status::Wip => "[WIP]",
            Status::Todo => "[Todo]",
        }
    }
}

pub fn build(ops: &mut AdminOps, out_dir: &Path) -> Result<Value> {
    let map: Value = serde_json::from_str(&std::fs::read_to_string("knowledge/navmap.json").unwrap_or_default())
        .or_else(|_| serde_json::from_str(include_str!("../knowledge/navmap.json")))
        .unwrap_or_else(|_| json!({ "sections": [] }));
    std::fs::create_dir_all(out_dir.join("features"))?;
    let mut sections_out: BTreeMap<String, (String, Vec<Value>)> = BTreeMap::new();
    let mut pages_total = 0;
    let mut supported = 0;
    let updated = session::iso_now().chars().take(10).collect::<String>();

    for section in map.get("sections").and_then(Value::as_array).cloned().unwrap_or_default() {
        let name = section.get("name").and_then(Value::as_str).unwrap_or("Other").to_string();
        let mut pages = Vec::new();
        for page in section.get("pages").and_then(Value::as_array).cloned().unwrap_or_default() {
            let path = page.get("path").and_then(Value::as_str).unwrap_or("").to_string();
            let label = page.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            if path.is_empty() {
                continue;
            }
            pages_total += 1;
            eprint!("{pages_total:>3} {path} ... ");
            let (status, mut entry) = inspect(ops, &label, &path);
            let image = capture(ops, out_dir, &name, &path, &status);
            if let Some(obj) = entry.as_object_mut() {
                obj.insert("image".into(), json!(image));
                obj.insert("updated".into(), json!(updated));
            }
            eprintln!("{}", status.tag());
            if status == Status::Supported {
                supported += 1;
            }
            if let Some(obj) = entry.as_object_mut() {
                obj.insert("status".into(), json!(status.tag()));
            }
            pages.push(entry);
        }
        if !pages.is_empty() {
            sections_out.insert(name.clone(), (section_name(section.get("name")), pages));
        }
    }

    // One markdown file per section plus the machine record.
    let mut record = Vec::new();
    for (key, (name, pages)) in &sections_out {
        let md = render_section(name, pages, &updated);
        let file = out_dir.join("features").join(format!("{}.md", slug(key)));
        std::fs::write(&file, md)?;
        record.push(json!({ "section": name, "file": file.to_string_lossy(), "pages": pages }));
    }
    let index = render_index(&sections_out, pages_total, supported);
    std::fs::write(out_dir.join("features").join("README.md"), index)?;
    std::fs::write(
        out_dir.join("features").join("_inventory.json"),
        serde_json::to_string_pretty(&json!({
            "generatedAt": session::iso_now(),
            "pages": pages_total,
            "supported": supported,
            "sections": record,
        }))
        .unwrap_or_default(),
    )?;
    Ok(json!({
        "pages": pages_total,
        "supported": supported,
        "sections": sections_out.len(),
        "out": out_dir.display().to_string(),
    }))
}

/// Visit one route and record what is on it.
fn inspect(ops: &mut AdminOps, label: &str, path: &str) -> (Status, Value) {
    let path = &paths::clean(path);
    let mut entry = json!({
        "name": label,
        "path": path,
        "title": "",
        "actions": [],
        "fields": [],
        "tables": 0,
        "notes": [],
    });
    if ops.goto(path).is_err() {
        entry["notes"] = json!(["page did not load"]);
        return (Status::Todo, entry);
    }
    let page = match ops.page("elements", 600, 800) {
        Ok(page) => page,
        Err(err) => {
            entry["notes"] = json!([format!("scan failed: {err}")]);
            return (Status::Todo, entry);
        }
    };
    let url = page.get("url").and_then(Value::as_str).unwrap_or("");
    let title = page
        .get("headings")
        .and_then(Value::as_array)
        .and_then(|h| h.first())
        .and_then(|h| h.get("text"))
        .and_then(Value::as_str)
        .unwrap_or(label)
        .to_string();
    entry["title"] = json!(title);
    entry["url"] = json!(url.split(['?', '#']).next().unwrap_or(url));

    // A route that lands on the login page is not a feature we can drive.
    if !url.contains("/manage") && !url.contains("/admin") {
        entry["notes"] = json!([format!("redirected to {url}")]);
        return (Status::Todo, entry);
    }

    let mut actions: Vec<String> = Vec::new();
    let mut fields: Vec<Value> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut needs_human = false;
    let mut table_links = 0;
    for e in page.get("elements").and_then(Value::as_array).cloned().unwrap_or_default() {
        // Shell chrome is the same on every page; record the frame, not this.
        if e.get("f").and_then(Value::as_u64) == Some(0) {
            continue;
        }
        let role = e.get("role").and_then(Value::as_str).unwrap_or("");
        let name = e.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let input_type = e.get("inputType").and_then(Value::as_str).unwrap_or("");
        match role {
            "button" | "link" | "menuitem" | "tab" => {
                if name.is_empty() || name.len() > 80 {
                    continue;
                }
                // A link inside a data row is a record, not an action.
                if e.get("inTable").and_then(Value::as_bool) == Some(true) {
                    table_links += 1;
                    continue;
                }
                if !actions.contains(&name) {
                    actions.push(name);
                }
            }
            "textbox" | "checkbox" | "radio" | "combobox" | "switch" => {
                if input_type == "file" {
                    needs_human = true;
                    notes.push(format!("file input: {name}"));
                }
                let options = e.get("options").cloned().unwrap_or(Value::Null);
                fields.push(json!({
                    "role": role,
                    "name": name,
                    "type": if input_type.is_empty() { role } else { input_type },
                    "required": e.get("state").and_then(Value::as_array)
                        .map(|a| a.iter().any(|s| s == "required")).unwrap_or(false),
                    "options": options,
                }));
            }
            _ => {}
        }
        if actions.len() > 60 {
            break;
        }
    }
    if let Some(frames) = page.get("frames").and_then(Value::as_array) {
        let foreign = frames
            .iter()
            .filter(|f| f.get("depth").and_then(Value::as_u64).unwrap_or(0) > 0)
            .filter(|f| {
                let u = f.get("url").and_then(Value::as_str).unwrap_or("");
                !u.contains("mybigcommerce.com") && !u.is_empty() && !u.starts_with("about:")
            })
            .count();
        if foreign > 0 {
            needs_human = true;
            notes.push(format!("{foreign} cross-origin frame(s)"));
        }
    }
    let actions_sorted = dedupe(actions);
    if table_links > 0 {
        notes.push(format!("{table_links} links inside table rows"));
    }
    entry["actions"] = json!(actions_sorted);
    entry["fields"] = json!(dedupe_values(fields));
    entry["notes"] = json!(notes);
    // An embedded app page rendered on its own has no shell around it, so its
    // controls never mount: it has to be reached from its section page.
    // A third-party app install page is not a control panel feature we drive.
    if path.starts_with("/manage/app/") {
        notes.push("third-party app page: installed and managed by the app".to_string());
        entry["notes"] = json!(notes);
        return (Status::Todo, entry);
    }
    if path.contains("/microapps/")
        && actions_sorted.is_empty()
        && entry["fields"].as_array().map(|f| f.is_empty()).unwrap_or(true)
    {
        notes.push("embedded app page: open it from its section page, not directly".to_string());
        entry["notes"] = json!(notes);
        return (Status::Wip, entry);
    }
    let status = if needs_human {
        Status::Wip
    } else if actions_sorted.is_empty() && entry["fields"].as_array().map(|f| f.is_empty()).unwrap_or(true) {
        notes.push("no controls resolved: the page may be an empty list or image-only".to_string());
        entry["notes"] = json!(notes);
        Status::Todo
    } else {
        Status::Supported
    };
    (status, entry)
}

/// One JPEG per page, at the moment the inventory ran.
fn capture(ops: &mut AdminOps, out_dir: &Path, section: &str, path: &str, status: &Status) -> Option<String> {
    // A page the crawl could not confirm has nothing worth a picture.
    if *status == Status::Todo {
        return None;
    }
    let name = format!("{}.jpg", slug(path.trim_start_matches("/manage/").trim_matches('/')));
    let dir = out_dir.join("features").join("images").join(slug(section));
    let file = dir.join(&name);
    ops.screenshot_jpeg_to(&file, 60).ok()?;
    Some(format!(
        "images/{}/{}",
        slug(section),
        name
    ))
}

fn section_name(raw: Option<&Value>) -> String {
    raw.and_then(Value::as_str).unwrap_or("Other").to_string()
}

fn render_section(name: &str, pages: &[Value], updated: &str) -> String {
    let supported = pages.iter().filter(|p| p["status"] == "[Supported]").count();
    let mut out = format!(
        "# {name}\n\n{} pages, {} supported by the MCP driver. Updated {updated}.\n\nStatus legend is in [README.md](README.md).\n",
        pages.len(),
        supported
    );
    for p in pages {
        let title = p.get("title").and_then(Value::as_str).unwrap_or("");
        let status = p.get("status").and_then(Value::as_str).unwrap_or("");
        let path = p.get("path").and_then(Value::as_str).unwrap_or("");
        let date = p.get("updated").and_then(Value::as_str).unwrap_or("");
        out.push_str(&format!("\n## {title} {status}\n\n`{path}` - updated {date}\n"));
        if let Some(image) = p.get("image").and_then(Value::as_str) {
            let alt = title.replace('[', "(").replace(']', ")");
            out.push_str(&format!("\n![{alt}]({image})\n"));
        }
        if let Some(actions) = p.get("actions").and_then(Value::as_array)
            && !actions.is_empty() {
                let list: Vec<&str> = actions.iter().filter_map(Value::as_str).collect();
                out.push_str(&format!("\nActions: {}.\n", list.join(", ")));
            }
        if let Some(fields) = p.get("fields").and_then(Value::as_array) {
            for f in fields {
                let name = f.get("name").and_then(Value::as_str).unwrap_or("");
                let kind = f.get("type").and_then(Value::as_str).unwrap_or("");
                let required = f.get("required").and_then(Value::as_bool).unwrap_or(false);
                let options = f.get("options").and_then(Value::as_array);
                let opt_note = match options {
                    Some(opts) if !opts.is_empty() => format!(
                        ", options: {}",
                        opts.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
                    ),
                    _ => String::new(),
                };
                out.push_str(&format!(
                    "\n- field `{name}` ({kind}{}{opt_note})",
                    if required { ", required" } else { "" }
                ));
            }
            if !fields.is_empty() {
                out.push('\n');
            }
        }
        if let Some(notes) = p.get("notes").and_then(Value::as_array) {
            let list: Vec<&str> = notes.iter().filter_map(Value::as_str).collect();
            if !list.is_empty() {
                out.push_str(&format!("\nNotes: {}.\n", list.join("; ")));
            }
        }
    }
    out
}

fn render_index(sections: &BTreeMap<String, (String, Vec<Value>)>, pages: usize, supported: usize) -> String {
    let mut out = String::from(
        "# Control panel features\n\nEvery page in the control panel map, what it offers, and whether the MCP driver can act on it.\n\n## Status\n\n| Tag | Meaning |\n| --- | --- |\n| `[Supported]` | The page loads and its controls resolve, so the driver can operate it today. |\n| `[WIP]` | Reachable, but something blocks a full task: a file upload needs a human, or a cross-origin frame is out of reach. |\n| `[Todo]` | Listed in the map or the docs, not verified here. The page did not load, or it needs a channel or app that is not connected. |\n\nA tag describes the driver, not the platform: `[Supported]` means an agent can see and press the controls. It does not mean every workflow on the page has a documented recipe.\n\n",
    );
    out.push_str(&format!("{} pages, {} `[Supported]`.\n\n## Sections\n", pages, supported));
    for (name, pages) in sections.values() {
        let file = slug(name);
        let supported = pages.iter().filter(|p| p["status"] == "[Supported]").count();
        out.push_str(&format!(
            "- [{name}]({file}.md) - {} pages, {} supported\n",
            pages.len(),
            supported
        ));
    }
    out.push_str("\nGenerated by `bigcommerce-admin-ui-mcp inventory`. Re-run it after a crawl when the platform ships new pages.\n");
    out
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn dedupe(mut items: Vec<String>) -> Vec<String> {
    items.dedup();
    items
}

fn dedupe_values(items: Vec<Value>) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    items
        .into_iter()
        .filter(|v| {
            let key = format!(
                "{}|{}|{}",
                v.get("name").and_then(Value::as_str).unwrap_or(""),
                v.get("role").and_then(Value::as_str).unwrap_or(""),
                v.get("type").and_then(Value::as_str).unwrap_or("")
            );
            seen.insert(key)
        })
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_file_names() {
        assert_eq!(slug("Analytics NEW"), "analytics-new");
        assert_eq!(slug("B2B"), "b2b");
        assert_eq!(slug("  Products  "), "products");
    }

    #[test]
    fn duplicate_fields_collapse_to_one_row() {
        let rows = vec![
            json!({ "name": "SKU", "role": "textbox", "type": "text" }),
            json!({ "name": "SKU", "role": "textbox", "type": "text" }),
            json!({ "name": "Brand", "role": "combobox", "type": "select-one" }),
        ];
        assert_eq!(dedupe_values(rows).len(), 2);
    }

    #[test]
    fn a_section_lists_its_pages_with_their_tag() {
        let pages = vec![json!({
            "name": "Add product", "title": "Add product", "path": "/manage/products/add",
            "status": "[Supported]", "actions": ["Save", "Cancel"],
            "fields": [{ "name": "Product Name *", "type": "text", "required": true }],
            "notes": [],
        })];
        let md = render_section("Products", &pages, "2026-12-16");
        assert!(md.contains("## Add product [Supported]"));
        assert!(md.contains("`/manage/products/add`"));
        assert!(md.contains("Actions: Save, Cancel."));
        assert!(md.contains("field `Product Name *` (text, required)"));
    }
}
