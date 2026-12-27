---
tags: [plan, architecture]
node_type: plan
status: in_progress
aliases: [architecture-plan]
---
# Initial architecture

## Status

in_progress

## Intent

Record the planning rounds that turn [[docs/goals/corporate-data-playground]] into a workspace we can implement. Decisions that are accepted move to `docs/adr/`. Open items stay here until a later round settles them.

## Backlog

- [ ] Choose how strong the realistic mismatches are (missing keys, renamed fields, late records)
- [ ] Decide whether rustbrain stays a single brain or enables Cargo SubBrains
- [ ] Salesforce, NetSuite, and Workday facades
- [ ] Simulated feature → develop → main inside the Developer IDE

## In Progress

- [/] Later Harborline lessons, each added to `curriculum/harborline/lessons/` as they are taught. Lesson 3 is in. Partner fees, commissions, and cash are still ahead

## QA

- [?] 

## Done

- [x] Initialize rustbrain (`rustbrain setup --yes`)
- [x] Accept [[docs/adr/0001-cargo-workspace-from-the-start]]
- [x] Accept [[docs/adr/0002-queryable-warehouse-and-facade-apps]]
- [x] Accept [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [x] Accept [[docs/adr/0004-b2b-saas-company]]
- [x] Accept [[docs/adr/0005-on-disk-run-directory]]
- [x] Accept [[docs/adr/0006-datafusion-and-rbt]]
- [x] Accept [[docs/adr/0007-axum-server-rendered-html]]
- [x] Create the empty workspace members from [[docs/adr/0001-cargo-workspace-from-the-start]]
- [x] `cds-world` writes a tiny Harborline company to a run directory. See [[docs/concepts/run-directory]]
- [x] Accept [[docs/adr/0008-harborline-source-model]]
- [x] `generate --world harborline` writes that source model. The tiny company stays the default of `generate`
- [x] Accept [[docs/adr/0009-harborline-warehouse-layout]]. `generate` writes only the full company to `runs/harborline`
- [x] `cds-snowflake` serves the workbench on port 8101: database tree, SQL tab, and results
- [x] Accept [[docs/adr/0010-contacts-carry-commercial-status]]. Contacts carry `contact_type`. Partners are Salesforce accounts
- [x] Accept [[docs/adr/0011-accounts-keep-history]]. Lesson 1 is people and account history: `dim_employee`, `dim_user`, `dim_contact`, `tf_account`, `dim_account`
- [x] Accept [[docs/adr/0012-opportunities-quote-products]]. Lesson 2 is the product, the calendar, and the opportunity: `dim_product`, `dim_date`, `tf_opportunity`, `fct_opportunity`, `fct_opportunity_line`, `fct_opportunity_stage`
- [x] Accept [[docs/adr/0013-developer-ide]]. The Developer IDE on port 8106 is the student's home screen. One menu, the lesson in the middle, SQL on the right. Snowflake stays the warehouse.
- [x] `corp-data-sim ide` serves `cds-ide`: one collapsible menu, lesson pane, SQL pane, textarea save, rbt output, link to Snowflake
- [x] Lessons 1 and 2 are pebbles. Start writes a skeleton once. Apply fills one `-- TODO:` line. The next pebble opens when that file has no TODO line left. See [[docs/adr/0013-developer-ide]]
- [x] Accept [[docs/adr/0014-lesson-steps]]. Progress is the lesson files. A pebble can contain ordered steps. Tutorial mode highlights the current step and can insert a comment hint.
- [x] Accept [[docs/adr/0015-curriculum-directories]]. A curriculum is `curriculum/<name>/`, with `lessons/NN` and `project/` inside it.
- [x] Accept [[docs/adr/0016-alpine-and-htmx]]. `/` is the landing page, `/{curriculum}/` lists lessons, and `/{curriculum}/lessons/NN` is the workspace. Alpine.js and HTMX are vendored.
- [x] Accept [[docs/adr/0017-lesson-git-and-marts]]. A lesson has `hbl_lessonNN_dev_mart` and `hbl_lessonNN_prod_mart`. The Developer IDE simulates a feature branch, one commit ritual per pebble, and a dev to prod release. Company-level feature → develop → main stays in the backlog.
- [x] Accept [[docs/adr/0018-subscriptions-arr-and-asc-606]]. Lesson 3 is `dim_subscription`, `fct_arr_month`, and `fct_revenue_month`

## Cancelled

- [~] 

## Blocked

- [!] 

## Priority / order

1. Finish the open decisions in Backlog.
2. Implement the first simulation inside the workspace.

## Out of scope

- Vendor wire protocols

## Related

- [[docs/goals/corporate-data-playground]]
- [[docs/adr/0001-cargo-workspace-from-the-start]]
- [[docs/adr/0002-queryable-warehouse-and-facade-apps]]
- [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [[docs/adr/0004-b2b-saas-company]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/analysis/sql-engine-and-transform-runner-2026-11-26]]
- [[docs/adr/0006-datafusion-and-rbt]]
- [[docs/adr/0007-axum-server-rendered-html]]
- [[docs/concepts/run-directory]]
- [[docs/analysis/harborline-data-model-2026-11-26]]
- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/adr/0010-contacts-carry-commercial-status]]
- [[docs/adr/0017-lesson-git-and-marts]]
