---
description: One current row per product. Type 1. The account dimension is the one that keeps history.
grain: [product_key]
unique_key: [product_key]
tests:
  not_null: [product_key, name, family, is_flagship, is_service, list_price_cents, netsuite_item_id]
  unique: [product_key]
  fail_on_error: true
columns:
  product_key:
    description: Salesforce product id
  name:
    description: Product name
  family:
    description: Relay, Insight, Connect, Services, or Platform
  is_flagship:
    description: True for Relay Platform, Insight Analytics, and Connect Hub
  is_service:
    description: True for implementation, onboarding, retainer, and training
  list_price_cents:
    description: Monthly list price in cents
  netsuite_item_id:
    description: NetSuite item id for this product
---
SELECT
    product_id AS product_key,
    name,
    family,
    is_flagship = 'true' AS is_flagship,
    is_service = 'true' AS is_service,
    list_price_cents,
    netsuite_item_id
FROM {{ ref('stg_sfdc_product') }}
