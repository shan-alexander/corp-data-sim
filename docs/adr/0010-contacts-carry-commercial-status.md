---
tags: [adr, data, generator, harborline, curriculum]
node_type: adr
aliases: [contact-status]
---
# ADR-0010: Contacts carry commercial status

## Status

Accepted (2026-11-26). Account history, Salesforce users, and active/deactivated status are [[docs/adr/0011-accounts-keep-history]]. Curriculum directories are [[docs/adr/0015-curriculum-directories]]. The lesson database named in the decision is the earlier single name. The two lesson marts are [[docs/adr/0017-lesson-git-and-marts]].

## Context

[[docs/adr/0008-harborline-source-model]] and [[docs/analysis/harborline-data-model-2026-11-26]] described a Salesforce `lead` object and a `distribution` event that assigned that lead to an SDR. Lesson 1 of the Harborline mart builds `dim_account`, and that dimension needs a person and an employee. A separate lead table splits one person across two objects before the student has a reason to integrate them.

A partner is also a business, not only an accounts-payable vendor. The account dimension has to point at the partner that sourced a customer. That pointer has to be a real Salesforce account, or the self-key is invented in the mart.

## Decision

Salesforce has no `lead` table and no `distribution` table. A contact has `contact_type`: `contact`, `lead`, `customer`, or `churned_customer`.

The account is the business. It has `account_type`: `prospect`, `customer`, `churned_customer`, or `partner`. Commercial status lives on the account because churn and "customer" describe the business, and a partner platform is an account. The primary contact's `contact_type` mirrors that account (`lead` for a prospect, `customer`, or `churned_customer`). People at a partner account, and any extra person on a customer account, are `contact`.

`account` carries three relationship keys:

- `primary_contact_id`, the contact who is the account's primary person.
- `cam_worker_id`, the Workday worker id of the customer account manager. Null for a prospect or a partner. A churned customer keeps the last CAM.
- `partner_account_id`, another `account_id` when the customer was acquired through a partner platform. Null when the customer came direct, and null on the partner's own account.

Some customer accounts have a second, non-primary contact so "primary" is a property a student can test. That second person is deterministic and does not draw from the funnel's random stream.

`opportunity.partner_id` stays the partner vendor id (`PRT-####`) used for referral-fee bills. It is not the Salesforce account id. About 10% of new-logo opportunities still change owner. `sourced_by_user_id` keeps the first SDR. Quota and commission follow the closer. That no longer needs a distribution row.

Lesson 1 is the first slice of `curriculum/harborline`. It materializes `dim_employee`, `dim_contact`, and `dim_account` into `hbl_analytics_prod_mart`. The lesson starter is `curriculum/lessons/01` and writes `hbl_lesson_prod_mart_01`. Later lessons extend the same project. This decision does not build them.

## Alternatives considered

- Keep `lead` as its own extract and teach the integration in the dimension. The student would meet two objects for one person in the first lesson.
- Put partner, customer, and churn only on `contact_type`. A partner platform would have no account type, and churn would look like a property of a person.
- Point `partner_account_id` at the `PRT-` vendor id. The self-key would not match `account_id`.

## Consequences

- Regenerating `runs/harborline` drops `lead.parquet` and `distribution.parquet` and changes the account and contact columns. A catalog rewrite is not enough.
- Partner accounts are created before the month loop and do not consume random numbers. Journal totals stay comparable. Salesforce ids and company-name suffixes shift by the partner count.
- `dim_account` joins `dim_contact` and `dim_employee`. The partner key is a self-join of the account staging model, because a dimension cannot `ref` itself.
- See [[docs/adr/0009-harborline-warehouse-layout]] and [[docs/concepts/run-directory]].

## Related

- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/adr/0011-accounts-keep-history]]
- [[docs/analysis/harborline-data-model-2026-11-26]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
