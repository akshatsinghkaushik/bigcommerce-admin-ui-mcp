# Customers

8 pages, 7 supported by the MCP driver.

Status legend is in [README.md](README.md).

## Customers [Supported]

`/manage/customers`

Actions: Add customer, Export, Learn more, Give feedback, Take me back, Search, Filters, 1 - 2 of 2.

- field `Search` (search)

Notes: 6 links inside table rows.

## Add customer [Supported]

`/manage/customers/add`

Actions: Customer details, Customer address book, Save and add another, Add customer.

- field `First name` (text, required)
- field `Last name` (text, required)
- field `Company name (optional)` (text)
- field `Email` (email, required)
- field `Customer group` (select-one, options: , -- None (no customer group) --)
- field `Phone (optional)` (tel)
- field `Store credit (optional)` (text)
- field `Receive ACS/review emails` (select-one, options: Yes, No)
- field `Force password reset on next login` (select-one, options: Yes, No)
- field `Tax exempt code (optional)` (text)
- field `Password` (password, required)
- field `Confirm password` (password, required)

## Import customers [WIP]

`/manage/customers/import`

Actions: Learn more, Next ».

- field `Please select a file to import` (file, required)
- field `Field separator Required*` (text, required)
- field `Field Enclosure Required*` (text, required)

Notes: file input: Please select a file to import.

## Export customers [Supported]

`/manage/customers/export`

Actions: create a new export template, Export options, Export preview, Continue.

- field `select` (select-one, options: , Bulk edit, Default)

## Customer groups [Supported]

`/manage/customers/groups`

Actions: Create new, Manage default customer groups, Search, 0 of 0.

- field `Search` (search)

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
