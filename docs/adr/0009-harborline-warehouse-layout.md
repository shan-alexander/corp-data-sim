---
tags: [adr, snowflake, curriculum, warehouse]
node_type: adr
aliases: [warehouse-layout, lesson-marts]
---
# ADR-0009: Harborline warehouse layout

## Status

Accepted (2026-11-26). The training UI named under Lessons is [[docs/adr/0013-developer-ide]]. Curriculum directories are [[docs/adr/0015-curriculum-directories]]. Lesson databases are `hbl_lessonNN_dev_mart` and `hbl_lessonNN_prod_mart`, and the lesson git flow is [[docs/adr/0017-lesson-git-and-marts]].

## Context

[[docs/adr/0008-harborline-source-model]] generated Harborline's source extracts and left the warehouse names and the student exercises open. The 12-employee proof was still the default of `generate`. It is noise next to the full company.

Students model and analyze one shared bronze. They do not learn ingestion in this curriculum. A later curriculum can simulate Spark or Beam. This one starts from tables that already exist.

The finished rbt project and the lesson exercises have to land in different databases. A lesson such as "build the opportunity models" needs a place the student can fill, reset, and retake, while the finished mart stays intact.

## Decision

`generate` writes the full Harborline company. The default directory is `runs/harborline`. There is no tiny company. `--seed`, `--divisor`, and `--months` still scale that same generator. Divisor 1 and 48 months is the full company.

Files stay under `raw/` and `meta/` as in [[docs/concepts/run-directory]]. `catalog.json` is the logical warehouse. `meta/` stays out of the catalog.

### Databases

| Database | Role |
| --- | --- |
| `hbl_analytics_prod_ingest` | The one bronze. Every lesson reads it. |
| `hbl_analytics_dev_mart` | Mart built from the `develop` branch. |
| `hbl_analytics_prod_mart` | Mart built from `main`. The finished project in `curriculum/harborline/` materializes here. |
| `hbl_lesson_prod_mart_NN` | One database per lesson. `NN` is the lesson number, two digits (`01`, `13`). |

Ingest schemas are `sfdc`, `netsuite`, `workday`, and `web`. Bronze table names stay the source names (`account`, `invoice`, `event`). There is one ingest database, not a copy per lesson.

`hbl_analytics_dev_mart`, `hbl_analytics_prod_mart`, and each lesson database use the same schemas, in this order: `stage`, `transform`, `mart`, `viz`, `report`.

rbt model directories may be named `staging`. The schema name is `stage`.

Table prefixes:

| Schema | Prefix |
| --- | --- |
| `stage` | `stg_` |
| `transform` | `tf_` |
| `mart` | `dim_` and `fct_` |
| `viz` | `obt_` |
| `report` | `rpt_` |

`viz` holds one-big-table models built from the dim/fact mart. `report` holds ad hoc analysis.

Git, once the training UI simulates it: a feature branch merges to `develop`, which builds `hbl_analytics_dev_mart`. `develop` merges to `main`, which builds `hbl_analytics_prod_mart`.

### Lessons

`corp-data-sim lesson reset NN` puts `hbl_lesson_prod_mart_NN` back to the start of that module. It deletes `lessons/NN/` in the run directory and rewrites that database as the five empty schemas. It does not touch ingest or the other marts. The student then builds into that database. Reset is how they retake the module.

Lesson table files live under `lessons/NN/`. Example names, once models exist: `hbl_lesson_prod_mart_01.stage.stg_sfdc_opportunities`, `hbl_lesson_prod_mart_03.transform.tf_opportunities`, `hbl_lesson_prod_mart_13.mart.fct_arr`.

The training UI comes later. It is a module list with a brief, hidden hints the student clicks to reveal, an editor, and the simulated feature → develop → main flow. It is not a SCORM package. This decision only reserves the databases and the reset command so that UI has a place to write.

### Snowflake

`cds-snowflake` is the first simulation. It is an axum workbench over DataFusion, bound to `127.0.0.1:8101`. It loads `catalog.json` from the run at startup. A collapsible database tree occupies about 15% of the viewport and can be resized. The SQL editor is a permanent tab. Opening a table adds a closable tab with the first 200 rows. Query results render under the editor.

Ports for the other processes: orchestrator `8100`, dbt `8102`, NetSuite `8103`, Workday `8104`, Salesforce `8105`.

The worksheet's default context is `hbl_analytics_prod_ingest.sfdc`.

## Alternatives considered

- A `curriculum` schema inside the prod mart for the finished project. The finished project is prod. Lessons get their own databases instead.
- A new bronze database per lesson. Ingest is large and shared. Lessons differ in models, not in source rows.
- Keeping the 12-employee generator as the test fixture. The scaled `--divisor` and `--months` run is the fixture.

## Consequences

- This supersedes the tiny-proof default and the `runs/harborline-full` path in [[docs/adr/0008-harborline-source-model]], and the tiny-fixture sentence in [[docs/adr/0003-one-company-with-source-shaped-extracts]].
- Snowflake shows empty mart schemas until rbt writes tables.
- A running Snowflake process does not see a lesson reset until it is started again.
- Ingestion tooling is a different curriculum.
- See [[docs/adr/0006-datafusion-and-rbt]] and [[docs/concepts/run-directory]].

## Related

- [[docs/adr/0002-queryable-warehouse-and-facade-apps]]
- [[docs/adr/0003-one-company-with-source-shaped-extracts]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/adr/0006-datafusion-and-rbt]]
- [[docs/adr/0007-axum-server-rendered-html]]
- [[docs/adr/0008-harborline-source-model]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
