---
description: Workday worker extract. The warehouse calls this person an employee.
source_format: parquet
scan_path: "$bronze/workday/worker.parquet"
source_name: workday
source_table: worker
grain: [worker_id]
unique_key: [worker_id]
tests:
  not_null: [worker_id, role, status]
  unique: [worker_id]
  fail_on_error: true
columns:
  worker_id:
    description: Workday worker id. This becomes employee_key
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
    description: Role bucket such as cam, sdr, or engineer
  hire_date:
    description: Hire date, ISO
  termination_date:
    description: Termination date. Empty while the worker is active
  status:
    description: active or deactivated. A leaver stays in the table
  manager_worker_id:
    description: Manager's worker id. Empty for the CEO
  annual_base_cents:
    description: Annual base salary in cents
---
SELECT
    worker_id,
    first_name,
    last_name,
    email,
    department,
    title,
    role,
    hire_date,
    termination_date,
    status,
    manager_worker_id,
    annual_base_cents
FROM {{ source('workday', 'worker') }}
