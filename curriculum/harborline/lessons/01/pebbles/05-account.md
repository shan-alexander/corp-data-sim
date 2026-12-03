---
pebble: 5
title: The account
model: dim_account
layer: mart
task: fill
---
# The account

`tf_account` still speaks source ids. `dim_account` is the version the rest of the mart is allowed to join: the same history, with the employee, the user, and the contact already resolved.

A dimension does not `ref` itself. The partner is another account, so the partner's current row comes from `tf_account` a second time.

## Add this model

`models/marts/dim_account.sql`

One row per version. Grain is `account_key` plus `is_valid_from`. Read `tf_account`.

Rename `account_id` to `account_key`. Pass through name, industry, `account_type`, billing country, `created_date`, `is_valid_from`, `is_valid_to`, `is_active_row`, `netsuite_customer_id`, and `netsuite_vendor_id`.

Resolve these keys:

- `primary_contact_key`. Inner join `dim_contact` on `primary_contact_id = contact_key` and `is_primary`. Take `contact_key`.
- `cam_user_key` and `cam_employee_key`. Left join `dim_user` on `cam_user_id = user_key`. The user key is the Salesforce id. The employee key is that CAM's Workday id, already on `dim_user`. Empty for a prospect or a partner. A churned customer still points at the last CAM, including a user whose status is `deactivated`.
- `partner_account_key`. Left join `tf_account` again on `partner_account_id = account_id` and `is_active_row`. The current partner row is the one you want. Joining every partner version would multiply the customer versions.

`unique` is the pair `account_key`, `is_valid_from`. Declare `not_null` on `account_key`, `name`, `account_type`, `primary_contact_key`, `is_valid_from`, and `is_active_row`.

Names overwritten with `DELETED` stay. The key still joins.

## Done when

```sql
SELECT COUNT(*) AS versions
FROM hbl_lesson01_dev_mart.mart.dim_account;
```

289444. Same count as `tf_account`. The primary-contact join finds a person for every version, and the partner join does not fan out.

```sql
SELECT account_type, COUNT(*) AS current_accounts
FROM hbl_lesson01_dev_mart.mart.dim_account
WHERE is_active_row
GROUP BY account_type;
```

On the full company the current book is 15000 `customer` rows. Current `customer` plus current `churned_customer` is 22102, the same count as `hbl_analytics_prod_ingest.netsuite.customer`. A current `partner` has `netsuite_vendor_id` and an empty `netsuite_customer_id`. A current `prospect` has both ids empty.

```sql
SELECT COUNT(*) AS deleted_current_names
FROM hbl_lesson01_dev_mart.mart.dim_account
WHERE is_active_row AND name = 'DELETED';
```

33 current rows. They still have an `account_key`.

NetSuite is worth a look before you leave the pebble. `customer.external_id` equals the Salesforce `account_id`. `customer.status` is `active` or `deactivated`. Churn deactivates the customer. The customer row remains. Partner vendors are `active`, and `vendor.external_id` is that partner's Salesforce account id.

Lesson 2 joins an opportunity to the version where `is_valid_from` is on or before the close date and `is_valid_to` is null or after that date. A version that ends on the close date does not contain it. The version that starts that day does. That is why this grain is the pair, and why the current row is not enough.

<details>
<summary>Hint</summary>

From `tf_account`, inner join `dim_contact` on `primary_contact_id = contact_key` and `is_primary`, and take `contact_key` as `primary_contact_key`. Left join `dim_user` on `cam_user_id = user_key` for `cam_user_key` and `cam_employee_key`. Left join `tf_account` again for the partner, on `partner_account_id = account_id` and `is_active_row`. Do not `ref` `dim_account` from itself. `unique` is the pair `account_key`, `is_valid_from`.

</details>

```sql skeleton
---
description: Account history with the contact, the CAM, and the current partner resolved.
grain: [account_key, is_valid_from]
unique_key: [account_key, is_valid_from]
tests:
  not_null: [account_key, name, account_type, primary_contact_key, is_valid_from, is_active_row]
  unique: [account_key, is_valid_from]
  fail_on_error: true
---
SELECT
    account.account_id AS account_key,
    account.name,
    account.industry,
    account.account_type,
    account.billing_country,
    account.created_date,
    account.is_valid_from,
    account.is_valid_to,
    account.is_active_row,
    account.netsuite_customer_id,
    account.netsuite_vendor_id,
    primary_contact.contact_key AS primary_contact_key,
    cam_user.user_key AS cam_user_key,
    cam_user.employee_key AS cam_employee_key,
    partner.account_id AS partner_account_key
FROM {{ ref('tf_account') }} AS account
INNER JOIN {{ ref('dim_contact') }} AS primary_contact
    ON account.primary_contact_id = primary_contact.contact_key
    AND primary_contact.is_primary
LEFT JOIN {{ ref('dim_user') }} AS cam_user
    ON account.cam_user_id = cam_user.user_key
-- TODO: partner
```

```sql helper partner
LEFT JOIN {{ ref('tf_account') }} AS partner
    ON account.partner_account_id = partner.account_id
    AND partner.is_active_row
```

Related: [[curriculum/harborline/lessons/01/context]] [[curriculum/harborline/lessons/01/pebbles/04-account-history]] [[docs/adr/0013-developer-ide]] [[docs/adr/0011-accounts-keep-history]]
