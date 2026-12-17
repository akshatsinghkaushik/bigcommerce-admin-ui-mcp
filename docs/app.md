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
| "Go to products, filter to sample, how many rows" | `bc_status`, `bc_open`, `bc_page`, `bc_find`, `bc_select`, `bc_next_page`, `bc_query`, `bc_read`, `bc_wait` → answered with the count |

A 3B model completes these, and takes detours while doing it. That is why the app
shows every step instead of only the answer.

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

Default model: Qwen2.5 3B Instruct, Q4_K_M. It is the smallest size that reliably
emits the tool calls llama-server expects, and it fits on a laptop. A larger model
is a drop-in replacement: point the panel at another GGUF URL and restart.

## The GIFs

`docs/media/app/app-tour.gif` is recorded from the built app in `?mock=1` mode by
`app/scripts/record-gifs.mjs`: Playwright drives the real markup and the real
styles, so what the GIF shows is what ships. Re-record after a UI change:

```bash
cd app
npx vite build && npx vite preview --port 4183 &
node scripts/record-gifs.mjs
```

## Tests

```bash
cd app/src-tauri
BC_E2E=1 cargo test --test handshake    # the manager answers over MCP
BC_E2E=1 cargo test --test agent_loop   # one real turn, and one multi-step action
```

Both need a signed-in store; `agent_loop` also needs llama-server running.
