---
description: Salesforce contact extract. Lead is a contact_type, not a separate object.
source_format: parquet
scan_path: "$bronze/salesforce/contact.parquet"
source_name: sfdc
source_table: contact
grain: [contact_id]
unique_key: [contact_id]
tests:
  not_null: [contact_id, account_id, contact_type, is_primary]
  unique: [contact_id]
  fail_on_error: true
columns:
  contact_id:
    description: Salesforce contact id
  account_id:
    description: Account this person belongs to
  first_name:
    description: Given name
  last_name:
    description: Family name
  email:
    description: Email
  title:
    description: Job title
  contact_type:
    description: contact, lead, customer, or churned_customer
  is_primary:
    description: Text true or false. True on the account's primary contact
---
SELECT
    contact_id,
    account_id,
    first_name,
    last_name,
    email,
    title,
    contact_type,
    is_primary
FROM {{ source('sfdc', 'contact') }}
