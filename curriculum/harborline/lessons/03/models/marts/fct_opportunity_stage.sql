---
description: One row per stage an opportunity entered. exited_date is the next entered_date. The current stage has a null exit.
grain: [stage_key]
unique_key: [stage_key]
tests:
  not_null: [stage_key, opportunity_key, stage_name, stage_number, entered_date, is_current_stage]
  unique: [stage_key]
  fail_on_error: true
columns:
  stage_key:
    description: Salesforce stage-history id
  opportunity_key:
    description: Opportunity that moved
  stage_name:
    description: Stage label
  stage_number:
    description: 1 through 7
  entered_date:
    description: Day the deal entered this stage
  exited_date:
    description: Day the deal entered the next stage. Null on the current stage
  is_current_stage:
    description: True when exited_date is null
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
        LEAD(history.entered_date) OVER (
            PARTITION BY history.opportunity_id
            ORDER BY history.entered_date, history.stage_number
        ) AS next_entered
    FROM {{ ref('stg_sfdc_opportunity_history') }} AS history
    INNER JOIN {{ ref('fct_opportunity') }} AS opportunity
        ON history.opportunity_id = opportunity.opportunity_key
) AS staged
