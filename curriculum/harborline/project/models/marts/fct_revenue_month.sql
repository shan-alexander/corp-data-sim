---
description: One row per NetSuite customer per month of ASC 606 activity from 2023-01 through 2026-12. Recognized revenue is the credit to 4000 and 4100. Deferred revenue is the contract liability on 2400. The opening balance has an empty customer.
grain: [customer_id, revenue_month]
unique_key: [customer_id, revenue_month]
tests:
  not_null: [revenue_month, subscription_revenue_cents, services_revenue_cents, contra_revenue_cents, deferred_billed_cents, deferred_released_cents, opening_equity_cents]
  fail_on_error: true
columns:
  customer_id:
    description: NetSuite customer. Empty on the 2023-01-01 opening entry
  revenue_month:
    description: YYYY-MM of the journal date
  subscription_revenue_cents:
    description: Credit minus debit on 4000 Subscription Revenue
  services_revenue_cents:
    description: Credit minus debit on 4100 Services Revenue
  contra_revenue_cents:
    description: Debit minus credit on 4200 Revenue Contra. A credit memo, not a reversal of the performance obligation
  deferred_billed_cents:
    description: Credit to 2400 Deferred Revenue. An annual prepay invoice, plus the opening balance
  deferred_released_cents:
    description: Debit to 2400. One month of a prepaid subscription, recognized into 4000
  opening_equity_cents:
    description: Debit to 3200 Retained Earnings. The plug for deferred revenue billed before 2023-01-01
---
SELECT
    journal.customer_id,
    SUBSTR(journal.tran_date, 1, 7) AS revenue_month,
    SUM(CASE
        WHEN journal.gl_account_id = '4000' THEN journal.credit_cents - journal.debit_cents
        ELSE 0
    END) AS subscription_revenue_cents,
    SUM(CASE
        WHEN journal.gl_account_id = '4100' THEN journal.credit_cents - journal.debit_cents
        ELSE 0
    END) AS services_revenue_cents,
    SUM(CASE
        WHEN journal.gl_account_id = '4200' THEN journal.debit_cents - journal.credit_cents
        ELSE 0
    END) AS contra_revenue_cents,
    SUM(CASE
        WHEN journal.gl_account_id = '2400' THEN journal.credit_cents
        ELSE 0
    END) AS deferred_billed_cents,
    SUM(CASE
        WHEN journal.gl_account_id = '2400' THEN journal.debit_cents
        ELSE 0
    END) AS deferred_released_cents,
    SUM(CASE
        WHEN journal.gl_account_id = '3200' THEN journal.debit_cents
        ELSE 0
    END) AS opening_equity_cents
FROM {{ ref('stg_ns_journal_line') }} AS journal
WHERE journal.tran_date >= '2023-01-01'
    AND journal.tran_date <= '2026-12-31'
    AND journal.gl_account_id IN ('2400', '3200', '4000', '4100', '4200')
GROUP BY
    journal.customer_id,
    SUBSTR(journal.tran_date, 1, 7)
