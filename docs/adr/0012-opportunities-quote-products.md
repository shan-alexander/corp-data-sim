---
tags: [adr, data, generator, harborline, curriculum]
node_type: adr
aliases: [opportunities-and-products]
---
# ADR-0012: Opportunities quote products

## Status

Accepted (2026-11-26). Curriculum directories are [[docs/adr/0015-curriculum-directories]]. The lesson database named in the decision is the earlier single name. The two lesson marts are [[docs/adr/0017-lesson-git-and-marts]]. Subscriptions, ARR, and ASC 606 are [[docs/adr/0018-subscriptions-arr-and-asc-606]].

## Context

[[docs/adr/0011-accounts-keep-history]] made `dim_account` a type 2 dimension. That history earns its place when a fact joins the version that was true on a date. The first fact is the opportunity. A won Harborline deal is a stack of products, and those lines were only on the subscription. The pipeline at 2026-12-31 was empty, because every opportunity that did not win was Closed Lost and the month closes on the 15th. Stage history could also start before the account existed: a funnel account is created on the 1st, and the old stage dates walked backward from the 15th.

Lesson 2 is where a student meets a type 1 dimension, a generated calendar, an as-of join, a second `LEAD`, and a fact that can disagree with its lines on purpose.

## Decision

Lesson 2 builds `dim_product`, `dim_date`, `tf_opportunity`, `fct_opportunity`, `fct_opportunity_line`, and `fct_opportunity_stage` in `curriculum/harborline`. The exercise is `curriculum/lessons/02`. It writes `hbl_lesson_prod_mart_02` and is not pre-materialized. Lesson 1 models are already in that project, so the student can `ref` `dim_account` and `dim_user`.

`dim_product` is type 1. Salesforce `product` gains `netsuite_item_id` (`NS-ITEM-…`), the same id already on the NetSuite item. The product crosswalk stays in `meta/`.

`dim_date` is generated in SQL from 2018-01-01 through 2027-12-31. `date_key` is the ISO string so it joins `close_date`. No source system owns the calendar.

`fct_opportunity` is one row per opportunity. It joins `dim_account` on `close_date`: `is_valid_from` on or before that day, and `is_valid_to` null or after that day. An open deal uses its expected close, so the match is the prospect version. A win on its close date matches the customer version that starts that day. The prospect version ends that day and does not match. Owner and sourced-by are two roles of `dim_user`. A historical new logo can point at a deactivated SDR. `partner_account_id` is the partner's Salesforce account id and is joined as of the same date. `partner_id` stays the `PRT-` vendor id used on referral-fee bills.

`fct_opportunity_line` is one row per quoted product on a Closed Won deal. Quantity is 1. `amount_cents` is monthly price times term. New logos and upsells have a header amount equal to the sum of the lines, which is TCV. A renewal header is the greater of TCV and ARR, so a term shorter than 12 months has a header above the line sum. Lost and open deals have no lines. The lines are written from the product stack the generator already chose. They do not draw a new random number.

`fct_opportunity_stage` is one row from `opportunity_history`. `exited_date` is `LEAD(entered_date)` in stage order. The current stage has a null exit. Stage dates are spaced from the later of the account's first day and 25 days before close, through the close date. An open deal's history stops on the as-of date. The opportunity's `created_date` is the first of those dates.

After the month loop, prospects created in the last three months that never received an opportunity are sampled with `account_idx % 17`. That sample becomes an open New opportunity. The stage is `(account_idx % 5) + 1`. The amount sits in the same band as a lost deal. The expected close is the 15th of one, two, or three months after the as-of date. The owner is an employed SDR chosen from the roster without a new random draw. There is no booking, contract, subscription, invoice, or journal for that deal.

`probability_percent` and `forecast_category` are functions of the stage. Weighted pipeline is `amount_cents * probability_percent / 100` on the open rows.

Opening customers keep their contracts and subscriptions and have no originating opportunity. Those logos were already customers on 2022-06-15. Renewals and upsells after the window opens do have opportunities.

An account overwritten with `DELETED` can still have its old name inside the opportunity name. The erasure covers the account and the contact.

The journal totals are unchanged. This pass adds no `random_range` on the customer or opportunity path.

## Alternatives considered

- Leave the pipeline empty at year end. The as-of join would only ever see closed deals, and a prospect version would show up only on Closed Lost.
- Put line items on lost and open deals. Those amounts are a sales guess, and inventing products for them would pretend a quote existed.
- Force the renewal header down to TCV. The booking already stores TCV and ARR separately. The gap is the lesson.
- Store `is_valid_from` on the opportunity. The student would skip the join that lesson 1 prepared.
- Fire a CAM so account history shows a CAM change. That draws a new worker and moves the random stream, which moves the journal.

## Consequences

- Regenerating `runs/harborline` adds `opportunity_line.parquet`, `created_date`, `partner_account_id`, `probability_percent`, and `forecast_category` on the opportunity, `netsuite_item_id` on the product, open opportunities, and stage dates that stay inside the account's life.
- `project run` publishes the lesson 2 models into `hbl_analytics_prod_mart` next to the lesson 1 models. Restart Snowflake after that run.
- From this point the student-facing rule stands. Later lessons add models. They do not rewrite these source files. A feedback pass on this lesson can still change the extracts, because the curriculum is not published yet.

## Related

- [[docs/adr/0011-accounts-keep-history]]
- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
