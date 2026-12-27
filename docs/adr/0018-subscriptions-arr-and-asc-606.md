---
tags: [adr, data, curriculum, harborline, revenue]
node_type: adr
aliases: [subscriptions-arr-asc-606]
---
# ADR-0018: Subscriptions, ARR, and ASC 606

## Status

Accepted (2026-12-27).

## Context

[[docs/adr/0012-opportunities-quote-products]] stops at the won deal. Harborline's source data already has the contract, the subscription, the invoice, and the journal. A booking is not in-force ARR, and an annual prepay invoice is not the month the service was earned. [[docs/adr/0008-harborline-source-model]] keeps those as separate facts. The generator writes them. The mart does not, until a lesson does.

About 15% of contracts bill `Annual Prepay`. The rest bill `Monthly`. A service product on an annual contract is billed in its own short term. Subscriptions exist from 2020-02-01, before the account history lesson 1 keeps, so a subscription dimension cannot inner-join the account version that contains `start_date` without dropping rows.

Gross recognized revenue on accounts 4000 and 4100 equals that month's in-force ARR divided by 12, for every month from 2023-01 through 2026-12. Billings, booked ARR, and the deferred-revenue balance do not.

## Decision

Lesson 3 is `curriculum/harborline/lessons/03`. It builds `dim_subscription`, `fct_arr_month`, and `fct_revenue_month`. Lessons 1 and 2 are already in that project. Staging for subscription, contract, `gl_account`, and `journal_line` is given. The lesson is not pre-materialized. Push publishes `hbl_lesson03_dev_mart`. The prod release publishes `hbl_lesson03_prod_mart`. The same finished SQL is in `curriculum/harborline/project`.

`dim_subscription` is one row per subscription. `arr_cents` is `monthly_price_cents * quantity * 12`. `account_key` is the Salesforce account id. `is_prepaid` is true when the contract's `billing_frequency` is `Annual Prepay` and the product is not a service. `end_date` is exclusive.

`fct_arr_month` is one row per account per month from 2023-01 through 2026-12 where beginning or ending ARR is positive. Ending ARR is the sum of subscription ARR with `start_date` on or before the first of the month and `end_date` after it. December 2022 is in the spine so January 2023 has a beginning. A month with no active subscription is zero, which is how churn keeps a row. Later all-zero months are dropped. The identity is `beginning + new + expansion - contraction - churn = ending`.

`fct_revenue_month` is one row per NetSuite customer per `YYYY-MM` of journal activity in the window. The opening deferred entry has an empty customer. 4000 and 4100 contribute credit minus debit. 4200 contributes debit minus credit. 2400 credit is deferred billed, and 2400 debit is the release. 3200 debit is the opening plug. Ending deferred is 2400 credits minus 2400 debits. The 2400 credits already include that opening plug.

Partner fees, employee commissions, and cash application stay out of this lesson.

## Consequences

- A student can show that December 2026 recognized revenue, 4000 plus 4100, is 1614199000 cents, which is the in-force ARR 19370388000 divided by 12.
- Booked ARR across `sfdc.booking` is 55056852000 cents. That is not the ARR still in force, 19370388000 on 2026-12-01.
- The account version that contains `start_date` stays a Snowflake check. It is not a column on `dim_subscription`.
- `project run` builds the three models into `hbl_analytics_prod_mart` with the earlier lesson models. Restart Snowflake after that run.

## Related

- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0012-opportunities-quote-products]]
- [[docs/adr/0017-lesson-git-and-marts]]
- [[docs/plans/initial-architecture]]
- [[curriculum/harborline/lessons/03/context]]
