# Working in this repository

A Rust MCP server (`bigcommerce-manager`) that drives the BigCommerce control
panel in a headless Chrome over CDP, and a Tauri desktop app in `app/` that runs
the server plus a local chat agent.

## Layout

| Path | What it is |
| --- | --- |
| `src/browser.rs` | Chrome lifecycle, CDP over one websocket, screencast, settle |
| `src/probe.js` | the in-page half: frame walk, refs, element descriptions |
| `src/ops.rs` | the operations (goto, page, click, type, upload, query...) with audit |
| `src/mcp.rs` | the 24 tools and two resources |
| `src/session.rs` | audit.jsonl, screenshots, frames, report.html/md, video.mp4 |
| `src/inventory.rs`, `src/changelog.rs` | the page crawler and the docs changelog watcher |
| `app/` | the Tauri app; `app/src-tauri/src/agent.rs` is the chat loop |
| `docs/` | everything a person reads; `docs/agents/skills/` is for agents |
| `docs/decisions/` | why a choice was made, one record each |
| `scripts/sync-agents.sh` | generates every client's instructions and skill copies |
| `knowledge/` | navmap and access-control, embedded with `include_str!` |

## Build and test

```bash
cargo build --release            # manager; re-run after editing knowledge/
cargo test                       # unit tests, no browser
node --test tests/probe.test.mjs # in-page classifiers, no browser
cd app && npm install && npm run tauri build
```

Live suites drive a real signed-in store. They need `BC_E2E=1`, `llama-server`
on 8081 with the model, and the Chrome profile signed in. Run them one at a
time: every test drives the same Chrome.

```bash
cd app/src-tauri
BC_E2E=1 cargo test --release --test features   -- --test-threads=1  # every tool
BC_E2E=1 cargo test --release --test agent_loop -- --test-threads=1  # model turns
```

## Invariants worth not relearning

- Every control panel section renders in a same-origin `#content-iframe`.
  No selector reaches it from the top document; the probe walks the frame tree.
- **A ref is a position, not an identity.** `bc_page` pins refs to the page by
  its frame URLs plus element count and text length. Any navigation or in-place
  re-render makes them fail with `stale_ref`, and refs saved by a previous run
  are refused. Always `bc_page` again after something changes.
- **Type by label, not by guess.** `bc_type` focuses the element in-page and
  refuses anything `typeable()` rejects (buttons, links, selects, disabled,
  read-only, date pickers). The refusal names the label to use instead.
- `bc_page` prints a `text fields:` line before the element list. That line,
  not prompt wording, is what lets a small model find a filter among 200 links.
- A role name passed as a selector (`"textbox"`) resolves only when exactly one
  element in the whole frame tree has that role; otherwise the error lists the
  candidates by label.
- The chat loop refuses a repeat of a call that just failed, except `bc_page`,
  and forgets the refusal after any success.
- A dialog in a closed shadow root is invisible to the DOM and to refs. Read its
  button position from a screenshot and use `bc_click_at`.
- A blank `#content-iframe` looks ready. `sig()` reports `pending` and `settle()`
  wants three quiet samples; do not shorten that.
- Ack screencast frames by writing to the socket directly. Going through the
  reply read loop swallows the caller's reply and every call times out.
- ffmpeg 9 removed `-vsync`; the video build uses `-fps_mode vfr`.
- Applying permissions signs the test account out. Order: apply, sign in, act.

## The model

Default is Qwen2.5 7B Instruct Q4_K_M in `~/Library/Application Support/
bigcommerce-manager/models/model.gguf`, served by `llama-server` on 8081 with
`--jinja` and a 16k context. The 3B was tried and removed: it repeated failing
calls and narrated work it had not done. The file name is fixed, so the setup row
judges the model by size. Reasoning for the swap, and the prompt rules, are in
`docs/app.md`.

## Releasing

Bumping versions means four files: `Cargo.toml`, `app/src-tauri/Cargo.toml`,
`app/src-tauri/tauri.conf.json`, `app/package.json`. Then tag `v<version>` and
push the tag.

- CI builds Linux (deb, AppImage) and Windows (msi, nsis) and attaches them.
- macOS is built here: `app/scripts/build-macos.sh` produces a universal app,
  which requires both manager slices (`cargo build --release --target
  aarch64-apple-darwin` and `x86_64-apple-darwin`) because the staging script
  lipo-joins them. Upload the zip and dmg to the same release.
- After publishing, `gh workflow run windows-smoke -f tag=v<version>` installs
  the release on a Windows runner and fails if the app exits within 20 seconds.
- Signing is wired but off: Windows CI reads `WINDOWS_CERT_PFX` and
  `WINDOWS_CERT_PASSWORD`; the macOS script signs and notarizes when the
  keychain and `APPLE_ID`/`APPLE_PASSWORD`/`APPLE_TEAM_ID` are present.
  Details in `docs/maintaining.md`.

## Security

- No credentials in the repository, ever. The test store's passwords live only
  in chat or in mode-600 files outside the repo. A password that appears in a
  chat or is echoed into a transcript is exposed: rotate it, do not reuse it.
- The manager never signs in on its own; a human signs in once in the profile
  window it opens. It drives its own Chrome profile, not the user's browser.
- Every call is audited, failures included. Publishing, deleting, charging or
  emailing is confirmed with the user first; the system prompt enforces it.

## Docs are part of the change

A behaviour change is not finished until its docs move with it. The full
checklist is in `docs/agents/skills/keeping-docs-current.md`; the short version:

1. a line under `[Unreleased]` in `CHANGELOG.md` (the pre-commit hook refuses a
   commit that touches `src/` without it);
2. the doc that owns the topic, from the map in that skill;
3. regenerate anything generated (`knowledge/`, `docs/features/`, the matrix),
   never edit it by hand;
4. an ADR in `docs/decisions/` only when you chose between approaches.

Agent instructions have one source: `AGENTS.md` and `docs/agents/skills/*.md`.
`scripts/sync-agents.sh` writes the per-client files and the hook re-runs it, so
the copies cannot drift; edit the source, not a generated file.

## Where knowledge belongs

- A fact about how a page behaves: `docs/architecture.md` or a skill in
  `docs/agents/skills/`.
- A repeatable workflow: a skill, not a paragraph in the README.
- What a page offers or what a permission gates: generated, never typed by hand.
  See `docs/agents/skills/permission-matrix.md`.
