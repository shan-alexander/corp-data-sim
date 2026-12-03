---
pebble: 5
title: Quoted lines
model: fct_opportunity_line
layer: mart
task: write
---
# Quoted lines

This pebble is yours to write. Start gives you the grain and an empty select. There is no Apply button.

One row per quoted product. Lines exist on Closed Won deals. An open deal and a Closed Lost deal have an amount and no products, because that amount is a guess. `product_key` comes from `dim_product`. The extract already stores `amount_cents` as the monthly price times the term. Pass it through.

`not_null` on `opportunity_line_key`, `opportunity_key`, `product_key`, `quantity`, `monthly_price_cents`, `term_months`, and `amount_cents`. `unique` on `opportunity_line_key`.

Join the line to `dim_product` and to `fct_opportunity`. Inner joins. A line with no product or no deal should fail the build.

<details>
<summary>Hint</summary>

`line.line_id` is `opportunity_line_key`. `line.opportunity_id` is `opportunity_key`. Take `product.product_key` from `dim_product` on `line.product_id = product.product_key`. Pass through `quantity`, `monthly_price_cents`, `term_months`, and `amount_cents`. Inner join `fct_opportunity` on `line.opportunity_id = opportunity.opportunity_key`.

</details>

## Done when

128385 lines.

```sql
SELECT
    opportunity.opportunity_type,
    COUNT(*) AS deals,
    SUM(CASE
        WHEN lines.tcv = opportunity.amount_cents THEN 1
        ELSE 0
    END) AS header_matches_lines,
    SUM(CASE
        WHEN opportunity.amount_cents > lines.tcv THEN 1
        ELSE 0
    END) AS header_above_lines
FROM hbl_lesson02_dev_mart.mart.fct_opportunity AS opportunity
INNER JOIN (
    SELECT opportunity_key, SUM(amount_cents) AS tcv
    FROM hbl_lesson02_dev_mart.mart.fct_opportunity_line
    GROUP BY opportunity_key
) AS lines
    ON lines.opportunity_key = opportunity.opportunity_key
WHERE opportunity.is_won
GROUP BY opportunity.opportunity_type;
```

New and Upsell match: 15602 and 6141. Renewal has 28037 wins, 25686 headers equal to the line sum, and 2351 headers above it. Those 2351 are terms under twelve months. The header is the greater of TCV and ARR. Leave it. Bookings, later, store TCV and ARR as two numbers.

A lost deal and an open deal contribute no lines.

```sql skeleton
---
description: One row per quoted product on a Closed Won deal.
grain: [opportunity_line_key]
unique_key: [opportunity_line_key]
tests:
  not_null: [opportunity_line_key, opportunity_key, product_key, quantity, monthly_price_cents, term_months, amount_cents]
  unique: [opportunity_line_key]
  fail_on_error: true
---
SELECT
    -- TODO: columns
FROM {{ ref('stg_sfdc_opportunity_line') }} AS line
-- TODO: joins
```

Next: [Stage history](06-stages.md).

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
