# Changelog

Notable changes, newest first. Format loosely follows
[Keep a Changelog](https://keepachangelog.com/); versions are git tags.

## [Unreleased]

- One source of truth for agent instructions and skills, with generated
  per-client copies and a pre-commit hook that keeps them in sync.
- A changelog and a decision log, so changes and the reasoning behind them are
  recorded as the project moves.

## [0.1.4] - 2026-12-18

- macOS downloads are universal (Intel and Apple Silicon in one app); the
  bundled manager is universal too.
- File inputs and range sliders are no longer described as text boxes, and the
  control classifiers have tests that need no browser.

## [0.1.3] - 2026-12-18

- The chat input has an accessible label instead of relying on its placeholder.
- A manual Windows smoke workflow installs the published release on a runner
  and fails if the app exits within twenty seconds.

## [0.1.2] - 2026-12-17

- Editing a field by reference works: the resolver returns the element's frame
  and path, and typing focuses the element before inserting text.
- Typing into a button, link, select, disabled field or picker is refused with
  the label to use instead.
- Refs are pinned to the page they were scanned from; navigating, re-rendering
  or resuming from another run invalidates them (`stale_ref`).
- The chat agent no longer repeats a call that just failed, and always reads the
  result before answering.
- The default model is Qwen2.5 7B Instruct Q4_K_M; the 3B repeated failing calls
  and narrated work it had not done.

## [0.1.1] - 2026-12-17

- The first release with real bundles on each platform: Linux deb and AppImage,
  Windows msi and installer.

## [0.1.0] - 2026-12-17
