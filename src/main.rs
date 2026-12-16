//! Entry point. With no arguments it speaks MCP on stdio. With a subcommand it
//! is a small CLI over the same operations, which is how the control panel map
//! is crawled and how the driver is exercised by hand.

mod chrome;
mod config;
mod error;
mod mcp;
mod ops;
mod probe;
mod session;

use std::collections::BTreeMap;

use serde_json::{Value, json};

use error::Result;
use ops::AdminOps;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match run(&args) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{err}");
            1
        }
    };
    std::process::exit(code);
}

fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str) {
        None => serve(),
        Some("--help") | Some("-h") | Some("help") => {
            usage();
            Ok(0)
        }
        Some(cmd) => cli(cmd, &args[1..]),
    }
}

fn serve() -> Result<i32> {
    let ops = AdminOps::new(config::load().unwrap_or_else(|_| config::load().expect("config")))?;
    mcp::serve(ops)?;
    Ok(0)
}

fn usage() {
    println!(
        "bigcommerce-admin-ui-mcp {}\n\n\
         With no arguments: MCP server on stdio.\n\n\
         CLI:\n  \
         config [--store URL]      show or set the store this server drives\n  \
         status                    where am I, bridge health, session\n  \
         open [--path P]           open or reuse the store's Agent tab\n  \
         goto <path>               navigate to a control panel path\n  \
         page [--mode full|elements|text] [--max N]\n  \
         read [--limit N]          page text\n  \
         click [ref] [--selector S] [--text T]\n  \
         type <value> [--ref N] [--selector S] [--submit]\n  \
         select <value> [--ref N] [--selector S]\n  \
         key <combo>               Enter, Escape, Tab, Meta+a\n  \
         scroll [up|down|top|bottom] [--amount N]\n  \
         query <selector> [--limit N]\n  \
         find <text>\n  \
         shot [label]              screenshot into the session\n  \
         session [status|start|stop|log|list]\n  \
         nav [query]               control panel map\n  \
         access [role]             role access matrix\n  \
         crawl                     rebuild knowledge/navmap.json from the side navigation\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn cli(cmd: &str, rest: &[String]) -> Result<i32> {
    let (flags, positional) = parse_args(rest);
    if cmd == "config" {
        if let Some(store) = flags.get("store") {
            config::save_store(store)?;
        }
        let cfg = config::load()?;
        print(&cfg.to_json());
        return Ok(0);
    }
    let ops = AdminOps::new(config::load()?)?;
    let flag = |k: &str| flags.get(k).map(String::as_str);
    let num = |k: &str| flags.get(k).and_then(|v| v.parse::<u64>().ok());
    let value = match cmd {
        "status" => ops.status()?,
        "open" => ops.open(flag("path"))?,
        "goto" => ops.goto(positional.first().map(String::as_str).or(flag("path")).unwrap_or("/manage/dashboard"))?,
        "page" => {
            let mode = flag("mode").unwrap_or("full");
            let page = ops.page(mode, num("max").unwrap_or(200) as u32, num("limit").unwrap_or(5000) as u32)?;
            print(&json!(ops::format_page(&page, mode)));
            return Ok(0);
        }
        "read" => {
            let r = ops.read(num("limit").unwrap_or(10000) as u32)?;
            print(&json!(r.get("text")));
            return Ok(0);
        }
        "click" => {
            let ref_v = flag("ref").map(|r| json!(r.parse::<u64>().unwrap_or(0)));
            let text = flag("text").or_else(|| positional.first().map(String::as_str));
            ops.click(ref_v.as_ref(), flag("selector"), text)?
        }
        "type" => ops.type_into(
            flag("ref").map(|r| json!(r.parse::<u64>().unwrap_or(0))).as_ref(),
            flag("selector"),
            flag("text"),
            positional.first().map(String::as_str).or(flag("value")).unwrap_or(""),
            flags.contains_key("submit"),
        )?,
        "select" => ops.select(
            flag("ref").map(|r| json!(r.parse::<u64>().unwrap_or(0))).as_ref(),
            flag("selector"),
            positional.first().map(String::as_str).unwrap_or(""),
        )?,
        "key" => ops.key(positional.first().map(String::as_str).unwrap_or("Enter"))?,
        "scroll" => ops.scroll(
            positional.first().map(String::as_str).unwrap_or("down"),
            num("amount").map(|n| n as i64),
        )?,
        "query" => ops.query(
            positional.first().map(String::as_str).or(flag("selector")).unwrap_or("body"),
            num("limit").unwrap_or(50) as u32,
        )?,
        "find" => ops.find(&positional.join(" "))?,
        "shot" => ops.screenshot(positional.first().map(String::as_str).unwrap_or("shot"))?,
        "session" => ops.control(positional.first().map(String::as_str).unwrap_or("status"), None)?,
        "nav" => ops.nav(flag("query").or_else(|| positional.first().map(String::as_str)))?,
        "access" => ops.access(positional.first().map(String::as_str)),
        "crawl" => crawl(&ops, positional.first().map(String::as_str))?,
        other => return Err(error::AppError::new("unknown_command", format!("unknown command {other}. Try --help."))),
    };
    print(&value);
    Ok(0)
}

fn print(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string()));
}

/// Expand every side navigation menu and record the links, so `bc_nav` can
/// answer "where does this live" without the agent walking menus. Only the
/// shell frame is read: the content frame's own links are pages, not routes.
fn crawl(ops: &AdminOps, out: Option<&str>) -> Result<Value> {
    ops.goto("/manage/dashboard")?;
    let first = ops_snapshot(ops)?;
    let labels: Vec<String> = first
        .iter()
        .filter(|e| e.get("f").and_then(Value::as_u64) == Some(0))
        .filter(|e| e.get("role").and_then(Value::as_str) == Some("menuitem"))
        .filter_map(|e| e.get("name").and_then(Value::as_str))
        .map(|n| n.split("  ").next().unwrap_or(n).trim().to_string())
        .filter(|n| !n.is_empty() && n != "Home")
        // "Analytics NEW" is the badge, not the name.
        .map(|n| n.trim_end_matches(" NEW").trim().to_string())
        .collect();
    let mut sections: Vec<Value> = Vec::new();
    for label in labels {
        // The nav is an accordion with several panels that can be open at once,
        // so close what is open before opening this one or the previous
        // section's links get recorded against this name.
        close_open_sections(ops)?;
        let opener = expand_button_for(ops, &label)?;
        let mut pages: Vec<Value> = Vec::new();
        if opener.is_none() {
            // A leaf: B2B, Financing and Settings are plain links.
            if let Some(page) = leaf_page(ops, &label)? {
                pages.push(page);
            }
        } else if let Some((f, path)) = opener {
            // locate scrolls the button into view first: the nav runs past the
            // fold once a section is open, and a click off-screen goes nowhere.
            if let Ok(hit) = ops.chrome_ref().op("locate", json!({ "f": f, "p": path })) {
                let x = hit.get("x").and_then(Value::as_i64).unwrap_or(-1);
                let y = hit.get("y").and_then(Value::as_i64).unwrap_or(-1);
                ops_click_point(ops, x, y, None)?;
                chrome::sleep(400);
            }
            let scan = ops_snapshot(ops)?;
            for e in &scan {
                if e.get("f").and_then(Value::as_u64) != Some(0) {
                    continue;
                }
                if e.get("role").and_then(Value::as_str) != Some("link") {
                    continue;
                }
                let Some(href) = e.get("href").and_then(Value::as_str) else { continue };
                let name = e.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
                if let Some(page) = page_from(&name, href)
                    && !pages.iter().any(|p| p.get("path") == page.get("path")) {
                        pages.push(page);
                    }
            }
        }
        if !pages.is_empty() {
            sections.push(json!({ "name": label, "pages": pages }));
        }
    }
    // Leaf sections (Settings, B2B) hold their real pages inside the section
    // page itself, not in the side menu. Read one level down for those.
    deepen_leaf_sections(ops, &mut sections)?;

    let map = json!({
        "generatedAt": session::iso_now(),
        "store": ops.store(),
        "sections": sections,
    });
    let target = out.unwrap_or("knowledge/navmap.json");
    std::fs::write(target, serde_json::to_string_pretty(&map).unwrap_or_default() + "\n")?;
    let links: usize = sections
        .iter()
        .map(|s| s.get("pages").and_then(Value::as_array).map(Vec::len).unwrap_or(0))
        .sum();
    Ok(json!({
        "wrote": target,
        "sections": sections.len(),
        "links": links,
        "note": "rebuild the binary to embed the new map",
    }))
}

/// The Expand button that belongs to one top-level menu item, by position in
/// the shell frame's DOM order.
fn expand_button_for(ops: &AdminOps, label: &str) -> Result<Option<(u64, Value)>> {
    let scan = ops_snapshot(ops)?;
    let nav: Vec<&Value> = scan
        .iter()
        .filter(|e| e.get("f").and_then(Value::as_u64) == Some(0))
        .collect();
    let mut seen_label = false;
    for e in nav {
        let role = e.get("role").and_then(Value::as_str).unwrap_or("");
        let name = e.get("name").and_then(Value::as_str).unwrap_or("");
        if role == "menuitem" {
            seen_label = name.starts_with(label);
            continue;
        }
        if seen_label && role == "button" && (name == "Expand" || name == "Collapse") {
            let f = e.get("f").and_then(Value::as_u64).unwrap_or(0);
            let path = e.get("p").cloned().unwrap_or(Value::Null);
            return Ok(Some((f, path)));
        }
    }
    Ok(None)
}

fn close_open_sections(ops: &AdminOps) -> Result<()> {
    for _ in 0..12 {
        let scan = ops_snapshot(ops)?;
        let open = scan.iter().find(|e| {
            e.get("f").and_then(Value::as_u64) == Some(0)
                && e.get("role").and_then(Value::as_str) == Some("button")
                && e.get("name").and_then(Value::as_str) == Some("Collapse")
        });
        let Some(btn) = open else { return Ok(()) };
        let f = btn.get("f").and_then(Value::as_u64).unwrap_or(0);
        let path = btn.get("p").cloned().unwrap_or(Value::Null);
        if let Ok(hit) = ops.chrome_ref().op("locate", json!({ "f": f, "p": path })) {
            let x = hit.get("x").and_then(Value::as_i64).unwrap_or(-1);
            let y = hit.get("y").and_then(Value::as_i64).unwrap_or(-1);
            ops_click_point(ops, x, y, None)?;
            chrome::sleep(250);
        }
    }
    Ok(())
}

/// The link a leaf menu item points at (B2B, Financing, Settings).
fn leaf_page(ops: &AdminOps, label: &str) -> Result<Option<Value>> {
    let scan = ops_snapshot(ops)?;
    for e in &scan {
        if e.get("f").and_then(Value::as_u64) != Some(0) {
            continue;
        }
        if e.get("role").and_then(Value::as_str) != Some("link") {
            continue;
        }
        let name = e.get("name").and_then(Value::as_str).unwrap_or("").trim();
        if name != label {
            continue;
        }
        if let Some(href) = e.get("href").and_then(Value::as_str)
            && let Some(page) = page_from(name, href) {
                return Ok(Some(page));
            }
    }
    Ok(None)
}

/// Top-level entries, which show up inside every expanded panel and belong to
/// the menu itself rather than to the section being read.
const TOP_LEVEL: [&str; 8] = [
    "Home", "Orders", "Products", "Customers", "Storefront", "Marketing", "Analytics", "Apps",
];

fn page_from(name: &str, href: &str) -> Option<Value> {
    if !href.contains("/manage") || name.is_empty() || TOP_LEVEL.contains(&name) {
        return None;
    }
    let path = href
        .split("://")
        .nth(1)
        .and_then(|r| r.find('/').map(|i| &r[i..]))
        .unwrap_or(href)
        .to_string();
    if path.contains('#') || path.contains("legacy") || path == "/manage/dashboard" {
        return None;
    }
    // Card links read "Store profile Basic information about your store"; keep
    // enough of it to recognise, not the whole paragraph.
    let label: String = name.chars().take(60).collect();
    Some(json!({ "name": label.trim_end(), "path": path }))
}

/// For a section the side navigation only links to (Settings), read the page it
/// lands on and record what it links to. One level, capped, no recursion.
fn deepen_leaf_sections(ops: &AdminOps, sections: &mut [Value]) -> Result<()> {
    for section in sections.iter_mut() {
        let pages = section.get("pages").and_then(Value::as_array).cloned().unwrap_or_default();
        if pages.len() > 1 {
            continue;
        }
        let Some(path) = pages.first().and_then(|p| p.get("path")).and_then(Value::as_str) else { continue };
        let path = path.to_string();
        if ops.goto(&path).is_err() {
            continue;
        }
        let scan = ops_snapshot(ops)?;
        let mut found: Vec<Value> = pages.clone();
        for e in &scan {
            if e.get("f").and_then(Value::as_u64) == Some(0) {
                continue;
            }
            if e.get("role").and_then(Value::as_str) != Some("link") {
                continue;
            }
            let Some(href) = e.get("href").and_then(Value::as_str) else { continue };
            let Some(page) = page_from(e.get("name").and_then(Value::as_str).unwrap_or(""), href) else { continue };
            // Settings pages live under /manage/microapps/, not under the
            // section path the menu links to.
            let found_path = page.get("path").and_then(Value::as_str).unwrap_or("");
            if !found_path.starts_with(path.as_str()) && !found_path.starts_with("/manage/microapps/") {
                continue;
            }
            if found.iter().any(|p| p.get("path") == page.get("path")) {
                continue;
            }
            found.push(page);
            if found.len() >= 40 {
                break;
            }
        }
        if let Some(obj) = section.as_object_mut() {
            obj.insert("pages".into(), Value::Array(found));
        }
    }
    let _ = ops.goto("/manage/dashboard");
    Ok(())
}

fn ops_snapshot(ops: &AdminOps) -> Result<Vec<Value>> {
    let page = ops.page("elements", 600, 0)?;
    Ok(page.get("elements").and_then(Value::as_array).cloned().unwrap_or_default())
}

fn ops_click_point(ops: &AdminOps, x: i64, y: i64, bounds: Option<[i64; 4]>) -> Result<()> {
    // The crawl is a dev path: press the point directly rather than going
    // through the audited click, which would log 24 expand clicks as work.
    ops.chrome_ref().click_point(x, y, bounds)?;
    ops.chrome_ref().settle(3000);
    Ok(())
}

fn parse_args(rest: &[String]) -> (BTreeMap<String, String>, Vec<String>) {
    let mut flags = BTreeMap::new();
    let mut positional = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        let a = &rest[i];
        if let Some(key) = a.strip_prefix("--") {
            let next = rest.get(i + 1);
            match next {
                Some(v) if !v.starts_with("--") => {
                    flags.insert(key.to_string(), v.clone());
                    i += 2;
                }
                _ => {
                    flags.insert(key.to_string(), "1".to_string());
                    i += 1;
                }
            }
        } else {
            positional.push(a.clone());
            i += 1;
        }
    }
    (flags, positional)
}
