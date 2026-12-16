# Run 2026-12-16-081423-sample-run

- store: https://store-g2h5i5tjyh.mybigcommerce.com
- started: 2026-12-16T08:14:23Z
- ended: 2026-12-16T08:14:40Z
- outcome: 4 steps, 3 with a screenshot, 0 failed
- video: video.mp4

## Steps

| # | at | action | page | summary |
|---|---|---|---|---|
| 1 | 08:14:27Z | goto | products / brands | went to products / brands |
| 2 | 08:14:31Z | page | products / brands | products / brands: 30 elements |
| 3 | 08:14:35Z | check | products / brands | checked "on" |
| 4 | 08:14:40Z | check | products / brands | unchecked "on" |

## Network

```mermaid
sequenceDiagram
    participant A as Agent
    participant B as Browser
    participant S as Server
    A->>B: went to products / brands
    B->>S: GET /manage/products/brands
    S-->>B: 200
    B->>S: GET /manage/microapps/ng-brands
    S-->>B: 200
    B->>S: GET /admin/brands?direction=&preference=viewBrands&sort=
    S-->>B: 200
```

| # | action | method | path | status | ms |
|---|---|---|---|---|---|
| 1 | went to products / brands | GET | /manage/products/brands | 200 | 575 |
| 1 | went to products / brands | GET | /manage/microapps/ng-brands | 200 | 500 |
| 1 | went to products / brands | GET | /admin/brands?direction=&preference=viewBrands&sort= | 200 | 460 |

## Record

```json
{
  "count": 4,
  "failed": 0,
  "run": "2026-12-16-081423-sample-run",
  "started": "2026-12-16T08:14:23Z",
  "steps": [
    {
      "at": "2026-12-16T08:14:27Z",
      "error": null,
      "ms": 3753,
      "network": [
        {
          "kind": "Document",
          "method": "GET",
          "ms": 575,
          "path": "/manage/products/brands",
          "status": 200
        },
        {
          "kind": "Document",
          "method": "GET",
          "ms": 500,
          "path": "/manage/microapps/ng-brands",
          "status": 200
        },
        {
          "kind": "XHR",
          "method": "GET",
          "ms": 460,
          "path": "/admin/brands?direction=&preference=viewBrands&sort=",
          "status": 200
        }
      ],
      "ok": true,
      "screenshot": "steps/001-go-to-manage-products-brands.png",
      "section": "products / brands",
      "seq": 1,
      "summary": "went to products / brands",
      "tool": "goto",
      "url": "https://store-g2h5i5tjyh.mybigcommerce.com/manage/products/brands"
    },
    {
      "at": "2026-12-16T08:14:31Z",
      "error": null,
      "ms": 588,
      "network": [],
      "ok": true,
      "screenshot": null,
      "section": "products / brands",
      "seq": 2,
      "summary": "products / brands: 30 elements",
      "tool": "page",
      "url": "https://store-g2h5i5tjyh.mybigcommerce.com/manage/products/brands"
    },
    {
      "at": "2026-12-16T08:14:35Z",
      "error": null,
      "ms": 616,
      "network": [],
      "ok": true,
      "screenshot": "steps/003-check-ref-some-true.png",
      "section": "products / brands",
      "seq": 3,
      "summary": "checked \"on\"",
      "tool": "check",
      "url": "https://store-g2h5i5tjyh.mybigcommerce.com/manage/products/brands"
    },
    {
      "at": "2026-12-16T08:14:40Z",
      "error": null,
      "ms": 630,
      "network": [],
      "ok": true,
      "screenshot": "steps/004-check-ref-some-false.png",
      "section": "products / brands",
      "seq": 4,
      "summary": "unchecked \"on\"",
      "tool": "check",
      "url": "https://store-g2h5i5tjyh.mybigcommerce.com/manage/products/brands"
    }
  ],
  "store": "https://store-g2h5i5tjyh.mybigcommerce.com"
}
```
