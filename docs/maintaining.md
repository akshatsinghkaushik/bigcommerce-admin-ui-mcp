# Maintaining the docs

Three things go stale: the route map, the feature inventory, and the changelog
snapshot. Each has a command, and each is safe to re-run.

## Route map (`knowledge/navmap.json`)

The side navigation, crawled. Re-run when sections or sub-pages change:

```bash
bigcommerce-admin-ui-mcp crawl
cargo build --release        # the map is embedded in the binary
```

## Feature inventory (`docs/features/`)

Walks every route in the map and records what each page offers, with a status
tag. This is the slow one: about one page every six seconds.

```bash
bigcommerce-admin-ui-mcp inventory              # every route, about 12 minutes
bigcommerce-admin-ui-mcp inventory --retry      # only the pages not yet supported
bigcommerce-admin-ui-mcp inventory --only add   # one matching route, for a fix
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
bigcommerce-admin-ui-mcp changelog            # what is new since the snapshot
bigcommerce-admin-ui-mcp changelog --update   # accept the current list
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
