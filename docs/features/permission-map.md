# The permission map

What each permission actually does, measured by driving the control panel as one
staff account with a different permission set each time. Three levels, because
one is not enough:

| Level | Question | Table |
| --- | --- | --- |
| Page | does this permission let the role open the screen? | [roles/matrix/README.md](roles/matrix/README.md) |
| Reverse | what does granting this permission alone open? | [roles/matrix/reverse.md](roles/matrix/reverse.md) |
| Action | what control does the modify half add to a page both roles open? | [roles/matrix/actions.md](roles/matrix/actions.md) |
| Role | what can one real person with a curated set reach? | [roles/content-editor.md](roles/content-editor.md) |
| Write | does the permission actually let the write through, and does delete remove it? | [roles/matrix/writes.md](roles/matrix/writes.md) |

## The rule

**`Manage X` gates the page. `Create` / `Add X` adds the control that starts a
write. `Edit` and `Delete` gate what happens inside a record.**

Measured, not inferred:

- `Manage Products` alone: the list, no `Add` button. Add `Create Products` and the
  button appears. Add nothing else and `/manage/products/add` still refuses by URL
  with only `Manage Products`.
- `Manage Orders`, `Manage Customers`, `Manage Users`, `Manage Brands`,
  `Manage Categories`, `Manage Pages`: same shape, same result.
- A brand created with `Add Brands` was deleted only once `Delete Brands` was
  granted. Create and delete are proven with real writes, not just buttons.

## What the numbers look like

| Measure | Value |
| --- | --- |
| Forward configurations | 39 |
| View/modify action pairs | 9 |
| Permissions granted alone (reverse) | 130 |
| of those, opening at least one page | 45 |
| of those, opening no page (action-level) | 85 |
| Not measurable on this store | 10 |
| Pages in the feature inventory | 102, 100 supported |

## Where the map stops, and why

- **A page that loads proves nothing about actions.** The Settings landing page and
  the app marketplace load with every permission off.
- **A permission can have no visible effect.** `Approve Selected` renders the same
  reviews page as `Manage Reviews`; the server enforces it. Seeing the difference
  needs a record in the right state and an attempt.
- **Some pages are outside the driver.** `Manage DNS Records` lives on the account
  console at `manage.bigcommerce.com`, a different host.
- **Some names have no page on this store**: store logs, webhooks, form fields,
  data warehouses, the XML sitemap, single click apps. Recorded as unmeasurable
  here, not as inert.

## The write probe runs weekly

`scripts/write-probe.py` creates a record with the create permissions, deletes it
with the delete permissions, and removes it again, on its own. A weekly launchd
job (`com.akshat.bigcommerce-write-probe`, Tuesday 07:10) runs it and appends to
`~/Library/Logs/bigcommerce-write-probe.log`, so this level of the map goes stale
loudly instead of quietly.

## Regenerating it

```bash
bigcommerce-admin-ui-mcp crawl                      # the route map
bigcommerce-admin-ui-mcp inventory                  # the feature inventory
python3 scripts/permission-matrix.py                # page level, every configuration
python3 scripts/permission-matrix.py --reverse      # one permission at a time
python3 scripts/action-report.py > docs/features/roles/matrix/actions.md
python3 scripts/matrix-report.py > docs/features/roles/matrix/README.md
python3 scripts/reverse-report.py > docs/features/roles/matrix/reverse.md
```

The repo skill [permission-matrix](../agents/skills/permission-matrix.md) has the
full loop, including how to add a configuration, how to spot a newly shipped
permission, and the rules that keep the numbers honest.
