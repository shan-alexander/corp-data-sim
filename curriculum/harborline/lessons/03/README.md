# Lesson 3: Subscriptions, ARR, and ASC 606

The brief lives in [context.md](context.md). That file is the middle pane in the Developer IDE. The three steps are pebbles. Each one is a task in this same rbt project: start a file and apply a hint into a TODO line. The next pebble opens when the current file has no `-- TODO:` line left.

1. [Subscription](pebbles/01-subscription.md) — `dim_subscription`, fill the ARR rate and the prepaid flag
2. [ARR bridge](pebbles/02-arr.md) — `fct_arr_month`, fill new, expansion, contraction, and churn
3. [ASC 606](pebbles/03-asc-606.md) — `fct_revenue_month`, fill the account classification

Lessons 1 and 2 are already in this project. Staging for subscription, contract, the chart of accounts, and the journal is given. Push publishes `hbl_lesson03_dev_mart`. The prod release publishes `hbl_lesson03_prod_mart`.

```text
corp-data-sim lesson reset 3
rbt run -p curriculum/harborline/lessons/03 --format parquet
```

Reset empties the lesson database and `runs/harborline/lessons/03`. The SQL in this directory stays. Restart Snowflake after the run. The finished models are in `curriculum/harborline/project`.

Related: [[curriculum/harborline/lessons/03/context]] [[docs/adr/0018-subscriptions-arr-and-asc-606]] [[docs/adr/0013-developer-ide]]
