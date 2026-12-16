# Architecture

One Rust binary, one headless Chrome, no intermediate service. The MCP transport
is stdio JSON-RPC, so any harness that speaks MCP can run it.

```mermaid
flowchart LR
    A[Agent or CLI] -->|MCP tools over stdio| S[bigcommerce-admin-ui-mcp]
    S -->|DevTools protocol over ws| C[Headless Chrome]
    C -->|page + same-origin iframe| P[Control panel]
    S -->|audit.jsonl, steps, frames| R[Run folder]
    R -->|ffmpeg| V[video.mp4]
    R --> H[report.html]
    R --> M[report.md]
```

## Why it drives a browser instead of an API

The control panel has features that the public APIs do not expose, and every
feature follows the account's own permissions. Driving the UI means an agent can
do exactly what the signed-in person can do, no more, and the platform enforces
the rest.

## The frames

Every control panel section renders inside a same-origin iframe:

```mermaid
flowchart TB
    T[Top document: the shell] --> N[Side navigation and header]
    T --> I["#content-iframe"]
    I --> L[Legacy screen: /admin/index.php?ToDo=...]
    I --> R[React screen: /manage/microapps/ng-*]
```

A selector run from the top document cannot see inside `#content-iframe`, so the
server injects a probe (`src/probe.js`) with `Runtime.evaluate`, which walks the
whole frame tree, assigns each interactive element a reference, and returns
plain JSON. Refs are a frame index plus a child-index path, so they survive a
re-render that keeps the shape of the tree and fail loudly (`stale_ref`) when the
page has moved on.

## Input

Clicks are not synthetic events. The server asks the probe for the element's
position in top-level viewport pixels, then sends `Input.dispatchMouseEvent` at
that point, so the page sees a real press. Typing focuses the field the same
way, empties it through its native setter (a controlled input needs that before
it will accept a value), then sends `Input.insertText`.

```mermaid
sequenceDiagram
    participant A as Agent
    participant S as Server
    participant C as Chrome
    participant P as Control panel
    A->>S: bc_click ref 12
    S->>C: Runtime.evaluate: locate element
    C-->>S: x, y, name, role
    S->>C: Input.dispatchMouseEvent pressed at x, y
    C->>P: real click
    S->>C: Runtime.evaluate: signature until stable
    C-->>S: settled
    S-->>A: clicked link "Add", plus the calls it made
```

## Waiting

`settle` treats a stable DOM as necessary but not sufficient: the shell mounts
its content frame from script, and React screens hydrate after that, so a
missing or blank `#content-iframe` on a `/manage` page counts as not ready. Three
quiet samples are required before an action is considered finished.

## The browser

`src/browser.rs` starts Chrome with `--headless=new` on the profile in
`~/.local/share/bigcommerce-admin-ui-mcp/profile`, reads `DevToolsActivePort`,
and attaches over a WebSocket. A second process on the same profile joins the
running browser instead of starting another one, which is how the CLI and a live
MCP session share a single window. A browser that accepts the socket and then
stops answering is killed and replaced rather than waited on.

## The run

Every tool call is one audit line, one screenshot when the page could have
changed, and the network calls it caused. Frames from `Page.startScreencast`
accumulate for the video. `session stop` builds `report.html`, `report.md` and
`video.mp4` from the run folder. Details in
[audit-and-reports.md](audit-and-reports.md).

## Source layout

| File | Job |
| --- | --- |
| `src/main.rs` | CLI, the map crawler and the inventory command |
| `src/mcp.rs` | MCP over stdio: tool schemas and dispatch |
| `src/ops.rs` | the operations, each one audited |
| `src/browser.rs` | Chrome lifecycle, DevTools protocol, input, network capture |
| `src/probe.js` | the in-page half: frame walk, refs, element descriptions |
| `src/session.rs` | run folder, audit file, video, both reports |
| `src/inventory.rs` | walks every route and writes `docs/features/` |
| `src/changelog.rs` | watches the public changelog for new entries |
