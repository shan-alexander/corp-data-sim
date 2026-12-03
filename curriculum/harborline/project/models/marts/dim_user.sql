---
description: One row per Salesforce user. employee_key is the Workday worker id.
grain: [user_key]
unique_key: [user_key]
tests:
  not_null: [user_key, employee_key, status]
  unique: [user_key]
  fail_on_error: true
columns:
  user_key:
    description: Salesforce user id
  employee_key:
    description: Workday worker id. Matches dim_employee.employee_key
  first_name:
    description: Given name
  last_name:
    description: Family name
  email:
    description: Harborline email
  title:
    description: Job title
  status:
    description: active or deactivated
---
SELECT
    sfdc_user.user_id AS user_key,
    employee.employee_key,
    sfdc_user.first_name,
    sfdc_user.last_name,
    sfdc_user.email,
    sfdc_user.title,
    sfdc_user.status
FROM {{ ref('stg_sfdc_user') }} AS sfdc_user
LEFT JOIN {{ ref('dim_employee') }} AS employee
    ON sfdc_user.worker_id = employee.employee_key
