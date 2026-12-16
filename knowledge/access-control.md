# Who can do what in the control panel

This file is the access-control reference the `bc_access` tool serves. It says
what each staff role can reach and change, so an agent can answer "would this
user be allowed to do this" before it drives the UI, and so it can tell a
permission problem apart from a click that missed.

Phase 1 covers the admin-level user. Role detail below is written from public
BigCommerce documentation and from observing what the control panel renders for
a given account; nothing here comes from internal BigCommerce source code.

## How access works

- Every staff account carries one role. The role decides which control panel
  sections load and which actions inside them are allowed.
- Roles are built from permission sets: an account role picks a set of
  permissions (products, orders, customers, storefront, marketing, analytics,
  settings and so on), each with its own level.
- The UI is the first gate. A missing permission usually means the section is not
  in the side navigation at all, or the page loads with its action buttons
  hidden or disabled. A denied action that does appear still fails at the server.
- API tokens and the control panel are separate doors into the same store.
  Holding an API token says nothing about what the person can do in the UI, and
  a UI role says nothing about token scopes. Do not infer one from the other.
- Store owner is not a grantable role: the owner account always has full access
  and cannot be locked out of the control panel by role editing.

## Roles

### Store owner

Full access to every section, including Users, billing, and store status. The
owner account cannot be deleted from the control panel by a non-owner.

### Administrator

Everything an owner has except actions that only the owner can complete
(primarily billing and transferring or closing the store). Can create and edit
staff accounts, roles, API accounts, and store settings.

### Custom roles

Named permission sets an administrator builds under Settings > Staff accounts >
User roles. A custom role with products: modify and orders: view gets a control
panel with exactly those sections and no others. Two custom roles with the same
name are still different roles; match on the role id, not the label.

## Permission sets worth knowing

| Permission | Read | Modify |
| --- | --- | --- |
| Products | product and category lists, exports | create, edit, delete, bulk edit, imports |
| Orders | order list, order detail, shipments | update status, capture payments, refunds, create shipments |
| Customers | customer list and profiles | create, edit, delete, customer groups |
| Storefront | theme files, web pages, redirects | theme edits, publish, script manager |
| Marketing | promotions, coupons, banners | create and edit promotions and coupons |
| Analytics | reports and dashboards | - (read only by nature) |
| Settings | store profile, shipping, tax, payments | change store-wide configuration |
| Users | staff account list | invite, edit roles, deactivate accounts |

## What the agent should do with this

1. Before a write, check whether the signed-in account plausibly holds the
   permission. If the section is not in the navigation, say so instead of
   clicking around.
2. When an action fails, distinguish the two cases: an element that never
   appeared (permission or feature flag) versus an element that appeared and
   rejected the action (validation, server-side rule).
3. Never use this reference to plan around a permission the account does not
   have. Ask the human to act as an account that does.

## Observed: a products-only role

A user with products and storefront content, and nothing else, reached 13 of the
78 routes an administrator reaches: products 6 of 13, content 2 of 3, the B2B,
Financing and Settings landing pages, and one microapp. Everything under orders,
customers, settings, microapps and marketplace was refused.

The full matrix, including every denied route, is
`docs/features/roles/content-editor.md`. It was produced by driving the control
panel as that account, not by reading a permission table.

## Evidence

Everything above is checkable in the UI: Settings > Staff accounts lists staff
and their roles, Settings > Staff accounts > User roles shows the permission
sets a role carries, and the side navigation of any signed-in account shows the
sections that account may load.
