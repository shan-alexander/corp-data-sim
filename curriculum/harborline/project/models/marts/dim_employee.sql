---
description: One row per Harborline worker, including people who have left.
grain: [employee_key]
unique_key: [employee_key]
tests:
  not_null: [employee_key, role, status]
  unique: [employee_key]
  fail_on_error: true
columns:
  employee_key:
    description: Workday worker id
  first_name:
    description: Given name
  last_name:
    description: Family name
  email:
    description: Harborline email
  department:
    description: Department
  title:
    description: Job title
  role:
    description: Role bucket
  hire_date:
    description: Hire date, ISO
  termination_date:
    description: Termination date. Empty while active
  status:
    description: active or deactivated. A leaver stays in the table
  manager_employee_key:
    description: Manager's employee key. Empty for the CEO
  annual_base_cents:
    description: Annual base salary in cents
---
SELECT
    worker_id AS employee_key,
    first_name,
    last_name,
    email,
    department,
    title,
    role,
    hire_date,
    termination_date,
    status,
    manager_worker_id AS manager_employee_key,
    annual_base_cents
FROM {{ ref('stg_workday_worker') }}
