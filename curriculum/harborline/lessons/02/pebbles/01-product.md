---
pebble: 1
title: Product
model: dim_product
layer: mart
task: fill
opens: models/staging/stg_sfdc_product.sql
---
# Product

A product is current. Harborline does not keep product history. `dim_account` is the dimension that does.

Open the staging file from the bar above. `is_flagship` and `is_service` arrive as the text `true` or `false`. The dimension stores booleans, the same cast `dim_contact` uses for `is_primary`. `product_key` is `product_id`. `netsuite_item_id` is the NetSuite item. The product crosswalk stays in `meta/`.

Relay Platform, Insight Analytics, and Connect Hub are the flagships. Implementation, Onboarding, Services Retainer, and Training are the services.

`not_null` on `product_key`, `name`, `family`, `is_flagship`, `is_service`, `list_price_cents`, and `netsuite_item_id`. `unique` on `product_key`.

Start the file, apply the flag cast, and read the line that landed before you run.

<details>
<summary>Hint</summary>

`is_flagship = 'true' AS is_flagship` and `is_service = 'true' AS is_service`. Apply inserts both lines at `-- TODO: flags`. You can type them there yourself.

</details>

## Done when

```sql
SELECT COUNT(*) AS products
FROM hbl_lesson02_dev_mart.mart.dim_product;
```

30 products. Both flags are booleans.

```sql skeleton
---
description: One current row per product.
grain: [product_key]
unique_key: [product_key]
tests:
  not_null: [product_key, name, family, is_flagship, is_service, list_price_cents, netsuite_item_id]
  unique: [product_key]
  fail_on_error: true
---
SELECT
    product_id AS product_key,
    name,
    family,
    -- TODO: flags
    list_price_cents,
    netsuite_item_id
FROM {{ ref('stg_sfdc_product') }}
```

```sql helper flags
    is_flagship = 'true' AS is_flagship,
    is_service = 'true' AS is_service,
```

Next: [Calendar](02-calendar.md).

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
