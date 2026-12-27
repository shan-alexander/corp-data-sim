---
pebble: 1
title: Subscription
model: dim_subscription
layer: mart
task: fill
opens: models/staging/stg_sfdc_subscription.sql
---
# Subscription

A subscription is one product on one contract, for a term. `start_date` is the first day of service. `end_date` is the first day it is no longer in service. Quantity is 1. ARR is `monthly_price_cents * quantity * 12`. That is a rate. It is not the booking, and it is not revenue.

The contract says how Harborline bills. `Annual Prepay` invoices the term up front. `Monthly` invoices the service month. A service product on an annual contract is still billed in its own short term, so `is_prepaid` is annual prepay and not a service. `dim_product.is_service` is already a boolean.

`account_key` is the Salesforce account id. Subscriptions start as early as 2020-02-01, before the account history in lesson 1. The version that contains `start_date` is the same predicate lesson 2 used on `close_date`. Leave that join for a query. This dimension stays one row per subscription.

`not_null` on `subscription_key`, `contract_key`, `account_key`, `product_key`, `quantity`, `monthly_price_cents`, `arr_cents`, `start_date`, `end_date`, `status`, `billing_frequency`, `is_prepaid`, and `term_months`. `unique` on `subscription_key`.

Start the file, apply the ARR lines, and read the lines that landed before you run.

<details>
<summary>Hint</summary>

ARR is the monthly price times quantity times 12. Prepaid is the contract frequency `Annual Prepay` and `NOT product.is_service`. Apply inserts both at `-- TODO: arr`.

</details>

## Done when

```sql
SELECT COUNT(*) AS subscriptions
FROM hbl_lesson03_dev_mart.mart.dim_subscription;
```

146631 subscriptions.

```sql
SELECT
    COUNT(*) AS active_subscriptions,
    SUM(arr_cents) AS arr_cents
FROM hbl_lesson03_dev_mart.mart.dim_subscription
WHERE start_date <= '2026-12-01'
    AND end_date > '2026-12-01';
```

43266 subscriptions are in force on 2026-12-01. Their ARR is 19370388000 cents.

Booked ARR is a different number. In Snowflake:

```sql
SELECT SUM(arr_cents) AS booked_arr_cents
FROM hbl_analytics_prod_ingest.sfdc.booking;
```

55056852000 cents were booked across the window. That sum counts each new logo, renewal, and upsell when the deal closed. It is not the ARR still in force.

```sql skeleton
---
description: One row per subscription. ARR is the monthly price times quantity times 12.
grain: [subscription_key]
unique_key: [subscription_key]
tests:
  not_null: [subscription_key, contract_key, account_key, product_key, quantity, monthly_price_cents, arr_cents, start_date, end_date, status, billing_frequency, is_prepaid, term_months]
  unique: [subscription_key]
  fail_on_error: true
---
SELECT
    subscription.subscription_id AS subscription_key,
    subscription.contract_id AS contract_key,
    subscription.account_id AS account_key,
    product.product_key,
    product.is_service,
    subscription.quantity,
    subscription.monthly_price_cents,
    -- TODO: arr
    subscription.start_date,
    subscription.end_date,
    subscription.created_date,
    subscription.status,
    subscription.predecessor_subscription_id AS predecessor_subscription_key,
    contract.billing_frequency,
    contract.term_months
FROM {{ ref('stg_sfdc_subscription') }} AS subscription
INNER JOIN {{ ref('stg_sfdc_contract') }} AS contract
    ON subscription.contract_id = contract.contract_id
INNER JOIN {{ ref('dim_product') }} AS product
    ON subscription.product_id = product.product_key
```

```sql helper arr
    subscription.monthly_price_cents * subscription.quantity * 12 AS arr_cents,
    contract.billing_frequency = 'Annual Prepay'
        AND NOT product.is_service AS is_prepaid,
```

Next: [ARR bridge](02-arr.md).

Related: [[curriculum/harborline/lessons/03/context]] [[docs/adr/0018-subscriptions-arr-and-asc-606]] [[docs/adr/0012-opportunities-quote-products]]
