---
description: Salesforce contracts. Billing frequency is Annual Prepay or Monthly. The term is the original term, in months.
source_format: parquet
scan_path: "$bronze/salesforce/contract.parquet"
source_name: sfdc
source_table: contract
grain: [contract_id]
unique_key: [contract_id]
tests:
  not_null: [contract_id, account_id, start_date, end_date, term_months, status, billing_frequency]
  unique: [contract_id]
  fail_on_error: true
columns:
  contract_id:
    description: Salesforce contract id
  account_id:
    description: Salesforce account id
  opportunity_id:
    description: Won opportunity that created the contract. Empty for a logo that was already a customer on 2022-06-15
  previous_contract_id:
    description: Contract this one renewed. Empty on the first contract
  start_date:
    description: First day of the contract
  end_date:
    description: First day the contract is no longer in force
  term_months:
    description: Original term in months
  status:
    description: Active, Renewed, Expired, or Canceled
  billing_frequency:
    description: Annual Prepay or Monthly. A service on an annual contract is still billed in its service months
---
SELECT
    contract_id,
    account_id,
    opportunity_id,
    previous_contract_id,
    start_date,
    end_date,
    term_months,
    status,
    billing_frequency
FROM {{ source('sfdc', 'contract') }}
