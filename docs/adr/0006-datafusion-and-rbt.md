---
tags: [adr, datafusion, rbt, snowflake, dbt]
node_type: adr
aliases: [sql-engine, transform-runner]
---
# ADR-0006: DataFusion and rbt-datalake

## Status

Accepted (2026-11-26)

## Context

[[docs/adr/0002-queryable-warehouse-and-facade-apps]] needs a local SQL engine behind the Snowflake UI. The dbt simulation has to run without Python. The comparison is [[docs/analysis/sql-engine-and-transform-runner-2026-11-26]]. The engine and the runner have to be one stack, because `rbt-datalake` executes on DataFusion and does not target DuckDB or SQLite.

## Decision

- The warehouse engine is **Apache DataFusion**, embedded in `cds-snowflake`. Students do not install it. Building the crate does not need a C or C++ toolchain.
- Durable tables are files in the run directory from [[docs/adr/0005-on-disk-run-directory]]. Extracts and model outputs are Parquet. A catalog manifest records databases, schemas, and table files so a restart re-registers them.
- The Snowflake UI is a browser catalog (databases, schemas, tables) plus a SQL worksheet. The worksheet runs DataFusion SQL.
- `cds-dbt` embeds **`rbt-datalake`** (library and binary name `rbt`, crates.io package `rbt-datalake`) as the transform runner. Pin a 0.13.x release. Do not depend on the deprecated stubs `rbt-core` or `rbt-engine`.
- The student-facing words can be models, sources, runs, and tests. The files on disk are rbt's: `rbt_project.yml`, SQL models with YAML frontmatter, and `ref` / `source`.
- Statements typed in the worksheet that create or replace a table must write a file and update the manifest. Session-only DataFusion state is not enough.

## Alternatives considered

- Bundled DuckDB plus a small `ref()` / `source()` runner we would write. Closer warehouse SQL, and a C++ compile for anyone building from source.
- Bundled SQLite plus that same kind of runner. Smaller build, weaker analytical SQL.

## Consequences

- The SQL dialect is DataFusion's, which is closer to Postgres than to Snowflake. The UI still presents databases and schemas.
- Students practice a transform DAG. They do not practice `dbt_project.yml`, the dbt package hub, or dbt Jinja. A later course that needs real dbt is a new ADR.
- `rbt-datalake` 0.13 is a young crate. Expect to pin it and adjust call sites when we upgrade.
- The first compile pulls Arrow and DataFusion and will be heavy.
- See [[docs/goals/corporate-data-playground]] and [[docs/adr/0001-cargo-workspace-from-the-start]].
