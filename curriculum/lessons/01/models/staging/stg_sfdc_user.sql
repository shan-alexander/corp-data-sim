---
description: Salesforce user extract. worker_id is the Workday worker. Engineering and HR have no user row.
source_format: parquet
scan_path: "$bronze/salesforce/user.parquet"
source_name: sfdc
source_table: user
grain: [user_id]
unique_key: [user_id]
tests:
  not_null: [user_id, worker_id, status]
  unique: [user_id]
  fail_on_error: true
columns:
  user_id:
    description: Salesforce user id
  worker_id:
    description: Workday worker id for this user
  first_name:
    description: Given name
  last_name:
    description: Family name
  email:
    description: Harborline email
  title:
    description: Job title
  status:
    description: active or deactivated. A leaver stays in the table
---
SELECT
    user_id,
    worker_id,
    first_name,
    last_name,
    email,
    title,
    status
FROM {{ source('sfdc', 'user') }}
