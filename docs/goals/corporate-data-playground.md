---
tags: [goal, playground, students]
node_type: goal
aliases: [project-goal]
---
# Corporate data playground

A local playground where students of data engineering and data analysis work with realistic corporate data across realistic systems.

## Goals

- Simulate Snowflake, dbt, NetSuite ERP, Workday, and Salesforce as separate localhost systems.
- Generate one fictional company and project it into each source system.
- Land raw, source-shaped extracts in the warehouse so students can query them and integrate them with dbt.
- Give each system a browser UI on its own localhost port. Snowflake's UI shows the databases, schemas, and tables, and can run SQL.
- The student's browser opens on a landing page, then a curriculum, then the Developer IDE. The lesson and the SQL editor share one menu and sit side by side. See [[docs/adr/0013-developer-ide]] and [[docs/adr/0016-alpine-and-htmx]].
- A lesson push publishes `hbl_lessonNN_dev_mart`. The prod release publishes `hbl_lessonNN_prod_mart`. See [[docs/adr/0017-lesson-git-and-marts]].
- Keep the fake-data generator separate from the simulations. See [[docs/adr/0001-cargo-workspace-from-the-start]].

## Non-goals

- Cloning vendor wire protocols or staying compatible with official clients. See [[docs/adr/0002-queryable-warehouse-and-facade-apps]].
- Shipping a pre-integrated star schema as generator output. See [[docs/adr/0003-one-company-with-source-shaped-extracts]].
- Multi-tenant hosting, authentication, or production-grade security.
- Replacing real Snowflake, dbt, NetSuite, Workday, or Salesforce.

Hub: [[readme]]

## Decisions

- [[docs/adr/0001-cargo-workspace-from-the-start]]
- [[docs/adr/0002-queryable-warehouse-and-facade-apps]]
- [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [[docs/adr/0004-b2b-saas-company]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/adr/0006-datafusion-and-rbt]]
- [[docs/adr/0007-axum-server-rendered-html]]
- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/adr/0013-developer-ide]]
- [[docs/adr/0014-lesson-steps]]
- [[docs/adr/0015-curriculum-directories]]
- [[docs/adr/0016-alpine-and-htmx]]
- [[docs/adr/0017-lesson-git-and-marts]]
