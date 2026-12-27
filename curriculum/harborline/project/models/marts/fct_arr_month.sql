---
description: One row per account per month from 2023-01 through 2026-12 where ARR moved or was still in force. Ending ARR is the sum of subscription ARR active on the first of the month. A churned account keeps the month its ARR became zero.
grain: [account_key, month_key]
unique_key: [account_key, month_key]
tests:
  not_null: [account_key, month_key, beginning_arr_cents, ending_arr_cents, new_arr_cents, expansion_arr_cents, contraction_arr_cents, churn_arr_cents]
  unique: [account_key, month_key]
  fail_on_error: true
columns:
  account_key:
    description: Salesforce account id
  month_key:
    description: First day of the month, ISO text
  beginning_arr_cents:
    description: Ending ARR of the prior month. January 2023 begins with December 2022
  ending_arr_cents:
    description: In-force ARR on the first of this month
  new_arr_cents:
    description: Ending ARR when the account began the month at zero
  expansion_arr_cents:
    description: Increase when the account already had ARR
  contraction_arr_cents:
    description: Decrease that leaves ARR above zero
  churn_arr_cents:
    description: Beginning ARR when the account ends the month at zero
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
FROM bridged
WHERE month_start >= '2023-01-01'
    AND (beginning_arr_cents > 0 OR ending_arr_cents > 0)
