---
description: Salesforce subscriptions. One row per subscription on a contract. Quantity is 1. The monthly price is the service rate.
source_format: parquet
scan_path: "$bronze/salesforce/subscription.parquet"
source_name: sfdc
source_table: subscription
grain: [subscription_id]
unique_key: [subscription_id]
tests:
  not_null: [subscription_id, contract_id, account_id, product_id, quantity, monthly_price_cents, start_date, end_date, created_date, status]
  unique: [subscription_id]
  fail_on_error: true
columns:
  subscription_id:
    description: Salesforce subscription id
  contract_id:
    description: Contract this subscription bills under
  account_id:
    description: Salesforce account id
  product_id:
    description: Salesforce product id
  quantity:
    description: Seats or units. Harborline writes 1
  monthly_price_cents:
    description: Price for one month of service, in cents
  start_date:
    description: First day of service, ISO text. The end date is exclusive
  end_date:
    description: First day the subscription is no longer in service
  created_date:
    description: Day the row was written. A backdated subscription has a start before this day
  status:
    description: Active, Renewed, Expired, or Canceled
  predecessor_subscription_id:
    description: Prior subscription when this row renews or replaces one. Empty on a first term
---
SELECT
    subscription_id,
    contract_id,
    account_id,
    product_id,
    quantity,
    monthly_price_cents,
    start_date,
    end_date,
    created_date,
    status,
    predecessor_subscription_id
FROM {{ source('sfdc', 'subscription') }}
