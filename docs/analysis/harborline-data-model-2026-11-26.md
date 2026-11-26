---
tags: [analysis, harborline, generator]
node_type: analysis
aliases: [harborline-model]
---
# Harborline data model 2026-11-26

## Question / scope

How should `cds-world` expand the tiny Harborline proof into one B2B SaaS company whose raw extracts join into a commercial funnel and a balanced ASC 606 ledger, so a later rbt project can build a dim/fact mart?

This note is a proposal. It is not an ADR. The tiny proof on disk stays as it is until a later slice replaces the generator: Harborline, seed 7, 12 employees, 6 accounts, world clock 2026-06-30. See [[docs/concepts/run-directory]].

Confirmed in discussion on 2026-11-26:

- History window is 2023-01-01 through 2026-12-31 (48 months).
- 8,000 and 15,000 are active customer logos at year end: about 8,000 on 2023-12-31 and about 15,000 on 2026-12-31.
- Invoice headers stay in the thousands-to-tens-of-thousands per month. Web analytics is the high-volume extract, hundreds of thousands of events per month.
- The company name stays Harborline. Products are fictional. Partner platforms use real names for the head of the list, including Shopify, HubSpot, and Vercel, plus a fictional long tail.
- About 15% of customers prepay annually (one invoice, twelve recognition months, deferred revenue). Everyone else is invoiced in the service month.
- 400 is the active roster on 2026-12-31. Earlier months are smaller, in the same role mix. About 12 of the 50 leaders are Finance.
- Customer service reps own a thin Salesforce case table.

## When

2026-11-26

## Findings

### What the tiny proof already is

[[docs/adr/0004-b2b-saas-company]] already says headcount is a few hundred and that exact counts are generator parameters. 400 employees fits that decision. The implemented profile rejects anything above 500 employees or 500 accounts, and it builds one in-memory company. The large run needs a new profile and a streaming writer. The 12-employee company remains the unit-test fixture.

### Headcount

400 is the active roster on 2026-12-31. The buckets sum to 400:

| Bucket | Active at 2026-12-31 | Owns |
| --- | ---: | --- |
| IT engineers | 50 | The product. Workday only. |
| Managers, directors, VPs, C-level | 50 | The org chart, including Finance. |
| HR | 10 | Workday worker changes. |
| Growth marketers | 40 | Salesforce campaigns. |
| Sales development reps | 50 | New-logo leads, distributions, opportunities. |
| Customer account managers | 100 | Live customers, renewals, upsells. |
| Partner account managers | 50 | Partner platforms. |
| Customer service reps | 50 | Support cases, if that table is included. |

The company exists before the extract window (founded about 2019) because thousands of customers are already active on 2023-01-01. Active headcount grows toward 400 as the book grows, in the same role mix. Terminated workers stay in Workday. A rough attrition rate is 15% a year.

Of the 50 leaders, about 12 are Finance: CFO, controller, director of revenue accounting, director of accounting, billing manager, AR manager, and accounting managers. They are the people who post the NetSuite close. The other leaders cover engineering, sales, marketing, partnerships, support, HR, and the CEO. There are no staff-accountant individual contributors. That is a simplification inside the fixed 400.

Role ownership of commercial records:

- A growth marketer owns a campaign.
- An SDR owns a new-logo lead, its distribution, and its opportunity through Closed Won or Closed Lost.
- A CAM owns the account after the first win, the renewal opportunity, and the upsell opportunity.
- A PAM owns partner records. The partner is paid by NetSuite. The PAM does not own the customer opportunity.
- A CSR owns support cases.
- A finance leader owns the journal entry for the close.

### Customer stock

Anniversary rule: when a contract ends, 80% of customers renew and 20% churn. On an evenly seasoned annual book the monthly logo loss is `active * 0.20 / 12`.

Opening book on 2023-01-01 is about 6,500 active logos. That is the count that reaches 8,000 at the end of 2023 under the churn rule with a steady signing rate. Some subscription start dates fall before 2023-01-01. Invoices, payments, web events, and journals inside the run begin on 2023-01-01.

Solved under annual churn only (early cancels will push new-logo counts slightly higher so the year-end targets still hold):

| Span | Active, start → end | New logos / month | New logos | Churned logos |
| --- | --- | ---: | ---: | ---: |
| 2023 (12 months) | 6,500 → 8,000 | 245 | 2,943 | 1,443 |
| 2024-01 through 2026-12 (36 months) | 8,000 → 15,000 | 390 | 14,052 | 7,052 |

All-time customer companies are about 23,500 (6,500 opening + 17,000 signed during the window). About 15,000 are active on 2026-12-31.

Capacity that falls out of those rates, at a blended ACV of about $12,000 (about $1,000 MRR per logo, about $180M ARR at the end of 2026):

- Each SDR closes about 8 new logos a month in the growth years, about $1.1M of new ARR a year. New-logo cycle time is short, on the order of 40 days.
- Each CAM carries about 150 active logos. That is a velocity book.
- Each PAM carries about 4 of the 200 partners.

### One customer, many keys

Harborline's process is the lifecycle below. It is the company's process. A stock Salesforce conversion (lead first, then account and contact) is a different shape, and this generator follows Harborline's order.

```text
visitor (cookie)
  → session and web events, usually tagged with a campaign
  → inquiry (chatbot or form), often before we know who they are
  → contact, once the visitor gives a name and an email
  → account + lead, when the contact is another B2B company that fits ICP
  → distribution to an SDR
  → opportunity, stages, Closed Won or Closed Lost
  → booking + contract + subscriptions
  → NetSuite customer, monthly invoices, revenue journals
  → partner vendor bill, 10% of that customer's monthly invoicing, when a partner sourced them
```

Join keys students will use:

- `visitor_id` and `session_id` tie web events to an inquiry.
- An identify event, or a form that captured name and email, stamps `contact_id` onto the visitor and the inquiry.
- `lead` points at `contact`, `account`, `inquiry`, and usually `campaign`.
- `distribution` points at `lead` and the SDR worker.
- `opportunity` points at `account`, `lead` (empty on a CAM-sourced upsell that did not start from a lead), and the owning employee.
- `booking` points at `opportunity` and `contract`.
- `subscription` points at `contract` and `product`.
- The NetSuite customer is created on the first Closed Won. The Salesforce account already exists. The ids differ. The crosswalk lives in `meta/` and stays out of `catalog.json`, per [[docs/adr/0003-one-company-with-source-shaped-extracts]].
- Product ids differ between Salesforce and NetSuite. Same rule: crosswalk in `meta/`.

Intentional gaps, so the joins are realistic before any mismatch knob exists:

- About 15% of inquiries have a null `campaign_id` (direct or untagged).
- Some leads are outbound. They have an SDR and no web visitor.
- Partner-sourced customers often have a thin web trail.
- A lead can be redistributed, so `distribution` is an event table, not a single column on the lead.

### Campaigns, partners, and ICP

About 240 campaigns across the window. A growth marketer owns each one. Channels include paid search, paid social, partner marketplace, webinar, email, and content. A partner-marketplace campaign stores `partner_id`.

About 200 partners. Shopify, HubSpot, and Vercel are the three flagship referrers and a large share of partner-sourced logos. The generator invents the other partner names from a seeded list. Partner records are companies. Employee emails stay on `harborline.example`.

Working assumption: about 25% of new logos are partner-sourced. The commission is 10% of that customer's invoice total every month they are invoiced, including renewal and upsell invoices, for as long as the invoices continue. NetSuite pays the partner. The books expense it in the month of the invoice (a trailing fee, so it is a period cost).

A contact becomes a lead when the account fits ICP: a B2B company, a work-email domain, and a product interest Harborline sells. Contacts who fail ICP stay contacts. The lead rate is a filter a student can rebuild.

### Opportunities, bookings, contracts, subscriptions

Stage columns are `stage_number` and `stage_name`. `opportunity_history` has one row each time the stage changes.

| stage_number | stage_name |
| ---: | --- |
| 1 | Stage 1 - Qualify |
| 2 | Stage 2 - Discover |
| 3 | Stage 3 - Evaluate |
| 4 | Stage 4 - Propose |
| 5 | Stage 5 - Negotiate |
| 6 | Closed Won |
| 7 | Closed Lost |

Three booking types:

- **New.** SDR opportunity from a lead. Creates the first contract and its subscriptions.
- **Renewal.** CAM opportunity opened about 90 days before term end. Closed Won creates a new contract with `previous_contract_id`, and new subscription rows with `predecessor_subscription_id`. The old contract status becomes Renewed. This is the ordinary 80% path.
- **Upsell.** CAM opportunity. Closed Won adds subscriptions onto the open contract. Working rate: about 15% of active customers add a subscription in a year.

`booking` is commercial, written on Closed Won. `tcv_cents` is the price over the term being booked. `arr_cents` is monthly price times 12 for the subscriptions in that booking. On a 6-month deal those two amounts differ. A flat renewal moves TCV into the new contract and leaves ARR unchanged. Expansion ARR comes from upsell and from price changes at renewal.

### The irregular slice

Renewal onto a new contract is common, so it sits outside the irregular slice.

About 20% of contracts depart from a 12-month monthly shape:

- About 8% have a 6-month term.
- About 8% have a 36-month term.
- About 4% of subscriptions end before the term (early cancel), with a credit memo when a billed month is reversed.
- About 4% of subscriptions have `start_date` earlier than `created_date` (backdated). Revenue follows the service month. The invoice that catches up clears an unbilled-receivable balance.

Flags can overlap. The generator's acceptance target is "about one contract in five looks nonstandard," not a single exclusive bucket.

### Products

About 30 fictional products. Three flagships carry most of the MRR:

| Product | Role | Attach, roughly | Share of MRR, roughly |
| --- | --- | ---: | ---: |
| Relay Platform | Default logo product | 90% | 24% |
| Insight Analytics | Expensive analytics | 40% | 38% |
| Connect Hub | Integrations | 50% | 14% |

The other 27 are add-ons and a short services arm (implementation, onboarding, a retainer), each billed as a subscription with a short term. Families: Relay seats and throughput, Insight seats and export, Connect destinations, a Shopify connector, a HubSpot connector, a Vercel connector, SSO, sandbox, audit, premium support, compliance, and services. The tail shares the remaining quarter of MRR. Average across the book is about $1,000 MRR per active logo by 2026. Price is a knob around that average.

Connector SKUs correlate with the partner that sourced the customer. The partner and the connector are different records.

### Money: booking, billing, revenue, cash, commission

Five amounts, five tables:

| Amount | System | Grain | When it is recorded |
| --- | --- | --- | --- |
| Booking | Salesforce `booking` | Closed Won opportunity | The day the stage becomes Closed Won. TCV of that deal. |
| MRR | Derived later by rbt from `subscription` | Subscription × month | The service months between start and end. |
| Billing | NetSuite `invoice` and `invoice_line` | Customer × month, line per subscription | The month Harborline invoices. |
| Recognized revenue | NetSuite `journal_line` | Account × month | The month the service is earned. |
| Cash | NetSuite `payment` | Application to an invoice | About 80% within 30 days, some late, some still open. |
| Partner referral fee | NetSuite `vendor_bill` | Partner × customer × month | 10% of that customer's invoice total. |
| Sales commission | Salesforce `commission_earning`, NetSuite journal | Quota credit on a booking | Percent of credited ARR, accrued then paid. |

One invoice header per customer per month while any subscription is billable. One line per subscription. At the end of 2026 that is about 15,000 headers and, at roughly 1.8 subscriptions per logo, about 27,000 lines. Early 2023 is about 7,000 headers. Lifetime headers are on the order of 500,000. That is the "tens of thousands a month" extract.

Working web volumes, using the new-logo counts above and these step rates: 15% of sessions become an inquiry, 60% of inquiries become a contact, 40% of contacts become a lead, 50% of leads become an opportunity, 30% of new-logo opportunities are Closed Won, about 4 pageviews per session, and about one stored click per pageview.

| | 2023 | 2024-2026 |
| --- | ---: | ---: |
| New-logo wins / month | 245 | 390 |
| Sessions / month | ~45,000 | ~72,000 |
| Pageviews / month | ~180,000 | ~290,000 |
| Web events / month, all types | ~400,000 | ~650,000 |

Web event types: `pageview`, `click`, `form_submit`, `chatbot_start`, `chatbot_turn`, `identify`. Chatbot rows store turn counts and the outcome (identified, asked pricing, abandoned). Full transcript text waits. Over 48 months the event table is on the order of 25 million rows. The writer streams it in monthly files. It does not accumulate in the in-memory company used by the tiny proof.

### Ledger

The first large generate balances: every month, journal debits equal journal credits. Mismatch knobs stay a later decision ([[docs/plans/initial-architecture]]).

Chart of accounts used by the generator:

| Number | Name | Role |
| ---: | --- | --- |
| 1000 | Cash | Collections, payroll, commission payments, vendor payments |
| 1200 | Accounts Receivable | Invoices |
| 1300 | Unbilled Receivables | Backdated service, cleared by the catch-up invoice |
| 2000 | Accounts Payable | Partner fees and operating vendor bills |
| 2300 | Accrued Commissions | Employee sales commission owed |
| 2400 | Deferred Revenue | Annual prepay and opening prepaid balances |
| 3200 | Retained Earnings | Plug for deferred revenue billed before the window |
| 4000 | Subscription Revenue | Earned subscription fees |
| 4100 | Services Revenue | Earned implementation and retainer fees |
| 4200 | Revenue Contra | Credit memos |
| 5000 | Partner Referral Fees | 10% of partner-sourced invoicing |
| 5100 | Hosting | About 3% of recurring billings |
| 6100 | Sales Commission Expense | Employee commission on credited ARR |
| 6200 | Wages | Workday payslip gross, by department |
| 6300 | Benefits | 22% employer load on gross |
| 6400 | Marketing Programs | Campaign spend |
| 6500 | Software | Internal tools, per employee |
| 6600 | Facilities | Per employee |
| 6700 | Professional Services | Legal and audit |
| 6800 | Travel | GTM roles |

Monthly pattern for a standard subscription billed in the service month: debit AR, credit revenue; later debit cash, credit AR. Early cancel: credit memo debits revenue contra or reverses remaining deferred, and credits AR. Partner-sourced invoice: debit 5000, credit AP, for 10% of the invoice; the next month debit AP, credit cash. Employee commission posts to 6100 and 2300 from `quota_credit` and `commission_earning`. Payroll journals match Workday payslips. The accepted rules are [[docs/adr/0008-harborline-source-model]].

About 15% of customers prepay annually. That invoice debits AR for the annual amount and credits deferred revenue. Each service month debits deferred revenue and credits revenue for one twelfth. Those customers are what make the month-end deferred-revenue waterfall visible. Everyone else is invoiced in the service month: debit AR, credit revenue, with no lingering deferred balance. The 15% prepay slice sits on top of the irregular term mix. A customer can have a 12-month term and still prepay it.

### Raw extracts the large run would add

`catalog.json` lists only `raw/` tables. `meta/` stays the answer key.

```text
raw/workday/worker.parquet
raw/workday/payslip.parquet
raw/salesforce/account.parquet
raw/salesforce/contact.parquet
raw/salesforce/campaign.parquet
raw/salesforce/inquiry.parquet
raw/salesforce/lead.parquet
raw/salesforce/distribution.parquet
raw/salesforce/opportunity.parquet
raw/salesforce/opportunity_history.parquet
raw/salesforce/booking.parquet
raw/salesforce/quota_credit.parquet
raw/salesforce/commission_earning.parquet
raw/salesforce/contract.parquet
raw/salesforce/subscription.parquet
raw/salesforce/product.parquet
raw/salesforce/case.parquet
raw/web/event/year=YYYY/month=MM/event.parquet
raw/netsuite/customer.parquet
raw/netsuite/item.parquet
raw/netsuite/invoice.parquet
raw/netsuite/invoice_line.parquet
raw/netsuite/payment.parquet
raw/netsuite/credit_memo.parquet
raw/netsuite/vendor.parquet
raw/netsuite/vendor_bill.parquet
raw/netsuite/vendor_bill_line.parquet
raw/netsuite/gl_account.parquet
raw/netsuite/journal_entry.parquet
raw/netsuite/journal_line.parquet
```

`case.parquet` is one row per support case: account, contact, CSR owner, opened date, closed date. The GL table is `gl_account` so it does not share a name with the Salesforce customer account. Web events are hive-partitioned by month so a student laptop can generate and query them in slices.

### What rbt builds later

`cds-world` does not write the mart. A later rbt project reads the raw sources and builds, roughly:

- Dimensions: date, employee, account, partner, product, campaign, stage.
- Facts: web event, inquiry, lead, opportunity stage, booking, subscription-month MRR, invoice line, revenue journal, commission.

The MRR fact is a transform over subscription start and end. Its bridge categories are new, expansion, renewal (flat), contraction, and churn. Students then reconcile bookings, MRR, billings, recognized revenue, and cash.

## Artifacts (optional)

Stock math, annual churn only, retention factor `r = 1 - 0.20/12` per month. New logos per month are constant inside each span and solve `A_n = A_0 * r^n + N * (1 - r^n) / (1 - r)`.

- 6,500 → 8,000 over 12 months gives N = 245.2. Walk: end 8,000, new 2,943, churn 1,443.
- 8,000 → 15,000 over 36 months gives N = 390.3. Walk: end 15,000, new 14,052, churn 7,052.
- All-time logos ≈ 6,500 + 2,943 + 14,052 = 23,495.

## Recommendations (optional — not a decision)

Accepted in [[docs/adr/0008-harborline-source-model]], including the partner share, the single velocity segment, the stage names, the funnel rates, and the flagship product names.

## Open questions / edge cases

None for this source model. Mismatch strength remains open on [[docs/plans/initial-architecture]].

## Related

- [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [[docs/adr/0004-b2b-saas-company]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
- [[docs/adr/0008-harborline-source-model]]
