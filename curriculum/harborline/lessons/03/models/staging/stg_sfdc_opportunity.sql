---
description: Salesforce opportunities. One row per deal, open or closed. amount_cents is the sales number, which can differ from the quoted lines.
source_format: parquet
scan_path: "$bronze/salesforce/opportunity.parquet"
source_name: sfdc
source_table: opportunity
grain: [opportunity_id]
unique_key: [opportunity_id]
tests:
  not_null: [opportunity_id, account_id, stage_name, stage_number, opportunity_type, amount_cents, probability_percent, forecast_category, created_date, close_date, owner_user_id, sourced_by_user_id]
  unique: [opportunity_id]
  fail_on_error: true
columns:
  opportunity_id:
    description: Salesforce opportunity id
  account_id:
    description: Account the deal is with
  name:
    description: Deal name. May still contain a company name after that account was overwritten with DELETED
  stage_name:
    description: Current stage label
  stage_number:
    description: 1 through 5 are open, 6 is Closed Won, 7 is Closed Lost
  opportunity_type:
    description: New, Renewal, or Upsell
  amount_cents:
    description: Sales amount in cents. On a renewal this is the greater of TCV and ARR
  probability_percent:
    description: Stage probability. 10, 20, 40, 60, 80, 100, or 0
  forecast_category:
    description: Pipeline, Best Case, Commit, Closed, or Omitted
  created_date:
    description: Day the deal entered its first stage
  close_date:
    description: Actual close date, or the expected close when the deal is still open
  owner_user_id:
    description: Salesforce user who owns the deal
  sourced_by_user_id:
    description: Salesforce user who sourced the deal. On a new logo this can be a deactivated SDR
  partner_id:
    description: PRT- vendor id used for referral-fee bills. Empty when the deal is direct
  partner_account_id:
    description: Salesforce account id of that partner. Empty when partner_id is empty
  lost_reason:
    description: Why a Closed Lost deal stopped. Empty on an open deal and on a win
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
    lost_reason
FROM {{ source('sfdc', 'opportunity') }}
