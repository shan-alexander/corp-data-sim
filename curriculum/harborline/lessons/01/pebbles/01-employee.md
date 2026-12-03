---
pebble: 1
title: Employees
model: dim_employee
layer: mart
task: write
---
# Employees

Workday calls this person a worker. Finance, the CAM on an account, and every later fact call them an employee. This dimension is that rename, plus the decision that a person who has left is still a row.

This pebble has three steps. Start a feature branch, declare `sources/sources.yaml`, then write `dim_employee`. The dimension opens when the source file names the ingest database.

## Add this model

`models/marts/dim_employee.sql`

One row per worker. `employee_key` is `worker_id`. Read `stg_workday_worker`. Keep the name, email, department, title, role, hire date, termination date, status, and annual base in cents. Rename `manager_worker_id` to `manager_employee_key`. The CEO's manager key is empty.

`status` stays `active` or `deactivated`. A termination date is empty while the worker is active. `role` is the bucket Harborline plans with: `engineer`, `leader`, `finance`, `hr`, `gm`, `sdr`, `cam`, `pam`, `csr`.

Declare `not_null` on `employee_key`, `role`, and `status`, and `unique` on `employee_key`.

## Done when

`rbt run -p curriculum/harborline/lessons/01 --format parquet` succeeds. Restart Snowflake, then:

```sql
SELECT COUNT(*) AS employees
FROM hbl_lesson01_dev_mart.mart.dim_employee;
```

The full company has 580 employees.

```sql
SELECT status, COUNT(*) AS employees
FROM hbl_lesson01_dev_mart.mart.dim_employee
GROUP BY status;
```

400 are `active` at 2026-12-31. 180 are `deactivated` and still in the table.

<details>
<summary>Hint</summary>

`employee_key` is `worker_id`. `manager_employee_key` is `manager_worker_id`. Pass the other columns through. Keep `status`.

</details>

Next: [Users](02-user.md).

```sql skeleton
---
description: One row per Harborline worker, including people who have left.
grain: [employee_key]
unique_key: [employee_key]
tests:
  not_null: [employee_key, role, status]
  unique: [employee_key]
  fail_on_error: true
---
SELECT
    -- TODO: columns
FROM {{ ref('stg_workday_worker') }}
```

Related: [[curriculum/harborline/lessons/01/context]] [[curriculum/harborline/lessons/01/pebbles/02-user]] [[docs/adr/0013-developer-ide]] [[docs/adr/0011-accounts-keep-history]]
