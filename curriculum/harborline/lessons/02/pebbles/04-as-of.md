---
pebble: 4
title: As of the close
model: fct_opportunity
layer: mart
task: fill
---
# As of the close

`dim_account` has many rows per account. This fact keeps one: the version that contains `close_date`.

- `is_valid_from` is on or before `close_date`
- `is_valid_to` is null, or `close_date` is before `is_valid_to`

The second comparison is strict. A version that ends on the close date does not contain it. The version that starts that day does. A funnel logo is a prospect on the 1st and a customer on the 15th. The winning opportunity closes on the 15th, so the fact shows `customer`.

An open deal's `close_date` is the expected close. The account is still a prospect. A Closed Lost deal in the month the account was created matches the prospect version too, because that account never became a customer.

Use the same predicate for the partner account. A direct deal has an empty `partner_account_id` and an empty `partner_id`. The partner join is a left join. Two `-- TODO: as-of` lines share one Apply button. Each click fills the first marker that is still there.

<details>
<summary>Hint</summary>

`account.is_valid_from <= opp.close_date` and (`account.is_valid_to` is null or `opp.close_date < account.is_valid_to`). The partner predicate is that same comparison on the `partner` alias.

</details>

`close_date_key` joins `dim_date` on `close_date = date_key`. `owner_user_key` and `sourced_by_user_key` are two left joins to `dim_user`. A new logo can still point at an SDR who has left. The user row is there. `not_null` on both keys fails the build when a deal has no user.

`unique` is `opportunity_key` alone. If that test fails, the predicate matched two versions.

Carry `account_type` and `account_valid_from` so you can see which version matched.

## Done when

87133 rows, the same count as `tf_opportunity`.

```sql
SELECT account_type, opportunity_type, is_won, COUNT(*) AS deals
FROM hbl_lesson02_dev_mart.mart.fct_opportunity
GROUP BY account_type, opportunity_type, is_won;
```

Every won New, Renewal, and Upsell is `customer`. Every open New and every lost New is `prospect`. Won New logos are 15602. Opening customers from 2022-06-15 have contracts and no originating opportunity, so won New is lower than the 22102 customers.

```sql skeleton
---
description: One row per opportunity. The account is the version true on close_date.
grain: [opportunity_key]
unique_key: [opportunity_key]
tests:
  not_null: [opportunity_key, account_key, account_type, account_valid_from, close_date, close_date_key, owner_user_key, sourced_by_user_key, is_won, is_closed, is_open]
  unique: [opportunity_key]
  fail_on_error: true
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
    -- TODO: as-of
INNER JOIN {{ ref('dim_date') }} AS close_day
    ON opp.close_date = close_day.date_key
LEFT JOIN {{ ref('dim_user') }} AS owner
    ON opp.owner_user_id = owner.user_key
LEFT JOIN {{ ref('dim_user') }} AS sourced
    ON opp.sourced_by_user_id = sourced.user_key
LEFT JOIN {{ ref('dim_account') }} AS partner
    ON opp.partner_account_id = partner.account_key
    -- TODO: as-of
```

```sql helper as-of
    AND account.is_valid_from <= opp.close_date
    AND (
        account.is_valid_to IS NULL
        OR opp.close_date < account.is_valid_to
    )
```

Apply fills the first `-- TODO: as-of` with the `account.` alias. Apply again writes that same `account.` wording onto the partner join. Change the second predicate to `partner.` before you run, or type the partner predicate and delete the marker.

Next: [Quoted lines](05-lines.md).

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0011-accounts-keep-history]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
