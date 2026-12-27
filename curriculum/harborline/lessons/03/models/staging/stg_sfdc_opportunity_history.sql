---
description: One row each time an opportunity entered a stage. entered_date is that day. The extract has no exit date.
source_format: parquet
scan_path: "$bronze/salesforce/opportunity_history.parquet"
source_name: sfdc
source_table: opportunity_history
grain: [history_id]
unique_key: [history_id]
tests:
  not_null: [history_id, opportunity_id, stage_name, stage_number, entered_date]
  unique: [history_id]
  fail_on_error: true
columns:
  history_id:
    description: Salesforce stage-history id
  opportunity_id:
    description: Opportunity that moved
  stage_name:
    description: Stage label entered on this row
  stage_number:
    description: 1 through 7
  entered_date:
    description: Day the deal entered this stage. On or after the account's first version
---
SELECT
    history_id,
    opportunity_id,
    stage_name,
    stage_number,
    entered_date
FROM {{ source('sfdc', 'opportunity_history') }}
