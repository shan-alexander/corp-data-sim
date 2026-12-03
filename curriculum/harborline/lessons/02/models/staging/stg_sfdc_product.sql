---
description: Salesforce products. One current row per product. The NetSuite item id sits on the product.
source_format: parquet
scan_path: "$bronze/salesforce/product.parquet"
source_name: sfdc
source_table: product
grain: [product_id]
unique_key: [product_id]
tests:
  not_null: [product_id, name, family, list_price_cents, netsuite_item_id]
  unique: [product_id]
  fail_on_error: true
columns:
  product_id:
    description: Salesforce product id
  name:
    description: Product name
  family:
    description: Relay, Insight, Connect, Services, or Platform
  is_flagship:
    description: Text true or false. Relay Platform, Insight Analytics, and Connect Hub are flagships
  is_service:
    description: Text true or false. Services are billed on a short term
  list_price_cents:
    description: Monthly list price in cents
  netsuite_item_id:
    description: NetSuite item id. The crosswalk stays in meta
---
SELECT
    product_id,
    name,
    family,
    is_flagship,
    is_service,
    list_price_cents,
    netsuite_item_id
FROM {{ source('sfdc', 'product') }}
