# Operations

Task-level recipes: what to ask an agent, and the sequence it should take. Each
one is written against the tool names in this server, so it can be pasted into a
prompt.

The pattern is always the same: read, act by reference, read again. Refs expire
when the page changes, which is why every recipe between two actions has a
`bc_page` in it.

Four of these have a recorded sample in [../media/](../media/README.md), cut from
the video a run produces.

## Read a list, and the calls behind it

> "Show me the first 20 products and tell me the shape of the table."

```text
bc_goto   { "path": "/manage/products" }
bc_page   { "mode": "elements", "max": 80 }
bc_query  { "selector": "table tbody tr", "limit": 20 }
```

The `bc_query` rows carry the text, the href and any checkbox state, which is
usually enough without reading the page as prose.

![browse products](../media/browse-products.gif)

## Filter a list

> "Filter products to the ones with 'sample' in the name."

```text
bc_goto   { "path": "/manage/products" }
bc_page   { "mode": "elements" }
bc_type   { "text": "Filter by Keyword", "value": "sample" }
bc_click  { "text": "Filter" }
bc_query  { "selector": "table tbody tr" }
```

The click returns the network calls it made, so the run records the request that
did the work.

![filter products](../media/filter-products.gif)

## Open a create form without saving

> "Open the add product form and tell me every field it wants."

```text
bc_goto   { "path": "/manage/products/add" }
bc_page   { "mode": "elements", "max": 200 }
```

The form is a React screen inside the content frame. Its fields come back with
their required state and, for selects, their options.

![open the add product form](../media/open-add-product.gif)

## Fill a text field, verify it stuck

> "Put a name in the product name field."

```text
bc_page   { "mode": "elements" }
bc_type   { "text": "Product Name *", "value": "Canvas Tote" }
```

`bc_type` reports the value the page ended up with. A controlled input that
ignored the keystrokes shows an empty `value`, which is the signal to re-read the
page rather than retry blindly.

## Attach a file to an import

> "Attach this CSV to the product import."

```text
bc_goto   { "path": "/manage/products/import?step=1" }
bc_page   { "mode": "elements" }
bc_upload { "selector": "input[type=file]", "path": "/Users/you/exports/products.csv" }
```

Upload is the one action a page cannot do itself, so it goes through the
protocol. The reply reports the field's value, which Chrome sets to
`C:\\fakepath\\<name>`; that is the proof the file attached. Nothing is imported
until the page's own Continue is clicked, which is a separate, confirmable step.

## Change a select

> "Set the product type."

```text
bc_page   { "mode": "elements" }
bc_select { "ref": 2, "value": "Digital" }
```

## Wait for something instead of sleeping

> "Save and wait until the confirmation appears."

```text
bc_click  { "text": "Save" }
bc_wait   { "text": "Success", "timeoutMs": 15000 }
```

## Finish the run

> "Stop recording and give me the report."

```text
bc_session { "action": "stop" }
```

Returns the run folder, `report.html`, `report.md` and `video.mp4`.

## Rules that apply to every recipe

- Confirm with a human before a step that publishes, deletes, charges or emails.
- One action, one read. Do not chain two clicks from one scan.
- If a ref fails as `stale_ref`, read the page again. Do not hunt for the
  element by text as a workaround; the page has changed under you.
- A failed step is in the report either way. Leave it, do not hide it.
