---
tags: [adr, data, generator, harborline, curriculum]
node_type: adr
aliases: [people-and-accounts]
---
# ADR-0011: Accounts keep history

## Status

Accepted (2026-11-26). Opportunity lines, the open pipeline, and the product's NetSuite item id are [[docs/adr/0012-opportunities-quote-products]]. Curriculum directories are [[docs/adr/0015-curriculum-directories]]. The lesson database named in the decision is the earlier single name. The two lesson marts are [[docs/adr/0017-lesson-git-and-marts]].

## Context

[[docs/adr/0010-contacts-carry-commercial-status]] put commercial status on the account and made a partner a Salesforce account. Lesson 1 is where a student meets people and accounts. A current-only account hides the path from prospect to customer to churn, and it hides a CAM change. Salesforce users and NetSuite customers are separate objects from Workday workers, and a leaver or a churned customer stays in the source with a status.

The ingest is the full company from lesson 1 onward. Later lessons add stage, transform, mart, and reporting models. They do not rewrite the source files.

## Decision

Salesforce `account` is one row per version. `created_date` is the day that version became true. The extract has no `is_valid_from` or `is_valid_to`. `tf_account` sets `is_valid_from` to `created_date`, `is_valid_to` to the next version's `created_date`, and `is_active_row` to true when `is_valid_to` is null. `dim_account` passes those columns through. Its grain is `account_id` plus `is_valid_from`. The current row is the one with a null `is_valid_to`.

Same-day changes collapse to the end of that day. Churn outranks a CAM change, which outranks becoming a customer. A funnel account is created on the first of the month and becomes a customer on the close date, so those are two versions. An opening customer is a customer from the first row. A CAM change on a later renewal is another customer version. Churn uses the last subscription end date and keeps the last CAM. Contact, employee, and user are one current row each. `contact_type` is the current relationship. Account history carries `account_type`.

The CAM on an account version is `cam_user_id`, a Salesforce user id. Prospects and partners have none. `dim_account` resolves `cam_employee_key` by joining `dim_user` to the Workday worker. A churned customer keeps that user id after the user is `deactivated`.

Salesforce `user` has `user_id` and `worker_id`. The user ids already stamped on opportunities, campaigns, and cases are the same ids. Engineering and HR have no Salesforce user. Everyone else on the roster does, including former SDRs.

Workday `worker.status` and Salesforce `user.status` are `active` or `deactivated`. A leaver stays in both tables. NetSuite `customer.status` is `active` while the account is a live customer and `deactivated` when it has churned. NetSuite `customer.external_id` is the Salesforce `account_id`. The account version stores the other direction as `netsuite_customer_id`, empty on a prospect version and on a partner. NetSuite `vendor.external_id` is the partner's Salesforce account id, empty for an operating vendor such as Pike Cloud. The account version stores `netsuite_vendor_id` on a partner only. Vendor `status` stays `active`. `partner_id` on the customer, the vendor, and the opportunity remains the `PRT-` id used for referral-fee bills.

A customer has a customer id. A partner has a vendor id. A prospect has neither. Both ids sit on `dim_account`. There is one account dimension.

No source row is deleted. Churn and termination are status changes. When identifying info is removed, `name` and contact name and email are overwritten with `DELETED` on every version and on the NetSuite customer. Ids, keys, amounts, statuses, and types stay. The generator does that for churned accounts whose index is divisible by 200, without drawing a random number.

Lesson 1 staging is `stg_sfdc_account`, `stg_sfdc_contact`, `stg_sfdc_user`, and `stg_workday_worker`. The student builds `dim_employee`, `dim_user`, `dim_contact`, `tf_account`, and `dim_account`. NetSuite customer and vendor stay in bronze for inspection. The answer key is `curriculum/harborline`. The exercise writes `hbl_lesson_prod_mart_01` and is not pre-materialized. `project run` publishes `stage`, `transform`, and `mart`.

## Alternatives considered

- Store `is_valid_from` and `is_valid_to` in the account extract. The student would not see where a type 2 dimension comes from.
- One current account row, with history deferred to a later lesson. The first dimension would teach a shape the warehouse then has to replace.
- A separate `dim_customer` for the NetSuite id. The business is still one account, and the id is an attribute of a version.
- Delete churned customers and terminated workers. The books and the opportunity history would point at missing keys.

## Consequences

- Regenerating `runs/harborline` replaces the one-row account extract with version rows, adds `user.parquet`, and adds `external_id` and `status` on NetSuite customer and vendor. `cam_worker_id` becomes `cam_user_id`.
- Account `created_date` for a funnel logo is the first of the month. The upsell filter compares that month, so the random stream and the journal totals stay comparable.
- `dim_account.account_key` is not unique. Tests use the pair `account_key`, `is_valid_from`.
- The partner key joins the current partner version so history does not fan out. A dimension still cannot `ref` itself. The join target is `tf_account`.

## Related

- [[docs/adr/0010-contacts-carry-commercial-status]]
- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
