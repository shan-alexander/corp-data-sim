---
description: One row per opportunity, with won, closed, and open flags derived from the stage.
grain: [opportunity_id]
unique_key: [opportunity_id]
tests:
  not_null: [opportunity_id, account_id, stage_number, amount_cents, created_date, close_date, owner_user_id, sourced_by_user_id, is_won, is_closed, is_open]
  unique: [opportunity_id]
  fail_on_error: true
columns:
  opportunity_id:
    description: Salesforce opportunity id
  account_id:
    description: Account the deal is with
  name:
    description: Deal name
  stage_name:
    description: Current stage label
  stage_number:
    description: 1 through 5 are open, 6 is Closed Won, 7 is Closed Lost
  opportunity_type:
    description: New, Renewal, or Upsell
  amount_cents:
    description: Sales amount in cents. On a renewal this is the greater of TCV and ARR
  probability_percent:
    description: Stage probability
  forecast_category:
    description: Pipeline, Best Case, Commit, Closed, or Omitted
  created_date:
    description: Day the deal entered its first stage
  close_date:
    description: Actual close date, or the expected close when the deal is still open
  owner_user_id:
    description: Salesforce user who owns the deal
  sourced_by_user_id:
    description: Salesforce user who sourced the deal
  partner_id:
    description: PRT- vendor id. Empty when the deal is direct
  partner_account_id:
    description: Salesforce account id of that partner
  lost_reason:
    description: Why a Closed Lost deal stopped
  is_won:
    description: True when stage_number is 6
  is_closed:
    description: True when stage_number is 6 or 7
  is_open:
    description: True when stage_number is 1 through 5
---
SELECT
    opportunity_id,
    account_id,
    name,
    stage_name,
    stage_number,
    opportunity_type,
    amount_cents,
    probability_percent,
    forecast_category,
    created_date,
    close_date,
    owner_user_id,
    sourced_by_user_id,
    partner_id,
    partner_account_id,
    lost_reason,
    stage_number = 6 AS is_won,
    stage_number >= 6 AS is_closed,
    stage_number < 6 AS is_open
FROM {{ ref('stg_sfdc_opportunity') }}
