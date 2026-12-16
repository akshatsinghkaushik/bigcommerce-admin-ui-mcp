# Orders

11 pages, 11 supported by the MCP driver. Updated 2026-12-16.

Status legend is in [README.md](README.md).

## View orders [Supported]

`/manage/orders` - updated 2026-12-16

![View orders](images/orders/orders.jpg)

Actions: All orders, Awaiting payment, Awaiting fulfillment, Awaiting shipment, High risk, Pre-orders, On Backorder, More, Custom views, Add, Export all, Confirm, Clear filter, Filter, Advanced search.

Option space: about 44 field combinations (estimate).

- field `Order action` (select-one, options: Choose an action, Print invoices for selected, Print packing slips for selected, Resend invoices for selected, Capture funds for selected, Export selected, Archive selected, , Pending, Awaiting payment, Awaiting fulfillment, Awaiting shipment, Awaiting pickup, Partially shipped, Completed, Shipped, Cancelled, Declined, Refunded, Disputed, Manual verification required, Partially refunded)
- field `Filter by keyword` (text)

## Add an order [Supported]

`/manage/orders/add-order` - updated 2026-12-16

![Add an order](images/orders/orders-add-order.jpg)

Actions: Learn more, Take me there, Cancel, Back, Next.

Option space: about 61440 field combinations (estimate).

- field `Search` (text)
- field `First Name (Required)` (text)
- field `Last Name (Required)` (text)
- field `Company Name (Optional)` (text)
- field `Phone Number (Optional)` (text)
- field `Address Line 1 (Required)` (text)
- field `Address Line 2 (Optional)` (text)
- field `Suburb/City (Required)` (text)
- field `Country (Required)` (select-one, options: Choose a Country, Afghanistan, Åland Islands, Albania, Algeria, American Samoa, Andorra, Angola, Anguilla, Antarctica, Antigua and Barbuda, Argentina, Armenia, Aruba, Australia, Austria, Azerbaijan, Bahamas, Bahrain, Bangladesh, Barbados, Belarus, Belgium, Belize, Benin, Bermuda, Bhutan, Bolivia, Bonaire, Sint Eustatius and Saba, Bosnia and Herzegovina, Botswana, Bouvet Island, Brazil, British Indian Ocean Territory, Brunei Darussalam, Bulgaria, Burkina Faso, Burundi, Cambodia, Cameroon, Canada, Cape Verde, Cayman Islands, Central African Republic, Chad, Chile, China, Christmas Island, Cocos (Keeling) Islands, Colombia, Comoros, Congo, Congo, the Democratic Republic of the, Cook Islands, Costa Rica, Cote d'Ivoire, Croatia, Curaçao, Cyprus, Czechia)
- field `State/Province (Required)` (text)
- field `Zip/Postcode (Required)` (text)

## Search orders [Supported]

`/manage/orders/search` - updated 2026-12-16

![Search orders](images/orders/orders-search.jpg)

Actions: Cancel, Search.

Option space: about 1000000 field combinations (estimate).

- field `Search keywords` (text)
- field `Order status` (select-one, options: -- Choose an order status --, Pending, Awaiting payment, Awaiting fulfillment, Awaiting shipment, Awaiting pickup, Partially shipped, Completed, Shipped, Cancelled, Declined, Refunded, Disputed, Manual verification required, Partially refunded)
- field `Payment method` (select-one, options: -- Choose a payment method --, Test Payment Gateway)
- field `Shipping provider` (select-one, options: -- Choose a shipping provider --, Australia Post, FedEx, UPS®, Zoom2U, ShipperHQ, Ship by Order Total, Ship by Weight, Flat Rate Per Order, Flat Rate Per Item, Pick Up in Store)
- field `Shipping method` (select-one, options: -- Choose a shipping method --)
- field `Fulfillment source` (select-one, options: -- Choose a fulfillment source --, FBA)
- field `Coupon code` (text)
- field `from` (text)
- field `to` (text)
- field `from $` (text)
- field `to $` (text)
- field `Date range` (select-one, options: -- Choose an order date --, Today, Yesterday, Last 24 hours, Last 7 days, Last 30 days, This month, This year, Custom period)
- field `Sort order` (select-one, options: ID, Customer, Date, Status, Messages, Total)
- field `in` (select-one, options: Ascending order, Descending order)

## Export orders [Supported]

`/manage/orders/export` - updated 2026-12-16

![Export orders](images/orders/orders-export.jpg)

Actions: create a new one..

## Draft orders Add new [Supported]

`/manage/orders/draft-orders` - updated 2026-12-16

![Draft orders Add new](images/orders/orders-draft-orders.jpg)

Actions: Add new.

Columns: Date, Customer, URL, Channel, Total, Staff Notes / Customer Comments, Action.

## View shipments [Supported]

`/manage/orders/view-shipments` - updated 2026-12-16

![View shipments](images/orders/orders-view-shipments.jpg)

Actions: All shipments, Custom views, SaveContinueButton1, Export all, Clear filter, Filter, Search.

Option space: about 2 field combinations (estimate).

- field `Filter by keyword` (text)

## Tracking numbers [Supported]

`/manage/orders/tracking-numbers?step=1` - updated 2026-12-16

![Tracking numbers](images/orders/orders-tracking-numbers-step-1.jpg)

Actions: Next ».

Rows on screen: 9.

Option space: about 120 field combinations (estimate).

- field `updateOrderStatus` (select-one, options: -- Do not update --, Pending, Awaiting payment, Awaiting fulfillment, Awaiting shipment, Awaiting pickup, Partially shipped, Completed, Shipped, Cancelled, Declined, Refunded, Disputed, Manual verification required, Partially refunded)
- field `importfile` (file)
- field `FieldSeparator` (text)
- field `FieldEnclosure` (text)

Notes: 1 links inside table rows.

## Gift certificates [Supported]

`/manage/orders/gift-certificates` - updated 2026-12-16

![Gift certificates](images/orders/orders-gift-certificates.jpg)

Actions: customize your gift certificate email, All gift certificates, Custom views, Clear filter, Filter, Advanced search, Code, Customer name, Amount, Balance, Date purchased, Status, Action.

Columns: Select All, Toggle gift certificate details, Code, Customer name, Amount, Balance, Date purchased, Status, Action.

Option space: about 2 field combinations (estimate).

- field `Filter by keyword` (text)

## Supercharge your B2B selling with B2B Edition [Supported]

`/manage/b2b` - updated 2026-12-16

![Supercharge your B2B selling with B2B Edition](images/orders/b2b.jpg)

Actions: independent IDC study, case studies, Book a demo, Learn more.

## Financing [Supported]

`/manage/finance` - updated 2026-12-16

![Financing](images/orders/finance.jpg)

Actions: Learn more.

## Settings [Supported]

`/manage/settings-list` - updated 2026-12-16

![Settings](images/orders/settings-list.jpg)

Actions: Store profile, Localization, Currencies, Payments, Locations, Pick up methods, Shipping, Tax, Website, Display, Share, URL structure, Search, Security & Privacy, Miscellaneous, Order notifications, Returns, Statuses, Inventory, Gift wrapping, Comments, Promotions and coupons, Domain name, 301 Redirects, Email & DNS records, SSL certificates, Accounting, Data solutions, Checkout, Account sign up form, Export templates, Store logs, File access (WebDAV), Users, Storefront API Playground, Store-level API accounts, Storefront API tokens, MCP.

Option space: about 2 field combinations (estimate).

- field `Search` (text)
