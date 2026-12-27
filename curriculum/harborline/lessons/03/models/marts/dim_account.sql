---
description: Account history. One row per version. The current row has a null is_valid_to and is_active_row true.
grain: [account_key, is_valid_from]
unique_key: [account_key, is_valid_from]
tests:
  not_null: [account_key, name, account_type, primary_contact_key, is_valid_from, is_active_row]
  unique: [account_key, is_valid_from]
  fail_on_error: true
columns:
  account_key:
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
    description: Date this version became true, ISO
  is_valid_from:
    description: Date this version became true
  is_valid_to:
    description: Date the next version became true. Null on the current row
  is_active_row:
    description: True when this is the current version
  netsuite_customer_id:
    description: NetSuite customer id on this version. A customer has one. A prospect and a partner do not
  netsuite_vendor_id:
    description: NetSuite vendor id on this version. A partner has one. A prospect and a customer do not
  primary_contact_key:
    description: Primary contact. Matches dim_contact.contact_key
  cam_user_key:
    description: Salesforce user id of the CAM. Empty for a prospect or a partner
  cam_employee_key:
    description: Workday worker id of the CAM, through dim_user. Empty for a prospect or a partner
  partner_account_key:
    description: Current partner account that sourced this customer. Empty when there is no partner
---
SELECT
    account.account_id AS account_key,
    account.name,
    account.industry,
    account.account_type,
    account.billing_country,
    account.created_date,
    account.is_valid_from,
    account.is_valid_to,
    account.is_active_row,
    account.netsuite_customer_id,
    account.netsuite_vendor_id,
    primary_contact.contact_key AS primary_contact_key,
    cam_user.user_key AS cam_user_key,
    cam_user.employee_key AS cam_employee_key,
    partner.account_id AS partner_account_key
FROM {{ ref('tf_account') }} AS account
INNER JOIN {{ ref('dim_contact') }} AS primary_contact
    ON account.primary_contact_id = primary_contact.contact_key
    AND primary_contact.is_primary
LEFT JOIN {{ ref('dim_user') }} AS cam_user
    ON account.cam_user_id = cam_user.user_key
LEFT JOIN {{ ref('tf_account') }} AS partner
    ON account.partner_account_id = partner.account_id
    AND partner.is_active_row
