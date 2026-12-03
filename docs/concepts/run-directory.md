---
tags: [concept, generator, parquet]
node_type: concept
aliases: [run-layout]
---
# Run directory

A generated company is one directory, as decided in [[docs/adr/0005-on-disk-run-directory]]. `cds-world` writes it. The logical warehouse names are [[docs/adr/0009-harborline-warehouse-layout]].

`generate` writes the full Harborline company to `runs/harborline`. The window is 2023-01-01 through 2026-12-31. `--divisor` and `--months` scale that same generator. Divisor 1 and 48 months is the full company. Seed 7 is the default.

```text
<run>/
  catalog.json
  meta/profile.json
  meta/summary.json
  meta/crosswalk_account.parquet
  meta/crosswalk_employee.parquet
  meta/crosswalk_product.parquet
  meta/crosswalk_revenue.parquet
  raw/workday/
  raw/salesforce/
  raw/netsuite/
  raw/web/event/year=YYYY/month=MM/part-000.parquet
  lessons/NN/
```

`catalog.json` is what Snowflake loads. Paths use `/` and are relative to the run directory. `meta/` is the generator's answer key and is not a warehouse database. A Salesforce account id is not a NetSuite customer id. The GL table is `gl_account` so it does not share a name with the Salesforce account.

The catalog databases are `hbl_analytics_prod_ingest`, `hbl_analytics_dev_mart`, and `hbl_analytics_prod_mart`. Ingest schemas are `sfdc`, `netsuite`, `workday`, and `web`. The file tree stays under `raw/`; the catalog renames `raw/salesforce` to `sfdc`. Mart schemas are `stage`, `transform`, `mart`, `viz`, and `report`. `project run` fills `stage`, `transform`, and `mart` from `curriculum/harborline/project` and registers those Parquet files. Web events are the directory `raw/web/event`, with hive partitions `year` and `month`.

Salesforce has no lead object. A contact has `contact_type`, and an account has `account_type`, including `partner`. See [[docs/adr/0010-contacts-carry-commercial-status]]. Account history, the Salesforce user, and `active` / `deactivated` status are [[docs/adr/0011-accounts-keep-history]]. Opportunity lines, the open pipeline, stage dates, and `netsuite_item_id` on the product are [[docs/adr/0012-opportunities-quote-products]]. The ingest stays put for the lessons. Later lessons add models.

`lesson reset NN` adds `hbl_lessonNN_dev_mart` and `hbl_lessonNN_prod_mart`, and an empty `lessons/NN/` directory. Reset deletes that directory and restores the empty schemas. It does not copy bronze. Student SQL stays in `curriculum/harborline/lessons/NN`. Push publishes the dev mart. The prod release publishes the prod mart. See [[docs/adr/0017-lesson-git-and-marts]]. The Developer IDE in [[docs/adr/0013-developer-ide]] reads that directory and writes nothing into the run except what `rbt run` materializes. A curriculum's layout is [[docs/adr/0015-curriculum-directories]].

Ids are readable stand-ins (`SF-ACC-000001`, `WD00001`, `NS-INV-00000001`), not vendor-shaped 18-character keys. Money columns are integer cents.

Mismatch knobs (missing keys, renamed fields, late records) are not implemented yet. See [[docs/plans/initial-architecture]].

## Related

- [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [[docs/adr/0004-b2b-saas-company]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/adr/0006-datafusion-and-rbt]]
- [[docs/adr/0008-harborline-source-model]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/adr/0010-contacts-carry-commercial-status]]
- [[docs/adr/0011-accounts-keep-history]]
- [[docs/adr/0012-opportunities-quote-products]]
- [[docs/adr/0013-developer-ide]]
