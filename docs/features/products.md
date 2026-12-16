# Products

16 pages, 16 supported by the MCP driver. Updated 2026-12-16.

Status legend is in [README.md](README.md).

## View Products [Supported]

`/manage/products` - updated 2026-12-16

![View Products](images/products/products.jpg)

Actions: All Products, Featured, Free Shipping, Last Import, Out Of Stock, Not Visible, Visible, Custom Views, Add, Confirm, Clear filter, Filter, Advanced Search, View 20, small table, large table, grid, Product SKU, Stock Level, Product Name, Price, Not Featured, Options.

- field `select` (select-one, options: -- Choose an Action --, Bulk Edit, List These Products on eBay..., Export These Products...)
- field `Filter by Keyword` (text)

Notes: 13 links inside table rows.

## Add product [Supported]

`/manage/products/add` - updated 2026-12-16

![Add product](images/products/products-add.jpg)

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

`/manage/products/search` - updated 2026-12-16

![Search](images/products/products-search.jpg)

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

## Import [Supported]

`/manage/products/import?step=1` - updated 2026-12-16

![Import](images/products/products-import-step-1.jpg)

Actions: View updates, Cancel, Next ».

- field `importfile` (file)
- field `Checkbox Multi-choice (radio) Multi-choice (rectangle) Multi-choice (select) Product Pick List Product Pick List with images Swatch` (select-one, options: Checkbox, Multi-choice (radio), Multi-choice (rectangle), Multi-choice (select), Product Pick List, Product Pick List with images, Swatch)
- field `FieldSeparator` (text)
- field `FieldEnclosure` (text)

Notes: 2 links inside table rows.

## Export products [Supported]

`/manage/products/export` - updated 2026-12-16

![Export products](images/products/products-export.jpg)

Actions: create a new export template, Learn more, View updates, tutorial, Export options, Export preview, Cancel, Continue.

- field `template` (select-one, options: Bulk Edit, Default)

## Categories [Supported]

`/manage/products/categories` - updated 2026-12-16

![Categories](images/products/products-categories.jpg)

Actions: Learn more, Update now, Remind me later, Create a Category, Visible In Menu?, Options.

- field `bulk` (select-one, options: -- Choose an Action --, Bulk Update Google Product Categories)

Notes: 12 links inside table rows.

## Options [Supported]

`/manage/products/shared-product-options` - updated 2026-12-16

![Options](images/products/products-shared-product-options.jpg)

Actions: Shared options, Shared modifiers, Learn more, Add shared option, Search, 0 of 0.

- field `Search` (search)

## Filtering products [Supported]

`/manage/products/filters` - updated 2026-12-16

![Filtering products](images/products/products-filters.jpg)

Actions: Learn More, Enable Product Filters, Enable Later, toggle menu, Category, Brand, Color, Size, Price, Rating, Other, Save.

- field `` (combobox)
- field `Storefront (all categories)` (text)
- field `Visible product filters` (text)

## Reviews [Supported]

`/manage/products/product-reviews` - updated 2026-12-16

![Reviews](images/products/products-product-reviews.jpg)

Actions: Delete Selected, Approve Selected, Disapprove Selected, Clear filter, Filter, Product, Rating, Posted By, Date, Status, Options.

- field `Filter by Keyword` (text)

Notes: 7 links inside table rows.

## Price lists [Supported]

`/manage/products/pricelists` - updated 2026-12-16

![Price lists](images/products/products-pricelists.jpg)

Actions: Create new, Support and resources, Share your feedback, Continue.

## Brands [Supported]

`/manage/products/brands` - updated 2026-12-16

![Brands](images/products/products-brands.jpg)

Actions: Add a Brand…, Delete, Filter.

- field `Filter by Keyword` (text)
- field `on` (checkbox)

Notes: 5 links inside table rows.

## Import SKUs [Supported]

`/manage/products/import-skus?step=1` - updated 2026-12-16

![Import SKUs](images/products/products-import-skus-step-1.jpg)

Actions: View updates, Cancel, Next ».

- field `importfile` (file)
- field `FieldSeparator` (text)
- field `FieldEnclosure` (text)

Notes: 3 links inside table rows.

## Export SKUs [Supported]

`/manage/products/export-skus` - updated 2026-12-16

![Export SKUs](images/products/products-export-skus.jpg)

Actions: create a new export template, Learn more, View updates, tutorial, Export options, Export preview, Cancel, Continue.

- field `template` (select-one, options: SKU Inventory Management)

## Supercharge your B2B selling with B2B Edition [Supported]

`/manage/b2b` - updated 2026-12-16

![Supercharge your B2B selling with B2B Edition](images/analytics/b2b.jpg)

Actions: independent IDC study, case studies, Book a demo, Learn more.

## Financing [Supported]

`/manage/finance` - updated 2026-12-16

![Financing](images/analytics/finance.jpg)

Actions: Learn more.

## Settings [Supported]

`/manage/settings-list` - updated 2026-12-16

![Settings](images/analytics/settings-list.jpg)

Actions: Store profile, Localization, Currencies, Payments, Locations, Pick up methods, Shipping, Tax, Website, Display, Share, URL structure, Search, Security & Privacy, Miscellaneous, Order notifications, Returns, Statuses, Inventory, Gift wrapping, Comments, Promotions and coupons, Domain name, 301 Redirects, Email & DNS records, SSL certificates, Accounting, Data solutions, Checkout, Account sign up form, Export templates, Store logs, File access (WebDAV), Users, Storefront API Playground, Store-level API accounts, Storefront API tokens, MCP.

- field `Search` (text)
