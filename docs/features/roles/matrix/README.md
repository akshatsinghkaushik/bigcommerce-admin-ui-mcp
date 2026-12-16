# Permission matrix

Which permission unlocks which page. Measured by driving the control panel as
the test account with a known permission set, not by reading a reference table.

## Measured so far

| Configuration | Permissions | Routes reached |
| --- | --- | --- |
| `none` | none | 2 of 16 |
| `products_view` | Manage Products | 3 of 16 |
| curated editor | products + storefront content (15 toggles) | 13 of 78 |

The probe set is 16 representative routes; the curated row used the full route
map, so its denominator is larger.

## What the two rows establish

- **Nothing is free except two pages.** With every permission off, the Settings
  landing page and the app marketplace still load. They offer links only; they
  are navigation, not capability.
- **Manage Products gates the list**, and only the list: with it, `/manage/products`
  loads with its actions (All Products, Featured, Free Shipping, Last Import).
- **Create Products gates the add form.** `/manage/products/add` is refused with
  only Manage Products.
- **Manage Categories gates `/manage/products/categories`**, likewise refused.
- **Orders, customers, settings and users stay refused** for the whole products
  family, which is what makes the read-only and modify rows separable at all.

## Not measured yet

`orders_view`, `orders_modify`, `orders_refund`, `customers_view`,
`customers_modify`, `products_modify`, `content`, `marketing`, `analytics`,
`settings`, `users`, and the three built-in role templates.

The harness (`scripts/permission-matrix.py`) runs them, but a full pass is about
six minutes per configuration and it stalls after the second one. The cause is
the apply step: it sets roughly a hundred checkboxes one round trip at a time,
and the form re-renders under it. The fix is to set the whole permission set in
a single in-page call instead of a hundred, and to stop trusting the form's
read-back: `bc_check` reports a state after clicking whether or not the click
took, so only a probe of the account is evidence.

Until that lands, treat this page as three measured rows and a method, not a
complete matrix.
