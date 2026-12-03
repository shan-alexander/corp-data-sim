---
kind: context
lesson: 2
title: Products and opportunities
---
# Products and opportunities

Lesson 1 kept every version of an account. This lesson is why. An opportunity happened on a day. The fact keeps the account version that contained that day.

A contact sits on an account. An account has opportunities. A won opportunity quotes one product or a stack of them: Relay is on the deal, and Insight, Connect, a service, or another product is often on that same deal. Each product on the deal is one line, so the line table is larger than the opportunity table. An open deal and a lost deal carry an amount and no lines. Product is first in this lesson because those lines join it.

You are still in one rbt project, `curriculum/harborline/lessons/02`. It starts on `dev`. Push publishes `hbl_lesson02_dev_mart`. The prod release publishes `hbl_lesson02_prod_mart`. The bronze is still `hbl_analytics_prod_ingest`. The people and account models from lesson 1 are already in this project. Read them. Build on them. The next pebble opens when the current pebble passes. Snowflake is where you check the counts. The IDE does not score those queries.

## Pebbles

1. [Product](pebbles/01-product.md) — `dim_product`, one current row.
2. [Calendar](pebbles/02-calendar.md) — `dim_date`, generated in SQL.
3. [Opportunity](pebbles/03-opportunity.md) — `tf_opportunity`, won, closed, and open.
4. [As of the close](pebbles/04-as-of.md) — `fct_opportunity`, the version that contains `close_date`.
5. [Quoted lines](pebbles/05-lines.md) — `fct_opportunity_line`. You write this one.
6. [Stage history](pebbles/06-stages.md) — `fct_opportunity_stage`, the same window as account history.

## How a pebble asks you to work

**Write** means the TODO lines are yours. **Start** creates the file once. A second click opens the file you already have. **Fill** means one sharp edge has an **Apply** button. Apply replaces a `-- TODO:` line. If that line is already gone, the file stays as it is.

The lesson stays in the middle pane. The SQL stays on the right. Snowflake, at <http://127.0.0.1:8101>, is where you check the rows. Restart it after `rbt run`.

```text
corp-data-sim lesson reset 2
rbt run -p curriculum/harborline/lessons/02 --format parquet
```

Reset empties `hbl_lesson02_dev_mart`, `hbl_lesson02_prod_mart`, and `runs/harborline/lessons/02`. The SQL in this project stays. The feature branch for this lesson resets too.

Counts below are the full Harborline company, seed 7, 48 months. The finished models an instructor can read are in `curriculum/harborline/project`.

Related: [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]] [[curriculum/harborline/lessons/02/pebbles/01-product]] [[curriculum/harborline/lessons/02/pebbles/04-as-of]]
