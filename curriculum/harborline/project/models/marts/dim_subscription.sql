---
description: One row per subscription. ARR is the monthly price times quantity times 12. Annual prepay is a billing choice, not a different ARR.
grain: [subscription_key]
unique_key: [subscription_key]
tests:
  not_null: [subscription_key, contract_key, account_key, product_key, quantity, monthly_price_cents, arr_cents, start_date, end_date, status, billing_frequency, is_prepaid, term_months]
  unique: [subscription_key]
  fail_on_error: true
columns:
  subscription_key:
    description: Salesforce subscription id
  contract_key:
    description: Contract the subscription bills under
  account_key:
    description: Salesforce account id. The same id repeats on dim_account once per version
  product_key:
    description: Product. Type 1
  is_service:
    description: True for implementation, onboarding, retainer, and training
  quantity:
    description: Units. Harborline writes 1
  monthly_price_cents:
    description: One month of service, in cents
  arr_cents:
    description: monthly_price_cents times quantity times 12. A rate, not a booking and not revenue
  start_date:
    description: First day of service
  end_date:
    description: First day the subscription is no longer in service
  created_date:
    description: Day the row was written. May be after start_date when the subscription was backdated
  status:
    description: Active, Renewed, Expired, or Canceled
  predecessor_subscription_key:
    description: Subscription this row replaced. Empty on a first term
  billing_frequency:
    description: Annual Prepay or Monthly, from the contract
  is_prepaid:
    description: True when the contract is Annual Prepay and the product is not a service
  term_months:
    description: Original contract term in months
---
SELECT
    subscription.subscription_id AS subscription_key,
    subscription.contract_id AS contract_key,
    subscription.account_id AS account_key,
    product.product_key,
    product.is_service,
    subscription.quantity,
    subscription.monthly_price_cents,
    subscription.monthly_price_cents * subscription.quantity * 12 AS arr_cents,
    subscription.start_date,
    subscription.end_date,
    subscription.created_date,
    subscription.status,
    subscription.predecessor_subscription_id AS predecessor_subscription_key,
    contract.billing_frequency,
    contract.billing_frequency = 'Annual Prepay'
        AND NOT product.is_service AS is_prepaid,
    contract.term_months
FROM {{ ref('stg_sfdc_subscription') }} AS subscription
INNER JOIN {{ ref('stg_sfdc_contract') }} AS contract
    ON subscription.contract_id = contract.contract_id
INNER JOIN {{ ref('dim_product') }} AS product
    ON subscription.product_id = product.product_key
