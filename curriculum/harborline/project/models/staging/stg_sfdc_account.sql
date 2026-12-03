---
description: Salesforce account versions. One row per change in type, CAM, or partner. created_date is when that version became true.
source_format: parquet
scan_path: "$bronze/salesforce/account.parquet"
source_name: sfdc
source_table: account
grain: [account_id, created_date]
unique_key: [account_id, created_date]
tests:
  not_null: [account_id, name, account_type, primary_contact_id, created_date]
  unique: [account_id, created_date]
  fail_on_error: true
columns:
  account_id:
    description: Salesforce account id. Repeats once per version
  name:
    description: Business name. DELETED when identifying info was removed
  industry:
    description: Industry
  account_type:
    description: prospect, customer, churned_customer, or partner, as of created_date
  billing_country:
    description: Billing country
  created_date:
    description: Date this version became true, ISO
  primary_contact_id:
    description: Primary contact on this account
  cam_user_id:
    description: Salesforce user id of the CAM. Empty for a prospect or a partner
  partner_account_id:
    description: Salesforce account id of the sourcing partner. Empty when the logo came direct
  netsuite_customer_id:
    description: NetSuite customer id. Set on customer and churned versions. Empty for a prospect or a partner
  netsuite_vendor_id:
    description: NetSuite vendor id. Set on a partner. Empty for a prospect or a customer
---
SELECT
    account_id,
    name,
    industry,
    account_type,
    billing_country,
    created_date,
    primary_contact_id,
    cam_user_id,
    partner_account_id,
    netsuite_customer_id,
    netsuite_vendor_id
FROM {{ source('sfdc', 'account') }}
