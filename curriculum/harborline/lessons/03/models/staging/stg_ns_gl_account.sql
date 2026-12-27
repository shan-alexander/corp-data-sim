---
description: NetSuite chart of accounts. The account id is the account number.
source_format: parquet
scan_path: "$bronze/netsuite/gl_account.parquet"
source_name: netsuite
source_table: gl_account
grain: [gl_account_id]
unique_key: [gl_account_id]
tests:
  not_null: [gl_account_id, account_number, name, account_type]
  unique: [gl_account_id]
  fail_on_error: true
columns:
  gl_account_id:
    description: Account number, stored as text. 4000 is subscription revenue. 2400 is deferred revenue
  account_number:
    description: Same number as gl_account_id
  name:
    description: Account name
  account_type:
    description: Asset, Liability, Equity, Revenue, or Expense
---
SELECT
    gl_account_id,
    account_number,
    name,
    account_type
FROM {{ source('netsuite', 'gl_account') }}
