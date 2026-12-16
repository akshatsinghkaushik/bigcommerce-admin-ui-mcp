# Products

16 pages, 14 supported by the MCP driver.

Status legend is in [README.md](README.md).

## View Products [Supported]

`/manage/products`

Actions: All Products, Featured, Free Shipping, Last Import, Out Of Stock, Not Visible, Visible, Custom Views, Add, Confirm, Clear filter, Filter, Advanced Search, View 20, small table, large table, grid.

- field `select` (select-one, options: -- Choose an Action --, Bulk Edit, List These Products on eBay..., Export These Products...)
- field `Filter by Keyword` (text)

Notes: 56 links inside table rows.

## Add product [Supported]

`/manage/products/add`

Actions: toggle menu, More pricing, Add category, Formats, Font Family, Font Sizes, Bullet list, Numbered list, Increase indent, Decrease indent, Fullscreen, Undo, Redo, Bold, Italic, Underline, Cut, Copy, Paste, Clear formatting, Insert/edit link, Remove link, Insert/edit image, Insert/edit media, Table, Page break, Text color, Background color, Source code, Add from URL, Upload Images, Show Advanced Pricing, Edit inventory, Add Variant Option, Add Modifier Option, + Add Custom Fields, Reset, Cancel, Save, More Actions.

- field `Product Name *` (text, required)
- field `SKU` (text)
- field `Product Type` (text)
- field `Default Price * (including tax)` (text, required)
- field `Brand` (text)
- field `Weight *` (text, required)
- field `Manufacturer Part Number (MPN)` (text)
- field `Product UPC/EAN` (text)
- field `Global Trade Item Number (GTIN)` (text)
- field `Bin Picking Number (BPN)` (text)
- field `Tax Class` (text)
- field `Search Keywords` (text)
- field `Sort Order` (text)
- field `Template Layout File` (text)
- field `Warranty Information` (textarea)
- field `Availability Text` (text)
- field `Condition` (text)
- field `Weight (KGS) *` (text, required)
- field `Width (Centimeters)` (text)
- field `Height (Centimeters)` (text)
- field `Depth (Centimeters)` (text)
- field `Fixed Shipping Price` (text)
- field `Minimum Purchase Quantity` (text)
- field `Maximum Purchase Quantity` (text)
- field `Page Title` (text)
- field `Product URL *` (text, required)
- field `Meta Description` (text)
- field `Object Type` (text)

## Search [Supported]

`/manage/products/search`

Actions: Cancel, Search.

- field `searchQuery` (text)
- field `letter` (select-one, options: -- Any Letter --, 0-9, A, B, C, D, E, F, G, H, I, J)
- field `brand` (select-one, options: -- All Brand Names --, Common Good, OFS, Sagaform)
- field `priceFrom` (text)
- field `priceTo` (text)
- field `soldFrom` (text)
- field `soldTo` (text)
- field `inventoryFrom` (text)
- field `inventoryTo` (text)
- field `visibility` (select-one, options: No Preference, Only visible products, Only invisible products)
- field `featured` (select-one, options: No Preference, Only featured products, Only non-featured products)
- field `freeShipping` (select-one, options: No Preference, Only free shipping, Only paid shipping)
- field `status` (select-one, options: No Preference, Products that can be purchased, Products that can be pre-ordered, Products that cannot be purchased)
- field `sortField` (select-one, options: ID, SKU, In Stock, Product Name, Price, Visible)
- field `sortOrder` (select-one, options: Ascending Order, Descending Order)

Notes: 7 links inside table rows.

## Import [WIP]

`/manage/products/import?step=1`

- field `importfile` (file)
- field `Checkbox Multi-choice (radio) Multi-choice (rectangle) Multi-choice (select) Product Pick List Product Pick List with images Swatch` (select-one, options: Checkbox, Multi-choice (radio), Multi-choice (rectangle), Multi-choice (select), Product Pick List, Product Pick List with images, Swatch)
- field `FieldSeparator` (text)
- field `FieldEnclosure` (text)

Notes: file input: importfile; 5 links inside table rows.

## Export products [Supported]

`/manage/products/export`

Actions: create a new export template, Learn more, View updates, tutorial, Export options, Export preview, Cancel, Continue.

- field `template` (select-one, options: Bulk Edit, Default)

## Categories [Supported]

`/manage/products/categories`

Actions: Learn more, Update now, Remind me later, Create a Category.

- field `bulk` (select-one, options: -- Choose an Action --, Bulk Update Google Product Categories)

Notes: 19 links inside table rows.

## Options [Supported]

`/manage/products/shared-product-options`

Actions: Shared options, Shared modifiers, Learn more, Add shared option, Search, 0 of 0.

- field `Search` (search)

## Filtering products [Supported]

`/manage/products/filters`

Actions: Learn More, Enable Product Filters, Enable Later, toggle menu, Save.

- field `` (combobox)
- field `Storefront (all categories)` (text)
- field `Visible product filters` (text)

Notes: 7 links inside table rows.

## Reviews [Supported]

`/manage/products/product-reviews`

Actions: Delete Selected, Approve Selected, Disapprove Selected, Clear filter, Filter.

- field `Filter by Keyword` (text)

Notes: 14 links inside table rows.

## Price lists [Supported]

`/manage/products/pricelists`

Actions: Create new, Support and resources, Share your feedback, Continue.

## Brands [Supported]

`/manage/products/brands`

Actions: Add a Brand…, Delete, Filter.

- field `Filter by Keyword` (text)
- field `on` (checkbox)

Notes: 5 links inside table rows.

## Import SKUs [WIP]

`/manage/products/import-skus?step=1`

- field `importfile` (file)
- field `FieldSeparator` (text)
- field `FieldEnclosure` (text)

Notes: file input: importfile; 6 links inside table rows.

## Export SKUs [Supported]

`/manage/products/export-skus`

Actions: create a new export template, Learn more, View updates, tutorial, Export options, Export preview, Cancel, Continue.

- field `template` (select-one, options: SKU Inventory Management)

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
