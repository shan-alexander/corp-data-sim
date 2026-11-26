---
tags: [adr, data, generator, harborline]
node_type: adr
aliases: [harborline-source-model]
---
# ADR-0008: Harborline source model

## Status

Accepted (2026-11-26). The tiny-proof default and the `runs/harborline-full` path in this decision are superseded by [[docs/adr/0009-harborline-warehouse-layout]]. The separate Salesforce `lead` and `distribution` extracts are superseded by [[docs/adr/0010-contacts-carry-commercial-status]].

## Context

[[docs/adr/0004-b2b-saas-company]] fixes the industry and leaves headcount, customer count, and history as generator parameters. The implemented generator writes a 12-employee proof. The company students should meet is the model in [[docs/analysis/harborline-data-model-2026-11-26]], plus the sales compensation and operating expenses that make the ledger a full P&L.

Partner referral fees and employee sales commissions are different payees. NetSuite has to carry both, along with payroll and the rest of operating expense, or the books are only a revenue subledger.

## Decision

`cds-world` grows Harborline on a second code path. The 12-employee proof stays the default of `generate` and the unit-test fixture.

The large path follows the analysis, with these locked choices:

- Window 2023-01-01 through 2026-12-31. Active logos are steered to about 6,500 at the open, 8,000 at the end of 2023, and 15,000 at the end of 2026. All-time logos run higher because of churn.
- Ending active roster is 400 in the agreed role buckets. About 12 of the 50 leaders are Finance. Headcount is smaller earlier. Terminated workers stay in Workday.
- Products are fictional. Relay Platform, Insight Analytics, and Connect Hub are the flagships. About 30 products. Blended recurring price is about $1,000 MRR per logo.
- Partners include Shopify, HubSpot, and Vercel as the largest referrers, plus a fictional long tail of about 200 partners total. About 25% of logos are partner-sourced.
- Funnel, stages, contract shapes, annual-prepay slice (about 15%), flat renewals, and the thin support-case table are as in the analysis.
- Raw extracts only. `meta/` crosswalks stay out of `catalog.json`. rbt builds the mart later.
- The large writer streams. Web events are monthly files under `raw/web/event/`. The in-memory proof company is not the large-run structure.
- CLI: `generate --world harborline`. Default directory `runs/harborline-full`. `--divisor` and `--months` scale the same code for tests. Divisor 1 and 48 months is the full company.

### Two commissions

Partner referral fees are a cost of revenue, not payroll.

- 10% of a partner-sourced customer's invoice total, every month that customer is invoiced.
- NetSuite vendor bill to the partner. Debit 5000 Partner Referral Fees, credit 2000 Accounts Payable. Pay the next month when that month is inside the window.
- The partner account manager does not receive this cash.

Employee sales commission is compensation, with an explicit attribution table.

- `quota_credit` rows on each Closed Won booking sum to 100% of that booking's ARR.
- The primary credit is the opportunity owner: the SDR on a new logo, the CAM on a renewal or upsell.
- A partner-sourced new logo splits 80% to the SDR and 20% to the PAM who owns that partner (`partner_overlay`).
- `sourced_by_worker_id` on the opportunity records the SDR who first received the lead. About 10% of new-logo leads are redistributed. Quota and commission follow the closer. Source is not a second paid credit.
- Rates on credited ARR: 8% for New, 2% for Renewal, 10% for Upsell. Services ARR is excluded. Renewal price is flat, so renewal ARR is the recurring ARR on the new contract.
- `commission_earning` stores the dollars. The same month debits 6100 Sales Commission Expense and credits 2300 Accrued Commissions. The next month, when it falls inside the window, debits 2300 and credits 1000 Cash.

### Expenses and the tie-out

Workday holds a payslip per worker per month: base gross, and an employer benefits load of 22% of gross. NetSuite payroll journals by department equal the payslip totals. Debit 6200 Wages and 6300 Benefits, credit 1000 Cash, in the same month.

Other NetSuite expenses are vendor bills, then cash when the payment date is inside the window:

| Expense | Driver | Account |
| --- | --- | --- |
| Hosting | 3% of recurring subscription billings that month | 5100 |
| Marketing programs | 8% of new-logo ARR booked that month, spread across active campaigns | 6400 |
| Facilities | $400 per active employee | 6600 |
| Internal software | $150 per active employee | 6500 |
| Professional services | $40,000 per month on the full-scale run | 6700 |
| Travel | $300 per active SDR, CAM, PAM, and growth marketer | 6800 |

Company-level fixed amounts scale with `--divisor`. Per-employee amounts follow the roster. Campaign bill lines carry `campaign_id`. Partner bill lines carry the NetSuite customer id.

The chart of accounts adds 2300 Accrued Commissions, 3200 Retained Earnings, 5000 Partner Referral Fees, 5100 Hosting, and 6200 through 6800 as above. Account 6100 is employee sales commission only.

Opening prepaid balances that were billed before 2023-01-01 post once on that date: debit 3200, credit 2400, for the unrecognized remainder. Each journal entry balances. Credit memos are concessions on about 3% of monthly invoices. Early cancel shortens subscription end dates. Backdated subscriptions accrue unbilled receivables (1300) until the catch-up invoice.

## Alternatives considered

- One commission account that mixes partner fees and employee commissions.
- Quota credit only, with commission calculated later in rbt and no accrual in NetSuite.
- A department-level payroll journal with no Workday payslip to reconcile.

## Consequences

- Students can reconcile Workday payslips to wage expense, bookings to quota credit to commission expense to cash, and partner-sourced invoices to the 10% vendor bills.
- Bookings, MRR, billings, recognized revenue, and cash stay different facts. The generator does not write the mart.
- The full web extract is on the order of 25 million rows. Tests use `--divisor` and a short `--months`.
- Mismatch knobs from [[docs/plans/initial-architecture]] are still open. Null campaign ids, Salesforce accounts that have no NetSuite customer yet, and backdated subscription dates are intentional shape, not that knob.
- See [[docs/concepts/run-directory]] for the file layout.

## Related

- [[docs/analysis/harborline-data-model-2026-11-26]]
- [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [[docs/adr/0004-b2b-saas-company]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
