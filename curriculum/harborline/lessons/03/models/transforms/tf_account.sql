---
description: Account versions with validity derived from created_date. The current row has a null is_valid_to.
grain: [account_id, is_valid_from]
unique_key: [account_id, is_valid_from]
tests:
  not_null: [account_id, name, account_type, primary_contact_id, is_valid_from, is_active_row]
  unique: [account_id, is_valid_from]
  fail_on_error: true
columns:
  account_id:
    description: Salesforce account id. Repeats once per version
  name:
    description: Business name. DELETED when identifying info was removed
  industry:
    description: Industry
  account_type:
    description: prospect, customer, churned_customer, or partner, as of is_valid_from
  billing_country:
    description: Billing country
  created_date:
    description: Source date this version became true. Equal to is_valid_from
  primary_contact_id:
    description: Primary contact on this account
  cam_user_id:
    description: Salesforce user id of the CAM. Empty for a prospect or a partner
  partner_account_id:
    description: Salesforce account id of the sourcing partner. Empty when the logo came direct
  netsuite_customer_id:
    description: NetSuite customer id on this version. Empty for a prospect or a partner
  netsuite_vendor_id:
    description: NetSuite vendor id on this version. Set on a partner
  is_valid_from:
    description: Date this version became true
  is_valid_to:
    description: Date the next version became true. Null on the current row
  is_active_row:
    description: True when this is the current version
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
    netsuite_vendor_id,
    created_date AS is_valid_from,
    next_created AS is_valid_to,
    next_created IS NULL AS is_active_row
FROM (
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
        netsuite_vendor_id,
        LEAD(created_date) OVER (
            PARTITION BY account_id
            ORDER BY created_date
        ) AS next_created
    FROM {{ ref('stg_sfdc_account') }}
) AS versioned
