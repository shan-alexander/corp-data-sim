---
description: One row per quoted product on a Closed Won deal. The sum of amount_cents is the deal's TCV.
grain: [opportunity_line_key]
unique_key: [opportunity_line_key]
tests:
  not_null: [opportunity_line_key, opportunity_key, product_key, quantity, monthly_price_cents, term_months, amount_cents]
  unique: [opportunity_line_key]
  fail_on_error: true
columns:
  opportunity_line_key:
    description: Salesforce opportunity line id
  opportunity_key:
    description: Closed Won opportunity
  product_key:
    description: Product quoted on the line
  quantity:
    description: Units quoted
  monthly_price_cents:
    description: Monthly price in cents
  term_months:
    description: Months quoted
  amount_cents:
    description: monthly_price_cents times term_months
---
SELECT
    line.line_id AS opportunity_line_key,
    line.opportunity_id AS opportunity_key,
    product.product_key,
    line.quantity,
    line.monthly_price_cents,
    line.term_months,
    line.amount_cents
FROM {{ ref('stg_sfdc_opportunity_line') }} AS line
INNER JOIN {{ ref('dim_product') }} AS product
    ON line.product_id = product.product_key
INNER JOIN {{ ref('fct_opportunity') }} AS opportunity
    ON line.opportunity_id = opportunity.opportunity_key
