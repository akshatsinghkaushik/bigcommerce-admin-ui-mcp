# The desktop app

A Tauri window over the same manager binary the CLI and every harness use. It
adds a face, not a second implementation: the manager is started as a sidecar and
spoken to over MCP, so refs, auditing and reports behave exactly as they do from
a terminal.

```
app/
  index.html, src/          the window: chat, live view, timeline
  src-tauri/src/mcp.rs      MCP client for the manager process
  src-tauri/src/live.rs     newest screencast frame and the audit tail
  src-tauri/src/llama.rs    llama.cpp server and GGUF management
  src-tauri/src/agent.rs    the chat loop: model, tools, results, repeat
```

## Running it

```bash
cd app
npm install
npm run tauri dev      # or: npm run tauri build
```

![The app: actions, chat, live browser](../docs/media/app/app-tour.gif)

The window opens on three panes:

| Pane | What it is |
| --- | --- |
| Actions (left) | the manager's audit log for the current run, failures in red |
| Chat (centre) | the home input box; every reply is backed by tool calls shown on the left |
| Live browser (right) | the newest frame of the browser the agent is driving, plus the run's report and video links |

The live pane is a **mirror of the agent's own Chrome**, not a second browser.
One session means the app cannot drift out of sync with what the agent is doing,
and nothing re-authenticates.

## The chat agent

`agent.rs` is deliberately small: it hands the manager's own tool schemas to the
model, runs whatever the model asks for, feeds the results back, and stops when
the model answers or after eight steps. Its prompt carries three rules learned
the hard way:

- **reading is not doing**: a filter or a change needs the acting tool, not just
  a page read;
- **every number in an answer must come from a tool result in that turn**, or the
  model must say it did not query;
- on finishing, state what was done, what the last result showed, and anything
  that failed.

Verified against the local model, both cases:

| Ask | Tool chain the model produced |
| --- | --- |
| "Where am I?" | `bc_status` → answered with the store and section |
| "Go to products, filter to terrarium, which products remain" | `bc_goto`, `bc_type` (label + submit), `bc_query` → answered with the two Orbit Terrarium products |

A 7B model completes these, and still takes the odd detour. That is why the app
shows every step instead of only the answer.

## Dependencies, and installing them

The app checks four things on every start and installs the ones it can:

| Dependency | How the app gets it |
| --- | --- |
| manager binary | ships inside the app bundle, copied to the data directory on first run so an update can replace it |
| Chrome | detected at the usual path per platform, or `BC_CHROME`; **never installed silently**, the app names the command and opens the download page |
| `llama-server` | beside the app, then on `PATH`, else downloaded from the llama.cpp release for this platform (`macos-arm64`, `macos-x64`, `win`, `ubuntu`) and unpacked with the system tool |
| model | always downloaded, about 4.7 GB, replaced from the model panel; an older 2 GB file is reported as out of date |

The **setup** button in the header lists all four with their resolved paths and an
Install button per row. The button turns accent-coloured only when everything is
present, so a machine that is missing Chrome says so before the chat fails.

| Platform | Chrome command the app suggests |
| --- | --- |
| macOS | `brew install --cask google-chrome` |
| Windows | `winget install --id Google.Chrome` |
| Linux | `sudo apt install google-chrome-stable` |

Everything else is self-contained: the manager is a static Rust binary, the model
and the llama.cpp server are downloaded into the app's data directory, and
`unzip` (or PowerShell `Expand-Archive` on Windows) is the only external tool,
present on every supported system by default.

## The model

The app owns a llama.cpp server and the GGUF it serves, and offers to replace
either from the Model panel:

- it looks for `llama-server` beside the app, then on `PATH` (Homebrew installs
  it there), then in its own data directory;
- the model is downloaded to
  `~/Library/Application Support/bigcommerce-manager/models/model.gguf`;
- **Check for updates** compares the app against the repository's latest release
  and reports whether a model is present;
- the server runs with a 16k context, because a page read plus eighteen tool
  schemas does not fit in 8k.

Default model: Qwen2.5 7B Instruct, Q4_K_M (about 4.7 GB). The 3B was tried
first and rejected: when a tool call failed it repeated the same call until the
turn ran out of steps, instead of reading the error and changing the call. The 7B
still fits on a laptop. A larger model is a drop-in replacement: point the panel
at another GGUF URL and restart.

## What was checked, on what

- macOS: the built universal `.app` (x86_64 + arm64, manager included) launches
  and quits from the bundle in `target/universal-apple-darwin/release/bundle`.
- Linux: on clean Ubuntu 22.04 containers, the published 0.1.3 `.deb` installs as
  `big-commerce-manager` and `/usr/bin/bigcommerce-manager-app` runs under Xvfb
  for 20 seconds without an error, and the `.AppImage` does the same for 25
  (2026-12-18).
- Windows: the published 0.1.3 installer installs silently and the app stays
  running for 20 seconds on a clean `windows-latest` runner
  (`.github/workflows/windows-smoke.yml`, run by hand; installs to `C:\bcm` so
  the test does not depend on where NSIS would choose).
- Both suites pass against a signed-in store with the local model: every tool
  answers, and the chat completes the filter turn and a navigation turn.

## The GIFs

`docs/media/app/app-tour.gif` is recorded from the built app in `?mock=1` mode by
`app/scripts/record-gifs.mjs`: Playwright drives the real markup and the real
styles, so what the GIF shows is what ships. Re-record after a UI change:

```bash
cd app
npx vite build && npx vite preview --port 4183 &
node scripts/record-gifs.mjs
```

## The icon

The app icon is the BigCommerce mark, rendered from the official SVG at 1024. The
project is not affiliated with or endorsed by BigCommerce; the mark is used here
because the app drives their product, and it is the only branded asset in the
repository.

## Releases and updates

Pushing a `v*` tag runs `.github/workflows/release.yml`, which builds the app on
macOS arm64, Linux x64 and Windows x64 and attaches the bundles to the release.
Each job builds the manager first, because it ships inside the app.

```bash
git tag -a v0.2.0 -m "BigCommerce Manager 0.2.0"
git push origin v0.2.0
```

The app's **Check for updates** compares its own version against the latest
release and links to it. With no release published it says so rather than
pretending there is nothing to do.

Two honest limits: the build is unsigned, so macOS warns on first open and
Windows SmartScreen does the same; and the Linux and Windows bundles are built by
CI but have not been run by hand on those systems yet.

## Tests

```bash
cd app/src-tauri
BC_E2E=1 cargo test --test handshake    # the manager answers over MCP
BC_E2E=1 cargo test --test agent_loop   # one real turn, and one multi-step action
```

Both need a signed-in store; `agent_loop` also needs llama-server running.
