---
description: Quoted products on a Closed Won opportunity. Lost and open deals have no lines. Line amounts sum to TCV.
source_format: parquet
scan_path: "$bronze/salesforce/opportunity_line.parquet"
source_name: sfdc
source_table: opportunity_line
grain: [line_id]
unique_key: [line_id]
tests:
  not_null: [line_id, opportunity_id, product_id, quantity, monthly_price_cents, term_months, amount_cents]
  unique: [line_id]
  fail_on_error: true
columns:
  line_id:
    description: Salesforce opportunity line id
  opportunity_id:
    description: Closed Won opportunity
  product_id:
    description: Salesforce product id
  quantity:
    description: Units quoted. Harborline quotes quantity 1
  monthly_price_cents:
    description: Monthly price in cents
  term_months:
    description: Months this line is quoted for. Services are short. A renewal uses the contract term
  amount_cents:
    description: monthly_price_cents times term_months. The sum of lines on a deal is its TCV
---
SELECT
    line_id,
    opportunity_id,
    product_id,
    quantity,
    monthly_price_cents,
    term_months,
    amount_cents
FROM {{ source('sfdc', 'opportunity_line') }}
