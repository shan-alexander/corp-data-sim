---
description: One row per person on an account. contact_type says how Harborline knows them.
grain: [contact_key]
unique_key: [contact_key]
tests:
  not_null: [contact_key, account_key, contact_type, is_primary]
  unique: [contact_key]
  fail_on_error: true
columns:
  contact_key:
    description: Salesforce contact id
  account_key:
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
    description: True when this person is the account's primary contact
---
SELECT
    contact_id AS contact_key,
    account_id AS account_key,
    first_name,
    last_name,
    email,
    title,
    contact_type,
    is_primary = 'true' AS is_primary
FROM {{ ref('stg_sfdc_contact') }}
