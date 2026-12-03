---
pebble: 2
title: Users
model: dim_user
layer: mart
task: fill
---
# Users

A Salesforce user is a login. The worker is the person. They share a human being and they do not share an id. `dim_user.employee_key` is how the warehouse walks from a login to Workday.

`dim_employee` stays. This pebble adds a model beside it.

## Add this model

`models/marts/dim_user.sql`

One row per Salesforce user. `user_key` is `user_id`. Read `stg_sfdc_user` and join `dim_employee` on `worker_id = employee_key`. Carry `employee_key` on the user. Keep the user's name, email, title, and status.

Engineering and HR have no Salesforce user. Leaders, finance, GMs, SDRs, CAMs, PAMs, CSRs, and former SDRs do. A former SDR is still a user, with `status` `deactivated`. Historical opportunities still point at that user id.

Declare `not_null` on `user_key`, `employee_key`, and `status`, and `unique` on `user_key`. `not_null` on `employee_key` fails the build when a user has no worker. That is the check you want.

## Done when

The run succeeds and Snowflake has been restarted.

```sql
SELECT COUNT(*) AS users
FROM hbl_lesson01_dev_mart.mart.dim_user;
```

The full company has 520 users.

```sql
SELECT e.role, COUNT(*) AS workers_without_a_login
FROM hbl_lesson01_dev_mart.mart.dim_employee AS e
LEFT JOIN hbl_lesson01_dev_mart.mart.dim_user AS u
    ON u.employee_key = e.employee_key
WHERE u.user_key IS NULL
GROUP BY e.role;
```

The only roles without a login are `engineer` (50) and `hr` (10).

<details>
<summary>Hint</summary>

Left join `dim_employee` on `stg_sfdc_user.worker_id = dim_employee.employee_key`. Select `employee.employee_key`. Take names, email, title, and status from the user. `not_null` on `employee_key` is what proves every login found a worker.

</details>

Next: [Contacts](03-contact.md).

```sql skeleton
---
description: One row per Salesforce user. employee_key is the Workday worker id.
grain: [user_key]
unique_key: [user_key]
tests:
  not_null: [user_key, employee_key, status]
  unique: [user_key]
  fail_on_error: true
---
SELECT
    sfdc_user.user_id AS user_key,
    -- TODO: key
    sfdc_user.first_name,
    sfdc_user.last_name,
    sfdc_user.email,
    sfdc_user.title,
    sfdc_user.status
FROM {{ ref('stg_sfdc_user') }} AS sfdc_user
-- TODO: join
```

```sql helper key
    employee.employee_key,
```

```sql helper join
LEFT JOIN {{ ref('dim_employee') }} AS employee
    ON sfdc_user.worker_id = employee.employee_key
```

Related: [[curriculum/harborline/lessons/01/context]] [[curriculum/harborline/lessons/01/pebbles/01-employee]] [[curriculum/harborline/lessons/01/pebbles/03-contact]] [[docs/adr/0013-developer-ide]] [[docs/adr/0011-accounts-keep-history]]
