# Settings

17 pages, 17 supported by the MCP driver. Updated 2026-12-16.

Status legend is in [README.md](README.md).

## Settings [Supported]

`/manage/settings-list` - updated 2026-12-16

![Settings](images/settings/settings-list.jpg)

Actions: Store profile, Localization, Currencies, Payments, Locations, Pick up methods, Shipping, Tax, Website, Display, Share, URL structure, Search, Security & Privacy, Miscellaneous, Order notifications, Returns, Statuses, Inventory, Gift wrapping, Comments, Promotions and coupons, Domain name, 301 Redirects, Email & DNS records, SSL certificates, Accounting, Data solutions, Checkout, Account sign up form, Export templates, Store logs, File access (WebDAV), Users, Storefront API Playground, Store-level API accounts, Storefront API tokens, MCP.

Option space: about 2 field combinations (estimate).

- field `Search` (text)

## Store profile [Supported]

`/manage/microapps/store-profile-ui` - updated 2026-12-16

![Store profile](images/settings/microapps-store-profile-ui.jpg)

Actions: Go to Localization settings, Settings, upload an image logo instead., toggle menu, Save.

Option space: about 32 field combinations (estimate).

- field `Store display name` (text, required)
- field `Address *` (textarea, required)
- field `Address type *` (text, required)
- field `Email *` (text, required)
- field `Phone` (text)

## Localization [Supported]

`/manage/microapps/localization-settings-ui` - updated 2026-12-16

![Localization](images/settings/microapps-localization-settings-ui.jpg)

Actions: Settings, Country, Storefront Languages, Physical dimensions, Date and timezone, toggle menu, Show format settings, Set standard formats for Australia, Save, Cancel.

Columns: Channel, Type, Default language, Additional languages, Actions.

Rows on screen: 1.

Option space: about 2 field combinations (estimate).

- field `Default country` (text, required)

## Currencies [Supported]

`/manage/microapps/ng-currencies` - updated 2026-12-16

![Currencies](images/settings/microapps-ng-currencies.jpg)

Actions: Settings, Learn more about currencies, supported plans, more, Add new currency.

Columns: Currency name, Payment provider, Actions.

Rows on screen: 1.

Notes: 2 links inside table rows.

## Payment methods [Supported]

`/manage/microapps/payments-settings-ui` - updated 2026-12-16

![Payment methods](images/settings/microapps-payments-settings-ui.jpg)

Actions: Settings, Learn more, toggle menu, Payment configuration, + 2 more, Learn More, Set up, Embedded and Open providers explained.

Option space: about 8 field combinations (estimate).

- field `Show payment methods for: *` (text, required)
- field `Embedded` (submit)
- field `Open` (submit)

## Locations [Supported]

`/manage/microapps/inventory-locations-app` - updated 2026-12-16

![Locations](images/settings/microapps-inventory-locations-app.jpg)

Actions: Settings, Add new, shipping methods, pickup methods, Learn more, Give feedback.

Columns: Id, Name, Address, Shipping Origin, Status.

Rows on screen: 1.

Notes: 1 links inside table rows.

## Pick up in-store [Supported]

`/manage/microapps/pickup-methods` - updated 2026-12-16

![Pick up in-store](images/settings/microapps-pickup-methods.jpg)

Actions: Settings, Manage locations, Add new, 0 of 0.

Columns: Name, Location.

## Shipping [Supported]

`/manage/microapps/ng-shipping-manager` - updated 2026-12-16

![Shipping](images/settings/microapps-ng-shipping-manager.jpg)

Actions: Settings, Learn more, Video tutorial, Edit shipping origin address, Add shipping zone, Basic shipping rules, Advanced shipping rules, View the ShipperHQ privacy policy, Install ShipperHQ, Edit out of delivery zone message.

Columns: Name, Description, Toggle, Actions, Name, Description, Actions.

Rows on screen: 2.

Notes: 2 links inside table rows.

## Tax Add tax service [Supported]

`/manage/microapps/tax` - updated 2026-12-16

![Tax Add tax service](images/settings/microapps-tax.jpg)

Actions: Settings, Add tax service, Dismiss, Install, Edit Basic Tax, Edit tax settings.

## Order Statuses [Supported]

`/manage/microapps/ng-order-statuses` - updated 2026-12-16

![Order Statuses](images/settings/microapps-ng-order-statuses.jpg)

Actions: Settings, Learn more, Edit.

Columns: Status, Status description.

Rows on screen: 15.

## Inventory [Supported]

`/manage/microapps/inventory-settings-ui` - updated 2026-12-16

![Inventory](images/settings/microapps-inventory-settings-ui.jpg)

Actions: Settings, toggle menu, Learn more, Add new message, Cancel, Save.

Columns: ID, Name, Message, Default.

Rows on screen: 1.

Option space: about 2048 field combinations (estimate).

- field `When a product can no longer be sold` (text, required)
- field `When a product option can no longer be sold` (text, required)
- field `Update stock levels` (text, required)
- field `Stock level display` (text, required)
- field `Out of stock message` (text)
- field `Blank message` (textarea)
- field `` (textarea)
- field `Backorder availability prompt input` (text)
- field `Shipping expectation message input` (text)
- field `Low stock level reached` (text)
- field `Out of stock reached` (text)

## Promotions and coupons [Supported]

`/manage/microapps/promotions-settings-ui` - updated 2026-12-16

![Promotions and coupons](images/settings/microapps-promotions-settings-ui.jpg)

Actions: promotion prioritization, toggle menu, Save.

Option space: about 2 field combinations (estimate).

- field `Number of coupons allowed at checkout on a single order` (text, required)

## Redirects [Supported]

`/manage/microapps/redirects?page&limit&sort&direction` - updated 2026-12-16

![Redirects](images/settings/microapps-redirects-page-limit-sort-direction.jpg)

Actions: Settings, Export All, Import, Create Redirect, Search.

Option space: about 2 field combinations (estimate).

- field `Search redirects` (text)

## Data solutions [Supported]

`/manage/microapps/data-solutions-ui` - updated 2026-12-16

![Data solutions](images/settings/microapps-data-solutions-ui.jpg)

Actions: Settings, Learn more, Connect, Show advanced settings.

## Store-level API accounts [Supported]

`/manage/microapps/api-accounts-ui` - updated 2026-12-16

![Store-level API accounts](images/settings/microapps-api-accounts-ui.jpg)

Actions: Settings, Learn More, Export CSV, Create API account, Click here.

Columns: Account name, Scopes, Active webhooks.

Rows on screen: 2.

Notes: 2 links inside table rows.

## Storefront API tokens [Supported]

`/manage/microapps/api-accounts-ui/storefront-tokens` - updated 2026-12-16

![Storefront API tokens](images/settings/microapps-api-accounts-ui-storefront-tokens.jpg)

Actions: Learn More, Storefront tokens, Private tokens, Customer impersonation tokens.

## MCP [Supported]

`/manage/microapps/ai-labs-ui/mcp-settings` - updated 2026-12-16

![MCP](images/settings/microapps-ai-labs-ui-mcp-settings.jpg)

Actions: API and MCP, Early access.
