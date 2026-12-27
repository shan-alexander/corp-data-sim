---
kind: context
lesson: 3
title: Subscriptions, ARR, and ASC 606
---
# Subscriptions, ARR, and ASC 606

Lesson 2 booked a deal. This lesson is what that deal becomes after it is won. A subscription is one product serving one account for a term. ARR is the monthly price times 12. It is a rate. ASC 606 revenue is the month the service is delivered. An annual prepay invoice is not that month.

You are still in one rbt project, `curriculum/harborline/lessons/03`. It starts on `dev`. Push publishes `hbl_lesson03_dev_mart`. The prod release publishes `hbl_lesson03_prod_mart`. The bronze is still `hbl_analytics_prod_ingest`. The people, accounts, products, calendar, and opportunities from the first two lessons are already in this project. Read them. The next pebble opens when the current pebble passes. Snowflake is where you check the counts. The IDE does not score those queries.

## Pebbles

1. [Subscription](pebbles/01-subscription.md) — `dim_subscription`, one row, ARR as a rate.
2. [ARR bridge](pebbles/02-arr.md) — `fct_arr_month`, new, expansion, contraction, and churn.
3. [ASC 606](pebbles/03-asc-606.md) — `fct_revenue_month`, recognition against deferred revenue.

## How a pebble asks you to work

**Write** means the TODO lines are yours. **Start** creates the file once. A second click opens the file you already have. **Fill** means one sharp edge has an **Apply** button. Apply replaces a `-- TODO:` line. If that line is already gone, the file stays as it is.

The lesson stays in the middle pane. The SQL stays on the right. Snowflake, at <http://127.0.0.1:8101>, is where you check the rows. Restart it after `rbt run`.

```text
corp-data-sim lesson reset 3
rbt run -p curriculum/harborline/lessons/03 --format parquet
```

Reset empties `hbl_lesson03_dev_mart`, `hbl_lesson03_prod_mart`, and `runs/harborline/lessons/03`. The SQL in this project stays. The feature branch for this lesson resets too.

Counts below are the full Harborline company, seed 7, 48 months. The finished models an instructor can read are in `curriculum/harborline/project`.

Related: [[docs/adr/0018-subscriptions-arr-and-asc-606]] [[docs/adr/0008-harborline-source-model]] [[docs/adr/0012-opportunities-quote-products]] [[curriculum/harborline/lessons/03/pebbles/01-subscription]] [[curriculum/harborline/lessons/03/pebbles/02-arr]] [[curriculum/harborline/lessons/03/pebbles/03-asc-606]]
