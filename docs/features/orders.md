# Orders

11 pages, 10 supported by the MCP driver.

Status legend is in [README.md](README.md).

## View orders [Supported]

`/manage/orders`

Actions: All orders, Awaiting payment, Awaiting fulfillment, Awaiting shipment, High risk, Pre-orders, On Backorder, More, Custom views, Add, Export all, Confirm, Clear filter, Filter, Advanced search.

- field `Order action` (select-one, options: Choose an action, Print invoices for selected, Print packing slips for selected, Resend invoices for selected, Capture funds for selected, Export selected, Archive selected, , Pending, Awaiting payment, Awaiting fulfillment, Awaiting shipment)
- field `Filter by keyword` (text)

## Add an order [Supported]

`/manage/orders/add-order`

Actions: Learn more, Take me there, Cancel, Back, Next.

- field `Search` (text)
- field `First Name (Required)` (text)
- field `Last Name (Required)` (text)
- field `Company Name (Optional)` (text)
- field `Phone Number (Optional)` (text)
- field `Address Line 1 (Required)` (text)
- field `Address Line 2 (Optional)` (text)
- field `Suburb/City (Required)` (text)
- field `Country (Required)` (select-one, options: Choose a Country, Afghanistan, Åland Islands, Albania, Algeria, American Samoa, Andorra, Angola, Anguilla, Antarctica, Antigua and Barbuda, Argentina)
- field `State/Province (Required)` (text)
- field `Zip/Postcode (Required)` (text)

## Search orders [Supported]

`/manage/orders/search`

Actions: Cancel, Search.

- field `Search keywords` (text)
- field `Order status` (select-one, options: -- Choose an order status --, Pending, Awaiting payment, Awaiting fulfillment, Awaiting shipment, Awaiting pickup, Partially shipped, Completed, Shipped, Cancelled, Declined, Refunded)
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

`/manage/orders/export`

Actions: create a new one..

## Draft orders Add new [Supported]

`/manage/orders/draft-orders`

Actions: Add new.

## View shipments [Supported]

`/manage/orders/view-shipments`

Actions: All shipments, Custom views, SaveContinueButton1, Export all, Clear filter, Filter, Search.

- field `Filter by keyword` (text)

## Tracking numbers [WIP]

`/manage/orders/tracking-numbers?step=1`

- field `updateOrderStatus` (select-one, options: -- Do not update --, Pending, Awaiting payment, Awaiting fulfillment, Awaiting shipment, Awaiting pickup, Partially shipped, Completed, Shipped, Cancelled, Declined, Refunded)
- field `importfile` (file)
- field `FieldSeparator` (text)
- field `FieldEnclosure` (text)

Notes: file input: importfile; 2 links inside table rows.

## Gift certificates [Supported]

`/manage/orders/gift-certificates`

Actions: customize your gift certificate email, All gift certificates, Custom views, Clear filter, Filter, Advanced search.

- field `Filter by keyword` (text)

Notes: 7 links inside table rows.

## Supercharge your B2B selling with B2B Edition [Supported]

`/manage/b2b`

Actions: independent IDC study, case studies, Book a demo, Learn more.

## Financing [Supported]

`/manage/finance`

Actions: Learn more.

## Settings [Supported]

`/manage/settings-list`

Actions: Store profile Basic information about your business, Localization Languages and regional settings for your storefronts, Currencies Currencies customers will see and be charged in at your store, Payments Payment methods for the currencies you support in your store, Locations Locations represent the physical places where you stock inventory, Pick up methods Create and edit in-person pick up methods for online orders., Shipping Store's origin address, shipping zones, and shipping services, Tax Your own tax rules and recommended services, Display Settings related to displaying products, categories, control panel etc., Share Social sharing settings on product pages and blog posts, URL structure Product, category and web pages URL settings, Search NEW Default product sort, default content sort, search logic, Security & Privacy Security & privacy settings for storefront and control panel, Miscellaneous Email settings, advanced store settings, order settings, throttler, Returns Products return rules, Statuses Order statuses and order status descriptions, Inventory What shoppers will see when a product is out of stock, etc., Gift wrapping Name your gift wrapping option, set a price, etc., Comments Shoppers comments about products, Promotions and coupons Promotion calculation rules and coupon limits, Domain name Buy a new domain or add an existing one, Email & DNS records Manage your domain, subdomain, and email records, SSL certificates Encrypting Internet traffic and verifying server identity, Accounting Connecting accounting software, Checkout Features that minimize friction and smooth process of checkout, Account sign up form List of form fields for signup, addresses on checkout etc., Export templates Orders, customers and products export settings, Store logs System logs and staff action logs rules, File access (WebDAV) Application that allows uploading files to store's server, Users Providing access to the administration area of your store, Storefront API Playground API queries examples and additional information, Storefront API tokens View and revoke tokens used to access the Storefront API, MCP NEW Enable and configure Model Context Protocol endpoints for AI agents.

- field `Search` (text)
