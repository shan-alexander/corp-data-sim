# corp-data-sim

Local playground that simulates a corporate data environment for students learning data engineering and data analysis.

The simulated systems are Snowflake, dbt, NetSuite ERP, Workday, and Salesforce. Each UI binds to its own localhost port. A fake-data generator builds one fictional company. Operational systems keep their own records and keys. Snowflake holds raw extracts of those systems. Students query the warehouse and use dbt to integrate the extracts.

The design notes live in `docs/`:

- [Goal](docs/goals/corporate-data-playground.md)
- [ADR-0001: Cargo workspace from the start](docs/adr/0001-cargo-workspace-from-the-start.md)
- [ADR-0002: Queryable warehouse and facade apps](docs/adr/0002-queryable-warehouse-and-facade-apps.md)
- [ADR-0003: One company with source-shaped extracts](docs/adr/0003-one-company-with-source-shaped-extracts.md)
- [ADR-0004: B2B SaaS company](docs/adr/0004-b2b-saas-company.md)
- [ADR-0005: On-disk run directory](docs/adr/0005-on-disk-run-directory.md)
- [ADR-0006: DataFusion and rbt-datalake](docs/adr/0006-datafusion-and-rbt.md)
- [ADR-0007: axum and server-rendered HTML](docs/adr/0007-axum-server-rendered-html.md)
- [ADR-0008: Harborline source model](docs/adr/0008-harborline-source-model.md)
- [ADR-0009: Harborline warehouse layout](docs/adr/0009-harborline-warehouse-layout.md)
- [ADR-0010: Contacts carry commercial status](docs/adr/0010-contacts-carry-commercial-status.md)
- [ADR-0011: Accounts keep history](docs/adr/0011-accounts-keep-history.md)
- [ADR-0012: Opportunities quote products](docs/adr/0012-opportunities-quote-products.md)
- [ADR-0013: Developer IDE](docs/adr/0013-developer-ide.md)

## Generate a company

```text
cargo run --release -p corp-data-sim -- generate
```

That writes Harborline to `runs/harborline`: four years of logos, the sales funnel, contracts, NetSuite invoices and expenses, Workday payroll, and sales-rep commissions. `--out`, `--seed`, `--divisor`, and `--months` scale the same run. The layout is [docs/concepts/run-directory.md](docs/concepts/run-directory.md).

## Open the lesson

The Developer IDE listens on `http://127.0.0.1:8106` ([ADR-0013](docs/adr/0013-developer-ide.md), [ADR-0016](docs/adr/0016-alpine-and-htmx.md)). `/` is the landing page. Harborline's lessons are `http://127.0.0.1:8106/harborline/`. A lesson is `http://127.0.0.1:8106/harborline/lessons/01`. Inside a lesson, one menu on the left lists the pebbles and the SQL files, and it collapses to a sliver. The lesson stays in the middle pane. The SQL editor stays in the right pane. Snowflake stays the warehouse.

```text
cargo run --release -p corp-data-sim -- ide
```

## Query it

```text
cargo run --release -p corp-data-sim -- snowflake
```

Snowflake listens on `http://127.0.0.1:8101`. The page is a database tree, a SQL tab, and a results pane. The bronze database is `hbl_analytics_prod_ingest`. The editor opens in `hbl_analytics_prod_ingest.sfdc`. Lesson briefs stay in the Developer IDE.

`lesson reset N` empties `hbl_lessonNN_dev_mart` and `hbl_lessonNN_prod_mart` so a module can be retaken. The SQL in `curriculum/harborline/lessons/` stays. Restart Snowflake after a reset to reload the catalog.

## Build the prod mart

```text
cargo install rbt-datalake --version 0.13.0
cargo run -p corp-data-sim -- project run
```

`project run` executes `curriculum/harborline/project` with rbt and registers the Parquet under `hbl_analytics_prod_mart` in `stage`, `transform`, and `mart`. Lesson 1 writes `dim_employee`, `dim_user`, `dim_contact`, `tf_account`, and `dim_account`, as five pebbles in one project. Lesson 2 adds `dim_product`, `dim_date`, `tf_opportunity`, `fct_opportunity`, `fct_opportunity_line`, and `fct_opportunity_stage`. Lesson 3 adds `dim_subscription`, `fct_arr_month`, and `fct_revenue_month`. The exercises are `curriculum/harborline/lessons/01`, `curriculum/harborline/lessons/02`, and `curriculum/harborline/lessons/03`. Restart Snowflake after a project run to reload the catalog.

## Layout

Cargo workspace. `cargo run -p corp-data-sim` starts the orchestrator.

| Crate | Role |
| --- | --- |
| `crates/corp-data-sim` | Orchestrator binary |
| `crates/cds-world` | Company model and fake-data generator |
| `crates/cds-snowflake` | Snowflake simulation |
| `crates/cds-ide` | Developer IDE |
| `crates/cds-dbt` | dbt simulation |
| `crates/cds-netsuite` | NetSuite simulation |
| `crates/cds-workday` | Workday simulation |
| `crates/cds-salesforce` | Salesforce simulation |
