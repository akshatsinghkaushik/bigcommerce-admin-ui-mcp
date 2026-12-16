# bigcommerce-admin-ui-mcp

An MCP server that drives the BigCommerce control panel in a headless Chrome it
owns, with a step by step audit log and a screen recording of every run.

Every action is a real click, a real keystroke and a real page load, in a
browser signed in to your store. The tool never holds a password, a token or an
API key: it drives the admin UI the way a staff member does, so it can only do
what that account is allowed to do.

## Why it exists

The control panel has hundreds of features, each with its own access rules. An
agent that only knows the public API can do maybe half of what a staff member
does in a day, and it cannot tell you whether the person in front of it is
allowed to do the other half.

This server gives an agent the same surface a human has: read the screen, act on
it, and leave evidence. It works the same way for a store owner, an
administrator or a custom role with two permissions, because it drives what that
account can actually see.

## Requirements

- Google Chrome (or Chromium) installed. macOS and Linux are both handled;
  `BC_CHROME` overrides the executable path.
- A BigCommerce store on `*.mybigcommerce.com`.
- ffmpeg, for the run video.

No BigCommerce API token, no `.env`, no OAuth app.

## Install

```bash
git clone https://github.com/akshatsinghkaushik/bigcommerce-admin-ui-mcp
cd bigcommerce-admin-ui-mcp
cargo build --release
```

The binary is `target/release/bigcommerce-admin-ui-mcp`. It speaks MCP on stdio,
so every harness wires it the same way.

**Claude Code** (`~/.claude.json` or a project `.mcp.json`):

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
command shape:

```json
{ "mcp": { "bigcommerce-admin": { "type": "local", "command": ["/path/to/bigcommerce-admin-ui-mcp"] } } }
```

## Set it up once

Point it at the store:

```bash
bigcommerce-admin-ui-mcp config --store https://store-abc.mybigcommerce.com
```

Then sign in. The server uses a persistent Chrome profile at
`~/.local/share/bigcommerce-admin-ui-mcp/profile`, which has no session the
first time. Ask the agent to run `bc_login` with `action: "open"`, or:

```bash
bigcommerce-admin-ui-mcp login open
```

A visible Chrome window opens at the store. Sign in by hand. Then:

```bash
bigcommerce-admin-ui-mcp login done    # or bc_login { "action": "done" }
```

It confirms the session and returns to headless. Every later run reuses the
profile, so this happens once. `login status` reports whether the profile is
signed in, and a store that signs itself out shows the login page instead of the
control panel.

Configuration lives in `~/.config/bigcommerce-admin-ui-mcp/config.json`:
`storeUrl`, `profile`, `headless`, `keepFrames`. `BC_STORE_URL`, `BC_PROFILE`,
`BC_HEADLESS=0`, `BC_CHROME` and `BC_RECORD=0` override it.

## What it can do

| Tool | Use |
| --- | --- |
| `bc_status` | where am I, browser, run |
| `bc_login` | sign the profile in once, or check it |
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

The control panel renders every section inside a same-origin iframe, which no
selector engine reaches from the top document. This server walks the whole frame
tree, resolves a target by its child-index path, then dispatches real input at
the element's on-screen position through the DevTools protocol. That is the same
protocol Playwright uses underneath, without the extra runtime.

## Audit log and video

A run starts on the first tool call. Each call appends a line to `audit.jsonl`
(what was asked, against which section and URL, what came back, how long it
took), and every call that could have changed something also stores a
screenshot. Chrome streams screencast frames while the run is live.

```
~/.local/share/bigcommerce-admin-ui-mcp/sessions/2026-12-16-101500-run/
  audit.jsonl        one line per tool call
  steps/             screenshot of each action that changed the page
  frames/            screencast frames (deleted after the video is built)
  video.mp4          the run, each frame held for its real duration
  report.html        the timeline, readable without the video
  refs.json          the last page scan, so a restarted agent keeps its refs
```

`bc_session stop` builds `video.mp4` and `report.html` and returns their paths.
Runs last up to six hours of idle time; a second process joins the current run
instead of starting a new one, so a CLI call and an MCP session share one trail.

`BC_RECORD=0` turns recording off, `BC_KEEP_FRAMES=1` keeps the frames.

## Knowledge

- `knowledge/navmap.json` is the control panel map `bc_nav` serves, generated
  from the real side navigation:

  ```bash
  bigcommerce-admin-ui-mcp crawl   # signed in; expands each menu, writes the map
  cargo build                      # the map is embedded in the binary
  ```

- `knowledge/access-control.md` is the role and permission reference `bc_access`
  serves. It is written from public documentation and from what the UI shows for
  a given account.

## Safety

- The tool cannot sign in. The human signs in once, in a window it opens.
- Reads and navigations are free. Anything that publishes, deletes, charges or
  emails is the caller's decision; the server's instructions tell the agent to
  confirm with the human first.
- Every call is audited, including the ones that failed.
- The browser runs on its own profile with its own window, and closes when the
  server exits.

## Limits

- Phase 1 is an admin level user on the control panel. Vendor and customer
  surfaces are out of scope for now.
- Cross-origin iframes are not reached. Storefront preview and embedded app
  frames live on other origins.
- The map covers the side navigation, plus one level down for sections that hide
  their pages behind a single landing page.
- A run video is the tab's screencast, so a run with no page activity has a
  near empty video.

## Development

```bash
cargo test                       # unit tests
BC_E2E=1 cargo test --test live  # drives the real store through the CLI, read-only
cargo clippy --all-targets
```

The live test needs a signed-in profile. It navigates and reads; it never saves.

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

GNU General Public License v3.0 or later. See `LICENSE`.
