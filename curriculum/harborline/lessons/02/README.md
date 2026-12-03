# Lesson 2: Products and opportunities

The brief lives in [context.md](context.md). That file is the middle pane in the Developer IDE. The six steps are pebbles. Each one is a task in this same rbt project: write the SQL, or start a file and apply a hint into a TODO line. The next pebble opens when the current file has no `-- TODO:` line left.

1. [Product](pebbles/01-product.md) — `dim_product`, fill the boolean cast
2. [Calendar](pebbles/02-calendar.md) — `dim_date`, fill the date series, write the columns
3. [Opportunity](pebbles/03-opportunity.md) — `tf_opportunity`, fill the stage flags
4. [As of the close](pebbles/04-as-of.md) — `fct_opportunity`, fill the as-of predicate
5. [Quoted lines](pebbles/05-lines.md) — `fct_opportunity_line`, write it
6. [Stage history](pebbles/06-stages.md) — `fct_opportunity_stage`, fill the window

Lesson 1 models are already in this project. Staging for product, opportunity, history, and line is given. Push publishes `hbl_lesson02_dev_mart`. The prod release publishes `hbl_lesson02_prod_mart`.

```text
corp-data-sim lesson reset 2
rbt run -p curriculum/harborline/lessons/02 --format parquet
```

Reset empties the lesson database and `runs/harborline/lessons/02`. The SQL in this directory stays. Restart Snowflake after the run. The finished models are in `curriculum/harborline/project`.

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
