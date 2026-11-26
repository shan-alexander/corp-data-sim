---
tags: [analysis, duckdb, sqlite, datafusion, rbt, dbt]
node_type: analysis
aliases: [engine-comparison]
---
# SQL engine and transform runner 2026-11-26

## Question

Which local SQL engine should back the Snowflake UI, and which Rust crate, if any, should run the dbt-shaped transforms? Python and a separate database install are both undesirable. Sources checked on 2026-11-26: DuckDB Rust client docs, the `rusqlite` README, crates.io pages for `datafusion` 55.3.0 and `rbt-datalake` 0.13.0, and docs.rs for `rbt`.

## Findings

### Students do not install DuckDB or SQLite

All three engines are libraries inside our process.

- **DuckDB.** The `duckdb` crate's `bundled` feature compiles DuckDB from source shipped inside `libduckdb-sys` and links it into our binary. Official docs: `cargo add duckdb --features bundled`. Students do not install DuckDB. Without `bundled`, the build looks for a system library and fails if it is missing. The first compile is a large C++ build and needs a C++ toolchain (MSVC Build Tools on Windows). A binary we ship already contains DuckDB, so only people who compile from source pay that cost. The database is one file, for example `warehouse.duckdb`.
- **SQLite.** `rusqlite`'s `bundled` feature does the same with SQLite's C sources. Students do not install SQLite. The compile is much smaller than DuckDB. The database is one file. The README recommends `bundled` for applications, especially on Windows.
- **DataFusion.** Pure Rust (`datafusion` 55.3.0, MSRV 1.94). No C or C++ toolchain. No separate install. It is a query engine, not a database file. Catalogs live in memory for the session. Durable tables are files we register (Parquet, CSV, JSON). `CREATE TABLE` in the worksheet only survives a restart if we write a file and remember it in a catalog manifest. This matches [[docs/adr/0005-on-disk-run-directory]] as a folder of table files.

This workspace's Cargo is 1.97, which is new enough for the current DataFusion MSRV and for current `duckdb`.

### What students can practice

| | DuckDB | SQLite | DataFusion |
| --- | --- | --- | --- |
| Shape | One analytical file | One row-store file | Folder of files plus a catalog we build |
| SQL students feel | Analytical: window functions, `QUALIFY`, `PIVOT`, nested types, direct Parquet scans | Application SQL. Weaker dates, nested data, and analytics | ANSI-style analytical SQL over Arrow. Dialect is DataFusion's, which is closer to Postgres than to Snowflake |
| Snowflake UI | Databases and schemas already exist inside the file | One file is one database. Schemas are limited. Multiple databases mean several attached files | We implement catalogs and schemas ourselves. DataFusion can expose `information_schema` |
| First build | Slow C++ compile | Short C compile | Large Rust compile (Arrow), no C++ |
| Fit for a warehouse lesson | Strong | Weak once queries get analytical | Strong if we accept that the "database" is a catalog over files |

SQLite remains a good file format for small operational state. [[docs/adr/0002-queryable-warehouse-and-facade-apps]] puts SQL on the warehouse, and the operational apps are HTTP plus JSON. SQLite is a poor warehouse for this playground.

### rbt-datalake is dbt-shaped and DataFusion-only

`rbt-datalake` 0.13.0 (import path and binary `rbt`, author Shan Alexander, the same person as rustbrain) is a medallion SQL DAG engine. It is the crate that matches "a Rust subset of dbt" most closely.

It already has models, `ref` / `source`, `--select` with ancestor and descendant graphs, tests, compile, run, and preview. Execution is in-process DataFusion. Outputs are Parquet (or a simple Iceberg-style directory). The library can be embedded with `default-features = false` and features `sql` and `parquet`. The project file is `rbt_project.yml`, and models are SQL files with YAML frontmatter. The stated niche is bronze to silver to gold on lake files.

It is not dbt. There is no `dbt_project.yml`, no dbt package hub, no Snowflake adapter, and no claim of Jinja compatibility with dbt Core. The 0.13 line is young. Older crate names `rbt-core` and `rbt-engine` are deprecation stubs that point here. The unrelated crates.io name `rbt` is a different project.

dbt Labs' Fusion engine is a Rust rewrite of dbt. It is a product, not a library we embed, and it targets real warehouse adapters. `dbt-lineage` parses dbt projects and draws graphs. It does not run models.

### The two stacks that fit together

1. **DataFusion plus `rbt-datalake`.** One Rust stack. The run directory is Parquet extracts plus rbt model outputs. The Snowflake UI is a catalog and a SQL worksheet over those files. `cds-dbt` is a UI over an rbt project. Students learn models, refs, sources, tests, and a DAG. The words on the screen can say dbt, and the files will still be rbt's.
2. **Bundled DuckDB plus a small runner we write.** One `warehouse.duckdb` file. The worksheet speaks DuckDB SQL, which is the closest of the three to analytical warehouse SQL. `rbt` does not execute against DuckDB, so `cds-dbt` owns a thin runner: parse `ref()` and `source()`, order the DAG, run each model as SQL in DuckDB. That is a teaching subset, and we maintain it. Students still do not install DuckDB or Python. People who compile the crate need a C++ toolchain.

## Recommendation

Prefer stack 1 if the course is "transformation workflows in a corporate lake, with no Python." Prefer stack 2 if the course is "a warehouse that feels like Snowflake, and dbt means SQL models running inside that warehouse."

Accepted the same day: stack 1, in [[docs/adr/0006-datafusion-and-rbt]].

## Related

- [[docs/adr/0002-queryable-warehouse-and-facade-apps]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/plans/initial-architecture]]
