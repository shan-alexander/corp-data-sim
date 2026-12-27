---
description: One row per opportunity. The account is the version that was true on close_date. Open deals use the expected close, so they land on the prospect version.
grain: [opportunity_key]
unique_key: [opportunity_key]
tests:
  not_null: [opportunity_key, account_key, account_type, account_valid_from, close_date, close_date_key, owner_user_key, sourced_by_user_key, is_won, is_closed, is_open]
  unique: [opportunity_key]
  fail_on_error: true
columns:
  opportunity_key:
    description: Salesforce opportunity id
  account_key:
    description: Account. Repeats on dim_account once per version. This fact picked one
  account_type:
    description: Account type on the matched version. A win on its close date is customer. An open deal is prospect
  account_valid_from:
    description: is_valid_from of the matched account version
  opportunity_type:
    description: New, Renewal, or Upsell
  stage_name:
    description: Current stage label
  stage_number:
    description: 1 through 7
  forecast_category:
    description: Pipeline, Best Case, Commit, Closed, or Omitted
  probability_percent:
    description: Stage probability
  amount_cents:
    description: Sales amount in cents
  created_date:
    description: Day the deal entered its first stage
  close_date:
    description: Actual or expected close, ISO text
  close_date_key:
    description: Same day on dim_date
  is_won:
    description: True when the stage is Closed Won
  is_closed:
    description: True when the stage is Closed Won or Closed Lost
  is_open:
    description: True when the stage is still 1 through 5
  owner_user_key:
    description: User who owns the deal. May be deactivated
  sourced_by_user_key:
    description: User who sourced the deal. A new logo can point at a former SDR
  partner_account_key:
    description: Partner account version that was true on close_date. Empty when the deal is direct
  partner_id:
    description: PRT- vendor id for the referral-fee bill. Empty when the deal is direct
  lost_reason:
    description: Why a Closed Lost deal stopped
---
SELECT
    opp.opportunity_id AS opportunity_key,
    account.account_key,
    account.account_type,
    account.is_valid_from AS account_valid_from,
    opp.opportunity_type,
    opp.stage_name,
    opp.stage_number,
    opp.forecast_category,
    opp.probability_percent,
    opp.amount_cents,
    opp.created_date,
    opp.close_date,
    close_day.date_key AS close_date_key,
    opp.is_won,
    opp.is_closed,
    opp.is_open,
    owner.user_key AS owner_user_key,
    sourced.user_key AS sourced_by_user_key,
    partner.account_key AS partner_account_key,
    opp.partner_id,
    opp.lost_reason
FROM {{ ref('tf_opportunity') }} AS opp
INNER JOIN {{ ref('dim_account') }} AS account
    ON opp.account_id = account.account_key
    AND account.is_valid_from <= opp.close_date
    AND (
        account.is_valid_to IS NULL
        OR opp.close_date < account.is_valid_to
    )
INNER JOIN {{ ref('dim_date') }} AS close_day
    ON opp.close_date = close_day.date_key
LEFT JOIN {{ ref('dim_user') }} AS owner
    ON opp.owner_user_id = owner.user_key
LEFT JOIN {{ ref('dim_user') }} AS sourced
    ON opp.sourced_by_user_id = sourced.user_key
LEFT JOIN {{ ref('dim_account') }} AS partner
    ON opp.partner_account_id = partner.account_key
    AND partner.is_valid_from <= opp.close_date
    AND (
        partner.is_valid_to IS NULL
        OR opp.close_date < partner.is_valid_to
    )
