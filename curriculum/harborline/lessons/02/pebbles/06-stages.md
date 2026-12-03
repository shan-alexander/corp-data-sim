---
pebble: 6
title: Stage history
model: fct_opportunity_stage
layer: mart
task: fill
---
# Stage history

One row each time a deal entered a stage. The extract has `entered_date` and no exit. `exited_date` is the next `entered_date` for that opportunity. `is_current_stage` is true when the exit is null.

This is the same window as `tf_account`. Order by `entered_date` and then `stage_number`, so two stages on one day still leave a single current row.

<details>
<summary>Hint</summary>

`LEAD(history.entered_date) OVER (PARTITION BY history.opportunity_id ORDER BY history.entered_date, history.stage_number) AS next_entered`. Apply inserts that window at `-- TODO: lead`.

</details>

The first history row is on or after the account's first version. A deal that closed on the 15th of the month it was created does not have a stage before the 1st.

`stage_key` is `history_id`. `opportunity_key` is `opportunity_id`. Join `fct_opportunity` so a history row without a deal fails the build.

`not_null` on `stage_key`, `opportunity_key`, `stage_name`, `stage_number`, `entered_date`, and `is_current_stage`. `unique` on `stage_key`.

## Done when

465366 stage rows. Every opportunity has one current stage.

Open deals were created from 2026-10-01 through 2026-12-01. Their history stops on or before 2026-12-31. The expected close is later. The current stage on that last row is the pipeline you forecast.

Weighted pipeline is `amount_cents * probability_percent / 100` where `is_open`, in integer cents. Group it by `forecast_category` in Snowflake when the fact is up.

An account whose name is `DELETED` can still have that old name inside `opportunity.name`. The erasure covered the account and the contact. The opportunity was already written.

```sql skeleton
---
description: One row per stage an opportunity entered.
grain: [stage_key]
unique_key: [stage_key]
tests:
  not_null: [stage_key, opportunity_key, stage_name, stage_number, entered_date, is_current_stage]
  unique: [stage_key]
  fail_on_error: true
---
SELECT
    history_id AS stage_key,
    opportunity_id AS opportunity_key,
    stage_name,
    stage_number,
    entered_date,
    next_entered AS exited_date,
    next_entered IS NULL AS is_current_stage
FROM (
    SELECT
        history.history_id,
        history.opportunity_id,
        history.stage_name,
        history.stage_number,
        history.entered_date,
        -- TODO: lead
    FROM {{ ref('stg_sfdc_opportunity_history') }} AS history
    INNER JOIN {{ ref('fct_opportunity') }} AS opportunity
        ON history.opportunity_id = opportunity.opportunity_key
) AS staged
```

```sql helper lead
        LEAD(history.entered_date) OVER (
            PARTITION BY history.opportunity_id
            ORDER BY history.entered_date, history.stage_number
        ) AS next_entered
```

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0011-accounts-keep-history]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
