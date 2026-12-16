# Content editor

The same control panel, seen by a user with products and storefront content and
nothing else. Taken 2026-12-16 from `docs/features/roles/content-editor/`, which
the inventory wrote while signed in as this account.

## The account

- email `ghostlesssshell+bc-editor@gmail.com`, active, on its own Chrome profile
  (`~/.local/share/bigcommerce-admin-ui-mcp/profile-editor`)
- permissions, and nothing else: products (manage, create, edit, options,
  categories, brands), storefront content (pages, banners, image manager)
- absent by design: orders, customers, reviews, promotions, settings, users,
  design mode, imports, analytics

The control panel labels a customized permission set `sales` in the user list.
The permissions above are what the form held and what the account can do, and
the matrix below is the evidence.

## Reachability

| Area | Routes | Reachable | Denied |
| --- | --- | --- | --- |
| abandoned-cart-emails | 1 | 0 | 1 |
| analytics | 7 | 0 | 7 |
| app | 2 | 0 | 2 |
| b2b | 1 | 1 | 0 |
| channel-manager | 1 | 0 | 1 |
| content | 3 | 2 | 1 |
| customers | 5 | 0 | 5 |
| finance | 1 | 1 | 0 |
| marketing | 4 | 1 | 3 |
| marketplace | 4 | 0 | 4 |
| microapps | 16 | 1 | 15 |
| orders | 8 | 0 | 8 |
| products | 13 | 6 | 7 |
| reports | 2 | 0 | 2 |
| script-manager | 1 | 0 | 1 |
| settings | 2 | 0 | 2 |
| settings-list | 1 | 1 | 0 |
| storefront-manager | 5 | 0 | 5 |
| transactional-emails | 1 | 0 | 1 |
| **total** | **78** | **13** | **65** |


## What the role can reach

- `/manage/b2b`
- `/manage/content/image-manager`
- `/manage/content/pages`
- `/manage/finance`
- `/manage/marketing/banners`
- `/manage/microapps/promotions-settings-ui`
- `/manage/products`
- `/manage/products/add`
- `/manage/products/brands`
- `/manage/products/categories`
- `/manage/products/search`
- `/manage/products/shared-product-options`
- `/manage/settings-list`

## What it cannot reach

- `/manage/abandoned-cart-emails`
- `/manage/analytics/carts`
- `/manage/analytics/insights`
- `/manage/analytics/merchandising`
- `/manage/analytics/overview`
- `/manage/analytics/purchase-funnel`
- `/manage/analytics/realtime`
- `/manage/analytics/traffic`
- `/manage/app/57695`
- `/manage/app/58914`
- `/manage/channel-manager`
- `/manage/content/blog`
- `/manage/customers`
- `/manage/customers/add`
- `/manage/customers/export`
- `/manage/customers/groups`
- `/manage/customers/import`
- `/manage/marketing/coupons`
- `/manage/marketing/google-customer-reviews`
- `/manage/marketing/promotion-manager`
- `/manage/marketplace/apps/develop`
- `/manage/marketplace/apps/homepage`
- `/manage/marketplace/apps/my-apps`
- `/manage/marketplace/themes`
- `/manage/microapps/ai-labs-ui/mcp-settings`
- `/manage/microapps/api-accounts-ui`
- `/manage/microapps/api-accounts-ui/storefront-tokens`
- `/manage/microapps/data-solutions-ui`
- `/manage/microapps/inventory-locations-app`
- `/manage/microapps/inventory-settings-ui`
- `/manage/microapps/localization-settings-ui`
- `/manage/microapps/ng-currencies`
- `/manage/microapps/ng-order-statuses`
- `/manage/microapps/ng-shipping-manager`
- `/manage/microapps/payments-settings-ui`
- `/manage/microapps/pickup-methods`
- `/manage/microapps/redirects?page&limit&sort&direction`
- `/manage/microapps/store-profile-ui`
- `/manage/microapps/tax`
- `/manage/orders`
- `/manage/orders/add-order`
- `/manage/orders/draft-orders`
- `/manage/orders/export`
- `/manage/orders/gift-certificates`
- `/manage/orders/search`
- `/manage/orders/tracking-numbers?step=1`
- `/manage/orders/view-shipments`
- `/manage/products/export`
- `/manage/products/export-skus`
- `/manage/products/filters`
- `/manage/products/import-skus?step=1`
- `/manage/products/import?step=1`
- `/manage/products/pricelists`
- `/manage/products/product-reviews`
- `/manage/reports/in-store-search`
- `/manage/reports/sales-tax`
- `/manage/script-manager`
- `/manage/settings/email-marketing`
- `/manage/settings/gift-certificates`
- `/manage/storefront-manager/carousel`
- `/manage/storefront-manager/gift-certificates`
- `/manage/storefront-manager/logo`
- `/manage/storefront-manager/my-themes`
- `/manage/storefront-manager/social`
- `/manage/transactional-emails`

## The same account in the permission matrix

The [permission matrix](matrix/README.md) sets this account's permissions one
configuration at a time and probes a fixed route set. With the curated set it
reaches 9 of those 18 routes, and [findings.md](matrix/findings.md) names the
permission behind each page.

## How this was produced

The invite was accepted and a password set through the control panel, driven by
the MCP itself, and the profile then signed in. The password lives in
`~/.config/bigcommerce-admin-ui-mcp/editor-profile.json` with mode 600, outside
this repository, and nothing in the tool or the docs depends on it: the account
and the profile are what the workflow needs, and both are replaceable.

Re-run with:

```bash
BC_PROFILE=~/.local/share/bigcommerce-admin-ui-mcp/profile-editor \
  bigcommerce-admin-ui-mcp inventory --as content-editor
python3 scripts/role-diff.py docs/features/_inventory.json \
  docs/features/roles/content-editor/_inventory.json
```

The numbers move when the platform changes what a permission unlocks, which is
exactly why they are recorded rather than remembered.
