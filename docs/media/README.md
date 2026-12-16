# Sample media

Animated GIFs of real runs, generated from the same `video.mp4` a run produces.
They show the settled page rather than the loading state: the screencast's first
frames are a spinner, so each sample is cut from the last seconds of the
recording.

| File | Operation |
| --- | --- |
| [browse-products.gif](browse-products.gif) | open Products, read the list as elements |
| [filter-products.gif](filter-products.gif) | type a keyword into the filter, apply it, read the result |
| [open-add-product.gif](open-add-product.gif) | open the add product form without saving |
| [customers-list.gif](customers-list.gif) | open Customers, read the list as rows |

Regenerate them against a signed-in profile:

```bash
BIN=./target/release/bigcommerce-admin-ui-mcp sh scripts/make-samples.sh
```

Each sample is a read-only operation. The script records a run, converts the
video to a 640px, 64-colour GIF, and deletes the run folder. If `gifsicle` is
installed it also lossy-compresses the result.

The page screenshots in [features/](../features/) are a different thing: one JPEG
per control panel page, taken at the moment the inventory ran, so a page that
changes between releases is visible in the diff.
