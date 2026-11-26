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

## Generate a company

```text
cargo run --release -p corp-data-sim -- generate
```

That writes Harborline to `runs/harborline`: four years of logos, the sales funnel, contracts, NetSuite invoices and expenses, Workday payroll, and sales-rep commissions. `--out`, `--seed`, `--divisor`, and `--months` scale the same run. The layout is [docs/concepts/run-directory.md](docs/concepts/run-directory.md).

## Query it

```text
cargo run --release -p corp-data-sim -- snowflake
```

Snowflake listens on `http://127.0.0.1:8101`. The page is a database tree, a SQL tab, and a results pane. The bronze database is `hbl_analytics_prod_ingest`. The editor opens in `hbl_analytics_prod_ingest.sfdc`.

`lesson reset N` empties `hbl_lesson_prod_mart_NN` so a module can be retaken. Restart Snowflake after a reset to reload the catalog.

## Build the prod mart

```text
cargo install rbt-datalake --version 0.13.0
cargo run -p corp-data-sim -- project run
```

`project run` executes `curriculum/harborline` with rbt and registers the Parquet under `hbl_analytics_prod_mart` in `stage`, `transform`, and `mart`. Lesson 1 writes `dim_employee`, `dim_user`, `dim_contact`, `tf_account`, and `dim_account`. The matching exercise is `curriculum/lessons/01`. Restart Snowflake after a project run to reload the catalog.

## Layout

Cargo workspace. `cargo run -p corp-data-sim` starts the orchestrator.

| Crate | Role |
| --- | --- |
| `crates/corp-data-sim` | Orchestrator binary |
| `crates/cds-world` | Company model and fake-data generator |
| `crates/cds-snowflake` | Snowflake simulation |
| `crates/cds-dbt` | dbt simulation |
| `crates/cds-netsuite` | NetSuite simulation |
| `crates/cds-workday` | Workday simulation |
| `crates/cds-salesforce` | Salesforce simulation |
