# Maintaining the docs

Three things go stale: the route map, the feature inventory, and the changelog
snapshot. Each has a command, and each is safe to re-run.

## Route map (`knowledge/navmap.json`)

The side navigation, crawled. Re-run when sections or sub-pages change:

```bash
bigcommerce-manager crawl
cargo build --release        # the map is embedded in the binary
```

## Feature inventory (`docs/features/`)

Walks every route in the map and records what each page offers, with a status
tag. This is the slow one: about one page every six seconds.

```bash
bigcommerce-manager inventory              # every route, about 12 minutes
bigcommerce-manager inventory --retry      # only the pages not yet supported
bigcommerce-manager inventory --only add   # one matching route, for a fix
```

`--retry` is the one to use while working through the tail: it keeps every page
that already came out `[Supported]` and re-inspects the rest.

It produces one markdown file per section, an index, and `_inventory.json` for
anything that wants to diff two runs.

## Changelog (`docs/features/_changelog.json`)

`docs.bigcommerce.com/changelog.md` is published as markdown, so the parser is a
date line followed by a title. The first run writes the snapshot; later runs
report only entries that are not in it.

```bash
bigcommerce-manager changelog            # what is new since the snapshot
bigcommerce-manager changelog --update   # accept the current list
```

A weekly job runs the first form and appends the result to
`~/Library/Logs/bigcommerce-changelog.log`, so a platform change shows up
without anyone remembering to look.

## The loop that keeps this honest

1. `changelog` shows what the platform changed.
2. `crawl` if the side navigation changed.
3. `inventory` to re-tag the pages.
4. Read the diff: a page that flipped from `[Supported]` to `[WIP]` is a bug in
   the driver or a change worth knowing about.
5. Update `docs/operations/` when a workflow is newly possible, and add a test
   in `tests/live.rs` for the ones worth guarding.

## Releasing and signing

Tag `v<version>` after bumping the four manifests (`Cargo.toml`,
`app/src-tauri/Cargo.toml`, `app/src-tauri/tauri.conf.json`, `app/package.json`).
CI builds Linux and Windows and publishes the bundles; macOS is built here with
`app/scripts/build-macos.sh` (a universal app, so Intel and Apple Silicon share one
download) and uploaded to the same release, because this
account's runners refuse macOS jobs.

The script signs when the keychain holds a `Developer ID Application` identity,
and notarizes when `APPLE_ID`, `APPLE_PASSWORD` (an app-specific password) and
`APPLE_TEAM_ID` are set. Without them the build is unsigned, and it prints that.

Windows CI signs when the repository has `WINDOWS_CERT_PFX` (the base64 of a
.pfx) and `WINDOWS_CERT_PASSWORD` secrets; without them the step is skipped.

After publishing, `gh workflow run windows-smoke -f tag=v<version>` installs the
release on a `windows-latest` runner, starts it, and fails if the app exits
within twenty seconds. It tests the published installer, not the tree.

The in-page helpers that classify controls (`typeable`, `roleOf`) run without a
page and have tests: `node --test tests/probe.test.mjs`. The rest of `probe.js`
needs a real page and is covered by the live suites.
