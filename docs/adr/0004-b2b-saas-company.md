---
tags: [adr, data, company]
node_type: adr
aliases: [b2b-saas, fictional-company]
---
# ADR-0004: B2B SaaS company

## Status

Accepted (2026-11-26)

## Context

[[docs/adr/0003-one-company-with-source-shaped-extracts]] says the generator builds one fictional company. The industry decides which source system is deep and which tables students meet first.

## Decision

The company is a **B2B SaaS** business.

- Headcount is a few hundred employees. Workday holds them.
- Revenue is subscriptions plus a short professional-services arm.
- Salesforce holds accounts, contacts, and opportunities.
- NetSuite holds customers, invoices, and payments. Inventory and manufacturing are not the center of the model.
- Exact headcount, customer count, and history length stay generator parameters. They are not fixed in this decision.

## Alternatives considered

- A regional distributor, with items, purchase orders, and inventory at the center.
- A professional services firm, with projects and timesheets at the center.

## Consequences

- The first schemas to design are employees, accounts, opportunities, subscriptions, invoices, and payments.
- Item masters and warehouse inventory can wait.
- See [[docs/goals/corporate-data-playground]] and [[docs/adr/0005-on-disk-run-directory]].
