# Lesson 1: People and accounts

Build the people dimensions and the account history in `hbl_lesson_prod_mart_01`. The bronze you read is `hbl_analytics_prod_ingest`. The source tables are already loaded. This ingest stays as it is for the whole curriculum. Later lessons add staging, transform, mart, and reporting models. They do not change the source files.

`dim_employee` is a Harborline worker. Workday calls them a worker. The dimension calls them an employee, and `employee_key` is `worker_id`. `status` is `active` or `deactivated`. Someone who leaves stays in the table with `deactivated`.

`dim_user` is a Salesforce user. `user_key` is `user_id`. `employee_key` is that person's Workday id, so a user joins to `dim_employee`. Engineering and HR are workers with no Salesforce user. A deactivated worker who had a login is still a user, with `status` `deactivated`.

`dim_contact` is a person at a business. `contact_type` is the current relationship: `contact`, `lead`, `customer`, or `churned_customer`. The primary person's type follows the account's current type. A prospect's person is a `lead`. A partner's person is a `contact`. Extra people on an account are `contact`.

`dim_account` is the business, kept as history. A customer, a churned customer, a prospect, and a partner platform such as Shopify are all accounts. Each source row is one version, and `created_date` is the day that version became true. `tf_account` turns that into `is_valid_from`, `is_valid_to`, and `is_active_row`. `is_valid_to` is null on the current row. `is_active_row` is true on that same row. Pass those three columns through to `dim_account`. The grain is `account_key` plus `is_valid_from`.

`account_type` on a version is `prospect`, `customer`, `churned_customer`, or `partner`. A funnel logo starts as a prospect on the first of the month and becomes a customer on the close date. An opening customer is a customer from the first row. Churn adds a `churned_customer` version and keeps the last CAM. A later CAM assignment would add another customer version. In this company the people who have left are former SDRs, so the CAM on a customer's versions stays the same until churn. The contact row stays one current person. The account history carries the type.

A version points at these keys:

- `primary_contact_key`, the primary contact.
- `cam_user_key`, the Salesforce user who manages the account. Empty for a prospect or a partner. A churned customer still points at the last CAM, even after that user is deactivated.
- `cam_employee_key`, that CAM's Workday id, from `dim_user`.
- `partner_account_key`, the current row of the partner account, when this customer was acquired through a partner.
- `netsuite_customer_id`, the NetSuite customer. Set on `customer` and `churned_customer` versions. Empty on a prospect version and on a partner.
- `netsuite_vendor_id`, the NetSuite vendor. Set on a partner. Empty on everyone else.

A customer has a customer id. A partner has a vendor id. A prospect has neither. The NetSuite customer row is current, with `external_id` equal to the Salesforce `account_id` and `status` `active` or `deactivated`. Churn deactivates the customer. It does not delete the row. The vendor row for a partner has `external_id` equal to that partner's Salesforce account id and `status` `active`. Operating vendors have an empty `external_id`.

No source row is deleted. When identifying info has to be removed, `name` and the contact name and email are overwritten with `DELETED`. The ids, keys, amounts, statuses, and types stay.

`is_primary` arrives as the text `true` or `false`. The contact dimension stores a boolean.

## Start here

`corp-data-sim lesson reset 1` empties `hbl_lesson_prod_mart_01` and `runs/harborline/lessons/01`.

The staging models in `models/staging` are the starting point:

- `stg_sfdc_account`
- `stg_sfdc_contact`
- `stg_sfdc_user`
- `stg_workday_worker`

Add these files:

- `models/marts/dim_employee.sql`, from `stg_workday_worker`
- `models/marts/dim_user.sql`, from `stg_sfdc_user` joined to `dim_employee`
- `models/marts/dim_contact.sql`, from `stg_sfdc_contact`
- `models/transforms/tf_account.sql`, from `stg_sfdc_account`
- `models/marts/dim_account.sql`, from `tf_account`, using the dimensions above

NetSuite `customer` and `vendor` are in bronze so you can inspect `external_id` and `status`. The ids you need on the account are already on `stg_sfdc_account`.

From the repo root, after the reset:

```text
rbt run -p curriculum/lessons/01 --format parquet
```

Restart Snowflake so it reloads the catalog. The finished models for this lesson are in `curriculum/harborline`.

<details>
<summary>Hint</summary>

`dim_employee.employee_key` is `worker_id`. Rename `manager_worker_id` to `manager_employee_key`. Keep `status`.

`dim_user.user_key` is `user_id`. Left join `dim_employee` on `worker_id = employee_key` and keep that key. `not_null` on `employee_key` fails the build when a user has no worker.

`dim_contact.contact_key` is `contact_id`, and `account_key` is `account_id`. `is_primary = 'true'` is the boolean.

`tf_account` keeps every source column. `is_valid_from` is `created_date`. `is_valid_to` is `LEAD(created_date) OVER (PARTITION BY account_id ORDER BY created_date)`. `is_active_row` is `is_valid_to IS NULL`.

`dim_account` reads `tf_account`. Inner join `dim_contact` on `primary_contact_id = contact_key` and `is_primary`, and take `contact_key` as `primary_contact_key`. Left join `dim_user` on `cam_user_id = user_key` for `cam_user_key` and `cam_employee_key`. Left join `tf_account` again for the partner, on `partner_account_id = account_id` and `is_active_row`, so partner history does not multiply the customer versions. Do not `ref` `dim_account` from itself. `unique` is the pair `account_key`, `is_valid_from`.

</details>

Related: [[docs/adr/0010-contacts-carry-commercial-status]] [[docs/adr/0011-accounts-keep-history]]
