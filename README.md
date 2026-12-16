# bigcommerce-admin-ui-mcp

An MCP server that drives the BigCommerce control panel inside your own Chrome,
through [Tabwing](https://github.com/ghostyshell/tabwing), with a step by step
audit log and a screen recording of every run.

Every action is a real click, a real keystroke and a real page load in a browser
you are already signed in to. Nothing is scraped through an API, no token is
stored, and no password is ever typed by the tool.

## Why it exists

The control panel has hundreds of features, each with its own access rules. An
agent that only knows the public API can do maybe half of what a staff member
does in a day, and it cannot tell you whether the person in front of it is
allowed to do the other half.

This server gives an agent the same surface a human has: read the screen, act on
it, and leave evidence. It works the same way for a store owner, an
administrator, a custom role with two permissions, or a vendor account, because
it drives what that account can actually see.

## Requirements

- Chrome, signed in to the store you want to drive.
- Tabwing installed and connected (`chromectl status` says `extension: connected`).
- A BigCommerce store on `*.mybigcommerce.com`.

No BigCommerce API token, no `.env`, no OAuth app.

## Install

```bash
git clone https://github.com/akshatsinghkaushik/bigcommerce-admin-ui-mcp
cd bigcommerce-admin-ui-mcp
cargo build --release
```

The binary is `target/release/bigcommerce-admin-ui-mcp`. It speaks MCP on stdio,
so every harness wires it the same way.

**Claude Code** (`~/.claude.json` or project `.mcp.json`):

```json
{
  "mcpServers": {
    "bigcommerce-admin": {
      "command": "/Users/you/Code/bigcommerce-admin-ui-mcp/target/release/bigcommerce-admin-ui-mcp"
    }
  }
}
```

**Cursor** (`~/.cursor/mcp.json`) and **OpenCode** (`opencode.json`) take the same
`command` shape:

```json
{ "mcp": { "bigcommerce-admin": { "type": "local", "command": ["/path/to/bigcommerce-admin-ui-mcp"] } } }
```

Then tell it which store to drive. Either on first use:

```
bc_config { "store": "https://store-abc.mybigcommerce.com" }
```

or up front:

```bash
bigcommerce-admin-ui-mcp config --store https://store-abc.mybigcommerce.com
# or: export BC_STORE_URL=https://store-abc.mybigcommerce.com
```

The server opens one Agent tab on the store, in the orange Tabwing group, and
keeps using it.

## What it can do

| Tool | Use |
| --- | --- |
| `bc_status` | where am I, is the bridge up, is a run recording |
| `bc_open` / `bc_goto` | get to a control panel path |
| `bc_page` | read the screen as numbered elements plus text |
| `bc_click` | click by ref, CSS selector or visible label |
| `bc_type` | fill a field, replace its contents, optionally submit |
| `bc_select` | choose a select option |
| `bc_key` | Enter, Escape, Tab, Meta+a |
| `bc_scroll` | move down a long form |
| `bc_wait` | wait for a selector, text or URL instead of sleeping |
| `bc_query` | read a table or list as structured rows |
| `bc_find` / `bc_read` | locate text, read the page |
| `bc_screenshot` | capture the current page into the run folder |
| `bc_session` | status, log, stop (builds the video and the report) |
| `bc_nav` | the control panel map: sections, routes, what is on each page |
| `bc_access` | what a role can reach and change, and how it is enforced |
| `bc_config` | set the store |

The control panel renders every section inside a same-origin iframe, which
Tabwing's own snapshot does not walk. This server resolves elements across the
whole frame tree, then presses them at their on-screen position through the
debugger, so the click is real input and the Tabwing overlay shows the cursor
and the frame glow while it happens.

## Audit log and video

A run starts on the first tool call. Each call appends a line to `audit.jsonl`
(what was asked, against which section and URL, what came back, how long it
took), and every call that could have changed something also stores a
screenshot. A background recorder grabs a frame about once a second.

```
~/.local/share/bigcommerce-admin-ui-mcp/sessions/2026-12-16-101500-run/
  audit.jsonl        one line per tool call
  steps/             screenshot of each action that changed the page
  frames/            recorder frames (deleted after the video is built)
  video.mp4          the run, with each frame held for its real duration
  report.html        the timeline, readable without the video
  refs.json          the last page scan, so a restarted agent keeps its refs
```

`bc_session stop` builds `video.mp4` and `report.html` and returns their paths.
Runs last up to six hours of idle time; a second process joins the current run
instead of starting a new one, so a CLI call and an MCP session share one trail.

Recording is on by default. `BC_RECORD=0` turns it off, `BC_RECORD_INTERVAL_MS`
changes the frame interval, `BC_KEEP_FRAMES=1` keeps the frames.

## Knowledge

- `knowledge/navmap.json` is the control panel map `bc_nav` serves. It is
  generated from the real side navigation:

  ```bash
  bigcommerce-admin-ui-mcp crawl   # signed in; expands each menu, writes the map
  cargo build                      # the map is embedded in the binary
  ```

- `knowledge/access-control.md` is the role and permission reference `bc_access`
  serves. It is written from public documentation and from what the UI shows for
  a given account, not from internal source.

## Safety

- The tool cannot sign in, and never reads or types credentials.
- Reads and navigations are free. Anything that publishes, deletes, charges or
  emails is the caller's decision; the server's instructions tell the agent to
  confirm with the human first.
- Every call is audited, including the ones that failed.
- It drives one tab it opened itself, inside the Agent group, and closes nothing.

## Limits

- Phase 1 is an admin level user on the control panel. Vendor and customer
  surfaces are out of scope for now.
- Cross-origin iframes are not reached. Storefront preview and embedded app
  frames live on other origins.
- The map covers the side navigation. Pages reachable only from inside another
  page are not in it.
- Screenshots and frames come from the tab, so a tab that is closed mid run ends
  the recording.

## Development

```bash
cargo test                                  # unit tests
BC_E2E=1 cargo test --test live             # drives the real store, read-only
cargo clippy --all-targets
```

The live test needs the same signed-in Chrome the server uses. It navigates and
reads; it never saves.

## Disclaimer

This tool was developed by AI, with strictly no access to any BigCommerce or
Commerce codebase.

The author is an employee of BigCommerce Platform and the Commerce company, and
does have access to internal codebases, but none of that knowledge is applied
directly in building this tool. Everything here is based on public API
documentation and support articles for the APIs and features used, and on direct
experimentation: calling the platform, observing how it behaves, and having AI
agents build on those observations rather than on internal references.

It is developed by that employee in a personal capacity, with the insight into
how these tools and systems are meant to work. It is not an official
BigCommerce product, is not endorsed by BigCommerce, and is not supported by
BigCommerce support.

Use it on stores you are authorised to operate. The audit log exists so that
every change an agent makes can be reviewed afterwards.

## License

MIT.
