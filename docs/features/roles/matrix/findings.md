> **Status, 2026-12-17: re-measured, and the reverse direction is now measured too.**
> The forward table below was regenerated after the collapsed-group fix, and
> `reverse.md` answers the other direction: every permission granted alone, and
> the pages it opens. Two permission families produce a long list of pages; most
> permissions open none and are recorded as action-level.
>
> Older note, kept because it explains the shape of the work:
> **Status, 2026-12-16: being re-measured.** The first forward run applied
> permission sets while the form's groups were collapsed, so the "off" half of
> each set silently failed and consecutive configurations inherited each other's
> permissions. Three unrelated families produced identical reachability, which is
> how it was caught. The apply now expands every group first. Every number below
> predates that fix and is being re-generated; treat this page as the shape of
> the analysis, not as current measurements.

# What the permission numbers mean

Nineteen configurations, the same test account with a different permission set
each time, every route probed as that account. The table is in
[README.md](README.md); this page is the reading of it.

## What a permission gates, measured

| Page | Permission that opens it |
| --- | --- |
| `/manage/orders` | Manage Orders |
| `/manage/orders/add-order` | Add Orders. Manage Orders plus Edit Orders is not enough. |
| `/manage/customers` | Manage Customers |
| `/manage/customers/add` | Add a Customer. Manage Customers alone is not enough. |
| `/manage/products` | Manage Products |
| `/manage/products/add` | Create Products |
| `/manage/products/categories` | Manage Categories, with Manage Products |
| `/manage/settings/users` | Manage Users |
| `/manage/storefront-manager/my-themes` | Design Mode, with Store Design |
| `/manage/analytics/overview` | Analytics Store Overview Report |
| `/manage/marketing/promotion-manager` | Manage Promotions |
| `/manage/marketing/banners` | Manage Banners, on its own |
| `/manage/content/pages`, `/manage/content/image-manager` | the page permissions (Manage Pages, Use Image Manager) |

Two pages need nothing at all: `/manage/settings-list` and
`/manage/marketplace/apps/homepage` load with every permission off. They are
navigation, not capability.

## Where the numbers stop being decisive

- **`/manage/microapps/tax` loads for almost every configuration**, including one
  with only Manage Banners. Four minimal sets reach it. The page is not gated on
  load; whether saving is refused is a different question, and this harness does
  not answer it, because it probes loading, not clicking Save.
- **`/manage/reports/sales-tax` was reached by no configuration.** Either the
  permission that gates it is not one of the 140 labels the form shows, or it
  needs a combination nothing here grants. Open question, not a conclusion.
- **`/manage/content/image-manager` and `/manage/content/pages` are credited to the
  whole content set.** The minimal-set rule is honest here: the config that
  reaches them has five permissions, and no smaller set was measured. A
  `use_image_manager_only` configuration would separate them.
- **A page loading does not mean an action is allowed.** These rows measure
  whether a route renders for a role. The inventory records the actions each
  page offers per role, which is the next signal, but no configuration here
  asserts that a Save was refused.

## What the harness learned about the platform along the way

- The permission form's labels are the authority. An earlier run used labels that
  do not exist (`Report Real Time Report`), and the analytics page silently
  stayed closed. The list is now rebuilt from the form itself, 140 labels.
- `/manage/microapps/tax` and the Settings landing page are readable by roles that
  cannot change anything there, so a page that loads is not evidence of a
  permission.
- A refused route answers `Not Found` on the same URL, which is why every row is
  judged by page content and never by the URL.

## Restoring the account

The grid edits one account, so it must end on the curated set or the account is
left with whatever ran last. `--resume` skips configurations that already have a
result, which means the curated configuration is skipped too. After any partial
run, apply it explicitly and verify by probing:

```bash
python3 scripts/permission-matrix.py --only content_editor
# then, as that profile: products loads, orders and settings/users are refused
```

## The rule the reverse pass found

Manage gates the page; create, add, edit and delete gate actions inside it. That
is why 85 of 130 measured permissions open no page, and why a reachability probe
alone cannot answer what a modify permission does. The next step for those is
the action probe: does the Save button exist, and is it enabled, for a role that
can manage but not edit.

## Adding to this

`scripts/permission-matrix.py --only <config>` measures one configuration;
`--resume` fills in whatever is missing. Add the configuration to `CONFIGS`,
add any route it is meant to discriminate to `ROUTES`, then regenerate this
table with `scripts/matrix-report.py`. The repo skill
[permission-matrix](../../agents/skills/permission-matrix.md) has the full loop.
