---
pebble: 3
title: Opportunity
model: tf_opportunity
layer: transform
task: fill
opens: models/staging/stg_sfdc_opportunity.sql
---
# Opportunity

One row per deal. Keep every source column. Add three flags from `stage_number`.

- `is_won` is stage 6, Closed Won.
- `is_closed` is stage 6 or 7.
- `is_open` is stages 1 through 5.

`probability_percent` and `forecast_category` are already on the extract. Pipeline, Best Case, Commit, Closed, and Omitted follow the stage. Pass them through.

<details>
<summary>Hint</summary>

`stage_number = 6 AS is_won`, `stage_number >= 6 AS is_closed`, and `stage_number < 6 AS is_open`. Apply inserts those three lines at `-- TODO: flags`.

</details>

`close_date` on an open deal is the expected close, in the first quarter of 2027. On a closed deal it is the day it closed. `created_date` is the first history date.

`not_null` on `opportunity_id`, `account_id`, `stage_number`, `amount_cents`, `created_date`, `close_date`, `owner_user_id`, `sourced_by_user_id`, and the three flags. `unique` on `opportunity_id`.

## Done when

```sql
SELECT is_open, is_won, COUNT(*) AS deals
FROM hbl_lesson02_dev_mart.transform.tf_opportunity
GROUP BY is_open, is_won;
```

The full company has 87133 deals: 49780 won, 36406 lost, 947 open. Every open deal has `is_closed` false. Every won deal has `is_closed` true.

```sql skeleton
---
description: One row per opportunity, with won, closed, and open flags.
grain: [opportunity_id]
unique_key: [opportunity_id]
tests:
  not_null: [opportunity_id, account_id, stage_number, amount_cents, created_date, close_date, owner_user_id, sourced_by_user_id, is_won, is_closed, is_open]
  unique: [opportunity_id]
  fail_on_error: true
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
    -- TODO: flags
FROM {{ ref('stg_sfdc_opportunity') }}
```

```sql helper flags
    stage_number = 6 AS is_won,
    stage_number >= 6 AS is_closed,
    stage_number < 6 AS is_open
```

Next: [As of the close](04-as-of.md).

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
