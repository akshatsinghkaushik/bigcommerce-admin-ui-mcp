# bigcommerce-manager

A local MCP server that drives the BigCommerce control panel in a headless
Chrome it owns, and leaves a step by step record of everything it did.

You point it at your store, sign in once, and any agent that speaks MCP can run
control panel work through it. Every action is audited, screenshotted and
recorded, so a run can be reviewed afterwards instead of taken on trust.

## Quickstart

**macOS or Linux**

```bash
git clone https://github.com/akshatsinghkaushik/bigcommerce-manager
cd bigcommerce-manager
./scripts/install.sh
```

**Windows** (PowerShell)

```powershell
git clone https://github.com/akshatsinghkaushik/bigcommerce-manager
cd bigcommerce-manager
powershell -ExecutionPolicy Bypass -File scripts\install.ps1
```

The installer builds the server, puts the binary on your PATH, checks Chrome and
installs ffmpeg if it is missing. When it finishes you should see:

```
chrome   ok      /Applications/Google Chrome.app/Contents/MacOS/Google Chrome
ffmpeg   ok      /opt/homebrew/bin/ffmpeg
```

Then, two commands:

```bash
bigcommerce-manager config --store https://store-abc.mybigcommerce.com
bigcommerce-manager login open
```

A Chrome window opens at your store. Sign in, then call `bc_login` with
`{"action": "done"}` from your agent, or run:

```bash
bigcommerce-manager login done
```

It should answer `"signedIn": true`. That is the whole setup. The profile keeps
the session, so you never sign in again.

## Connect your agent

Add this to your agent's MCP config, with the path the installer printed:

```json
{
  "mcpServers": {
    "bigcommerce-admin": {
      "command": "/Users/you/.local/bin/bigcommerce-manager"
    }
  }
}
```

That shape works for Claude Code, Cursor and OpenCode. Start a new session and
ask for `bc_status`; it answers with the store, the browser and the current page.

## What a run leaves behind

Each run writes to `~/.local/share/bigcommerce-manager/sessions/<run>/`:

| File | For |
| --- | --- |
| `report.html` | you: a timeline with the steps, the pages and a screenshot per change |
| `report.md` | your agent: the same run as compact markdown plus the full record as JSON |
| `video.mp4` | the run as a screen recording, each frame held for its real duration |
| `audit.jsonl` | the raw record, one line per action |
| `steps/` | the screenshots |

Both reports and the video are built automatically when the run stops. Ask the
agent for `bc_session` with `{"action": "stop"}`, or run
`bigcommerce-manager session stop`. It returns the paths.

## Tools

| Tool | Use |
| --- | --- |
| `bc_status` | where am I, browser, run |
| `bc_login` | sign the profile in once, check it, restart the browser |
| `bc_open`, `bc_goto` | go to a control panel path |
| `bc_page` | read the screen as numbered elements plus text |
| `bc_click`, `bc_type`, `bc_select`, `bc_key`, `bc_scroll` | act on it |
| `bc_upload` | attach a local file to a file input |
| `bc_wait` | wait for a selector, text or URL instead of sleeping |
| `bc_query` | read a table or list as structured rows |
| `bc_find`, `bc_read` | locate text, read the page |
| `bc_screenshot` | save the current page into the run |
| `bc_session` | status, log, stop (builds the reports and the video) |
| `bc_nav` | the control panel map: sections, routes, what is on each page |
| `bc_access` | what a staff role can reach and change |
| `bc_config` | show or set the store |

The control panel renders every section inside a same-origin iframe, which no
selector engine reaches from the top document. This server walks the whole frame
tree, resolves the target, then dispatches real input at its on-screen position
over the DevTools protocol.

## If something goes wrong

| Symptom | Cause | Fix |
| --- | --- | --- |
| `chrome   missing` from `setup` | Chrome or Chromium not installed | install Chrome, or set `BC_CHROME` to the binary |
| `"signedIn": false` after `login done` | the sign-in did not finish, or the store signed out | run `login open` again and finish signing in |
| `browser_launch: Chrome did not open a debugging port` | a previous browser still owns the profile | `bigcommerce-manager login restart` |
| `video.mp4` is missing | ffmpeg not found | run `bigcommerce-manager setup`, or install ffmpeg yourself |
| `stale_ref` from `bc_click` | the page changed since the last read | call `bc_page` again, then act |
| `not_found` for a visible element | the element is inside a cross-origin frame | out of scope; see Limits |

## Configuration

`~/.config/bigcommerce-manager/config.json` holds `storeUrl`, `profile`,
`headless` and `keepFrames`. Environment overrides:

| Variable | Effect |
| --- | --- |
| `BC_STORE_URL` | the store to drive |
| `BC_PROFILE` | a different Chrome profile directory |
| `BC_HEADLESS=0` | run with a visible window |
| `BC_CHROME` | path to Chrome or Chromium |
| `BC_RECORD=0` | no screencast, no video |
| `BC_KEEP_FRAMES=1` | keep the raw frames after the video is built |
| `BC_TRACE=1` | log each DevTools call with its duration to stderr |

## Control panel map

`bc_nav` serves a map of the control panel crawled from the live side
navigation, plus one level down for sections that hide their pages behind a
landing page. To refresh it against your own store:

```bash
bigcommerce-manager crawl   # needs the signed-in profile
cargo build --release            # the map is embedded in the binary
```

`bc_access` serves `knowledge/access-control.md`, the role and permission
reference, written from public documentation and from what the UI shows for an
account.

## Documentation

- [docs/features/](docs/features/README.md): every control panel page, what it
  offers, and whether the driver can act on it today
- [docs/operations/](docs/operations/README.md): task recipes with the exact
  tool calls
- [docs/architecture.md](docs/architecture.md): browser, frames, input, waiting
- [docs/audit-and-reports.md](docs/audit-and-reports.md): the audit line, both
  reports, the network map, the video
- [docs/maintaining.md](docs/maintaining.md): refreshing the map, the inventory
  and the changelog
- [docs/app.md](docs/app.md): the desktop app, its local model, the chat agent,
  and the tour GIF
- [AGENTS.md](AGENTS.md): how to build, test and release here; the invariants
  that are expensive to rediscover
- [docs/agents/skills/](docs/agents/skills/): the permission matrix, driving the
  control panel, debugging a chat turn

## Safety

- The tool cannot sign in. You sign in once, in a window it opens.
- It drives its own Chrome profile, not your everyday browser, and closes the
  browser when the server exits.
- Reads and navigation are free. Publishing, deleting, charging or emailing is
  the caller's decision; the server tells the agent to confirm with you first.
- Every call is audited, including the ones that failed.

## Limits

- Phase 1 is an admin level user on the control panel. Vendor and customer
  surfaces are out of scope for now.
- Cross-origin iframes are not reached, so storefront preview and embedded app
  frames are off limits.
- The map covers the side navigation, not links that only exist inside a page.

## Development

```bash
cargo test                       # unit tests
BC_E2E=1 cargo test --test live  # drives the real store through the CLI, read-only
cargo clippy --all-targets
```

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
