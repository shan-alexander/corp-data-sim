---
pebble: 4
title: Account history
model: tf_account
layer: transform
task: fill
---
# Account history

Salesforce stored every version of an account as its own row. `created_date` is the day that version became true. A funnel logo is a prospect on the 1st and a customer on the 15th. Churn adds another row. A CAM change would add another row too. In this company the people who have left are former SDRs, so the CAM on a customer's versions stays the same until churn.

`tf_account` turns those rows into a validity range. Lesson 2's opportunity joins the version that contains a close date. A version you drop here is a deal that will land on the wrong account type.

The people models stay. This pebble does not join them yet.

## Add this model

`models/transforms/tf_account.sql`

One row per source version. Grain is `account_id` plus `is_valid_from`. Read `stg_sfdc_account` and keep every source column.

- `is_valid_from` is `created_date`.
- `is_valid_to` is the next version's `created_date` for the same `account_id`. The current row's `is_valid_to` is null.
- `is_active_row` is true when `is_valid_to` is null.

The next date is `LEAD(created_date) OVER (PARTITION BY account_id ORDER BY created_date)`.

`account_type` on a version is `prospect`, `customer`, `churned_customer`, or `partner`. Pass it through. A customer version and a churned version carry `netsuite_customer_id`. A partner version carries `netsuite_vendor_id`. A prospect version carries neither. `cam_user_id` is empty on a prospect and on a partner. A churned customer still points at the last CAM.

In the model YAML, `unique` lists `account_id` and `is_valid_from` together. A list of two columns is one composite key.

Declare `not_null` on `account_id`, `name`, `account_type`, `primary_contact_id`, `is_valid_from`, and `is_active_row`.

## Done when

```sql
SELECT COUNT(*) AS versions
FROM hbl_lesson01_dev_mart.transform.tf_account;
```

The full company has 289444 versions. That count matches `stg_sfdc_account`. The window adds columns. It does not add or drop rows.

```sql
SELECT COUNT(*) AS accounts
FROM hbl_lesson01_dev_mart.transform.tf_account
WHERE is_active_row;
```

266740 current rows. That equals the number of distinct `account_id` values. Each account has one current row, and that row is the one with a null `is_valid_to`.

<details>
<summary>Hint</summary>

Keep every source column in an inner query and compute `LEAD(created_date) OVER (PARTITION BY account_id ORDER BY created_date) AS next_created`. The outer query selects `created_date AS is_valid_from`, `next_created AS is_valid_to`, and `next_created IS NULL AS is_active_row`.

`unique` with both `account_id` and `is_valid_from` is one key, the grain of the version.

</details>

Next: [The account](05-account.md).

```sql skeleton
---
description: Account versions with validity derived from created_date.
grain: [account_id, is_valid_from]
unique_key: [account_id, is_valid_from]
tests:
  not_null: [account_id, name, account_type, primary_contact_id, is_valid_from, is_active_row]
  unique: [account_id, is_valid_from]
  fail_on_error: true
---
SELECT
    account_id,
    name,
    industry,
    account_type,
    billing_country,
    created_date,
    primary_contact_id,
    cam_user_id,
    partner_account_id,
    netsuite_customer_id,
    netsuite_vendor_id,
    created_date AS is_valid_from,
    next_created AS is_valid_to,
    next_created IS NULL AS is_active_row
FROM (
    SELECT
        account_id,
        name,
        industry,
        account_type,
        billing_country,
        created_date,
        primary_contact_id,
        cam_user_id,
        partner_account_id,
        netsuite_customer_id,
        netsuite_vendor_id,
        -- TODO: lead
    FROM {{ ref('stg_sfdc_account') }}
) AS versioned
```

```sql helper lead
        LEAD(created_date) OVER (
            PARTITION BY account_id
            ORDER BY created_date
        ) AS next_created
```

Related: [[curriculum/harborline/lessons/01/context]] [[curriculum/harborline/lessons/01/pebbles/03-contact]] [[curriculum/harborline/lessons/01/pebbles/05-account]] [[docs/adr/0013-developer-ide]] [[docs/adr/0011-accounts-keep-history]]
