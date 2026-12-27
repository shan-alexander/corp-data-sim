---
pebble: 2
title: ARR bridge
model: fct_arr_month
layer: mart
task: fill
opens: models/marts/dim_subscription.sql
---
# ARR bridge

In-force ARR on the first of a month is the sum of `arr_cents` for subscriptions with `start_date` on or before that day and `end_date` after it. December 2022 is in the spine so January 2023 has a beginning. The fact itself starts in 2023-01, which is the first month Harborline keeps books in this run.

An account that churns has no active subscription, so a sum of active rows would drop the month. The spine keeps every month from the account's first active month through 2026-12, and a missing month is zero. The churn row is the month ending ARR becomes zero. Later zeros are dropped.

The bridge on one row is:

`beginning + new + expansion - contraction - churn = ending`

New is the ending ARR when the month began at zero. Expansion is an increase that started above zero. Contraction is a decrease that stays above zero. Churn is the beginning ARR when the month ends at zero. A flat renewal has a beginning equal to the ending, and every movement column is zero.

`not_null` on `account_key`, `month_key`, and the six ARR columns. `unique` on `account_key` and `month_key`.

The spine and the lag are in the skeleton. Apply fills the four movement columns.

<details>
<summary>Hint</summary>

New is ending ARR when beginning is zero and ending is positive. Expansion is ending minus beginning when both are positive and ending is larger. Contraction is beginning minus ending when ending is still positive and smaller. Churn is beginning when ending is zero. Apply inserts them at `-- TODO: bridge`.

</details>

## Done when

```sql
SELECT
    COUNT(*) AS bridge_rows,
    SUM(CASE
        WHEN beginning_arr_cents + new_arr_cents + expansion_arr_cents
            - contraction_arr_cents - churn_arr_cents = ending_arr_cents
        THEN 1
        ELSE 0
    END) AS identity_holds
FROM hbl_lesson03_dev_mart.mart.fct_arr_month;
```

512352 rows. The identity holds on every row.

```sql
SELECT
    SUM(new_arr_cents) AS new_arr_cents,
    SUM(expansion_arr_cents) AS expansion_arr_cents,
    SUM(contraction_arr_cents) AS contraction_arr_cents,
    SUM(churn_arr_cents) AS churn_arr_cents
FROM hbl_lesson03_dev_mart.mart.fct_arr_month;
```

New 27408444000. Expansion 1216356000. Contraction 8086992000. Churn 8854308000.

```sql
SELECT
    SUM(CASE WHEN month_key = '2023-01-01' THEN beginning_arr_cents ELSE 0 END) AS beginning_2023_01,
    SUM(CASE WHEN month_key = '2026-12-01' THEN ending_arr_cents ELSE 0 END) AS ending_2026_12
FROM hbl_lesson03_dev_mart.mart.fct_arr_month;
```

January 2023 begins at 7686888000. December 2026 ends at 19370388000. Beginning plus new plus expansion, minus contraction, minus churn, is that ending.

```sql skeleton
---
description: One row per account per month where ARR was in force or churned to zero.
grain: [account_key, month_key]
unique_key: [account_key, month_key]
tests:
  not_null: [account_key, month_key, beginning_arr_cents, ending_arr_cents, new_arr_cents, expansion_arr_cents, contraction_arr_cents, churn_arr_cents]
  unique: [account_key, month_key]
  fail_on_error: true
---
WITH months AS (
    SELECT date_key AS month_start
    FROM {{ ref('dim_date') }}
    WHERE day = 1
        AND date_key >= '2022-12-01'
        AND date_key <= '2026-12-01'
),
ending AS (
    SELECT
        subscription.account_key,
        months.month_start,
        SUM(subscription.arr_cents) AS ending_arr_cents
    FROM {{ ref('dim_subscription') }} AS subscription
    INNER JOIN months
        ON months.month_start >= subscription.start_date
        AND months.month_start < subscription.end_date
    GROUP BY
        subscription.account_key,
        months.month_start
),
first_month AS (
    SELECT
        account_key,
        MIN(month_start) AS first_month
    FROM ending
    GROUP BY account_key
),
spine AS (
    SELECT
        first_month.account_key,
        months.month_start
    FROM first_month
    INNER JOIN months
        ON months.month_start >= first_month.first_month
        AND months.month_start <= '2026-12-01'
),
filled AS (
    SELECT
        spine.account_key,
        spine.month_start,
        COALESCE(ending.ending_arr_cents, 0) AS ending_arr_cents
    FROM spine
    LEFT JOIN ending
        ON ending.account_key = spine.account_key
        AND ending.month_start = spine.month_start
),
bridged AS (
    SELECT
        account_key,
        month_start,
        COALESCE(
            LAG(ending_arr_cents) OVER (
                PARTITION BY account_key
                ORDER BY month_start
            ),
            0
        ) AS beginning_arr_cents,
        ending_arr_cents
    FROM filled
)
SELECT
    account_key,
    month_start AS month_key,
    beginning_arr_cents,
    ending_arr_cents,
    -- TODO: bridge
FROM bridged
WHERE month_start >= '2023-01-01'
    AND (beginning_arr_cents > 0 OR ending_arr_cents > 0)
```

```sql helper bridge
    CASE
        WHEN beginning_arr_cents = 0 AND ending_arr_cents > 0 THEN ending_arr_cents
        ELSE 0
    END AS new_arr_cents,
    CASE
        WHEN beginning_arr_cents > 0 AND ending_arr_cents > beginning_arr_cents
            THEN ending_arr_cents - beginning_arr_cents
        ELSE 0
    END AS expansion_arr_cents,
    CASE
        WHEN ending_arr_cents > 0 AND beginning_arr_cents > ending_arr_cents
            THEN beginning_arr_cents - ending_arr_cents
        ELSE 0
    END AS contraction_arr_cents,
    CASE
        WHEN beginning_arr_cents > 0 AND ending_arr_cents = 0 THEN beginning_arr_cents
        ELSE 0
    END AS churn_arr_cents
```

Next: [ASC 606](03-asc-606.md).

Related: [[curriculum/harborline/lessons/03/context]] [[docs/adr/0018-subscriptions-arr-and-asc-606]]
