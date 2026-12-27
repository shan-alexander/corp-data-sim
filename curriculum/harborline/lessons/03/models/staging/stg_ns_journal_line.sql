---
description: NetSuite journal lines. Debit and credit are cents. A line is one side of a balanced entry.
source_format: parquet
scan_path: "$bronze/netsuite/journal_line.parquet"
source_name: netsuite
source_table: journal_line
grain: [line_id]
unique_key: [line_id]
tests:
  not_null: [line_id, entry_id, tran_date, gl_account_id, debit_cents, credit_cents]
  unique: [line_id]
  fail_on_error: true
columns:
  line_id:
    description: Journal line id
  entry_id:
    description: Journal entry id
  tran_date:
    description: Posting date, ISO text
  gl_account_id:
    description: Account number. 4000 subscription revenue, 4100 services revenue, 4200 contra, 2400 deferred revenue, 3200 retained earnings
  debit_cents:
    description: Debit amount in cents. Zero when the line is a credit
  credit_cents:
    description: Credit amount in cents. Zero when the line is a debit
  customer_id:
    description: NetSuite customer. Empty on the opening deferred-revenue entry
  memo:
    description: Entry memo. Billing lines say Subscription billing and recognition
---
SELECT
    line_id,
    entry_id,
    tran_date,
    gl_account_id,
    debit_cents,
    credit_cents,
    department,
    worker_id,
    customer_id,
    campaign_id,
    memo
FROM {{ source('netsuite', 'journal_line') }}
