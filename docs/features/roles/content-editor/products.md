# Products

16 pages, 9 supported by the MCP driver. Updated 2026-12-16.

Status legend is in [README.md](README.md).

## View Products [Supported]

`/manage/products` - updated 2026-12-16

![View Products](images/products/products.jpg)

Actions: All Products, Featured, Free Shipping, Last Import, Out Of Stock, Not Visible, Visible, Custom Views, Add, Confirm, Clear filter, Filter, Advanced Search, View 20, small table, large table, grid, Product SKU, Stock Level, Product Name, Price, Not Featured, Options.

Columns: Select All, Toggle Update Inventory Levels, Image, Product SKU, Stock Level, Product Name, Price, Action.

Rows on screen: 13.

Option space: about 4 field combinations (estimate).

- field `select` (select-one, options: -- Choose an Action --, Bulk Edit)
- field `Filter by Keyword` (text)

Notes: 13 links inside table rows.

## Add product [Supported]

`/manage/products/add` - updated 2026-12-16

![Add product](images/products/products-add.jpg)

Actions: toggle menu, More pricing, Add category, Formats, Font Family, Font Sizes, Bullet list, Numbered list, Increase indent, Decrease indent, Fullscreen, Undo, Redo, Bold, Italic, Underline, Cut, Copy, Paste, Clear formatting, Insert/edit link, Remove link, Insert/edit image, Insert/edit media, Table, Page break, Text color, Background color, Source code, Add from URL, Upload Images, Show Advanced Pricing, Edit inventory, Add Variant Option, Add Modifier Option, + Add Custom Fields, Reset, Cancel, Save, More Actions.

Option space: about 1000000 field combinations (estimate).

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

Rows on screen: 24.

Option space: about 1000000 field combinations (estimate).

- field `searchQuery` (text)
- field `letter` (select-one, options: -- Any Letter --, 0-9, A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z)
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

## Import [Todo]

`/manage/products/import?step=1` - updated 2026-12-16

Notes: page did not load.

## Export [Todo]

`/manage/products/export` - updated 2026-12-16

Notes: page did not load.

## Categories [Supported]

`/manage/products/categories` - updated 2026-12-16

![Categories](images/products/products-categories.jpg)

Actions: Learn more, Update now, Remind me later, Create a Category, Visible In Menu?, Options.

Columns: Select All Categories, Category Name, Products, Products In Sub Cats, Visible In Menu?, Action.

Rows on screen: 6.

Option space: about 2 field combinations (estimate).

- field `bulk` (select-one, options: -- Choose an Action --, Bulk Update Google Product Categories)

Notes: 12 links inside table rows.

## Options [Supported]

`/manage/products/shared-product-options` - updated 2026-12-16

![Options](images/products/products-shared-product-options.jpg)

Actions: Shared options, Shared modifiers, Learn more, Add shared option, Search, 0 of 0.

Columns: Option name, Display name, Type, Values, Products, Actions.

Option space: about 2 field combinations (estimate).

- field `Search` (search)

## Filtering [Todo]

`/manage/products/filters` - updated 2026-12-16

Notes: page did not load.

## Reviews [Todo]

`/manage/products/product-reviews` - updated 2026-12-16

Notes: page did not load.

## Price lists [Todo]

`/manage/products/pricelists` - updated 2026-12-16

Notes: page did not load.

## Brands [Supported]

`/manage/products/brands` - updated 2026-12-16

![Brands](images/products/products-brands.jpg)

Actions: Add a Brand…, Delete, Filter.

Columns: Brand Name, Products, Action.

Rows on screen: 3.

Option space: about 4 field combinations (estimate).

- field `Filter by Keyword` (text)
- field `on` (checkbox)

Notes: 5 links inside table rows.

## Import SKUs [Todo]

`/manage/products/import-skus?step=1` - updated 2026-12-16

Notes: page did not load.

## Export SKUs [Todo]

`/manage/products/export-skus` - updated 2026-12-16

Notes: page did not load.

## Supercharge your B2B selling with B2B Edition [Supported]

`/manage/b2b` - updated 2026-12-16

![Supercharge your B2B selling with B2B Edition](images/products/b2b.jpg)

Actions: independent IDC study, case studies, Book a demo, Learn more.

## Financing [Supported]

`/manage/finance` - updated 2026-12-16

![Financing](images/products/finance.jpg)

Actions: Learn more.

## Settings [Supported]

`/manage/settings-list` - updated 2026-12-16

![Settings](images/products/settings-list.jpg)

Actions: File access (WebDAV), Storefront API Playground.

Option space: about 2 field combinations (estimate).

- field `Search` (text)
