---
tags: [adr, snowflake, dbt, ui, fidelity]
node_type: adr
aliases: [simulation-fidelity, facade]
---
# ADR-0002: Queryable warehouse and facade apps

## Status

Accepted (2026-11-26)

## Context

Students of data engineering and data analysis need to browse corporate systems and query a warehouse. Cloning vendor wire protocols (Snowflake SQL API, the official dbt adapter protocol, NetSuite REST, Workday, Salesforce REST) would turn this playground into a compatibility project.

The Snowflake simulation was described up front as mostly a browser UI that shows the databases available. "Mostly" still leaves room for a query surface. Without one, students cannot practice analysis or dbt.

## Decision

- **Snowflake** is a browser UI over a real local SQL engine. The UI shows databases, schemas, and tables, and students can run SQL against that engine.
- **dbt** runs against that same engine. Whether the dbt simulation shells out to real dbt or reimplements a subset is still open. See [[docs/plans/initial-architecture]].
- **NetSuite, Workday, and Salesforce** are localhost browser UIs plus simple HTTP/JSON APIs that serve realistic records. They do not speak vendor protocols.
- The orchestrator binds each UI to its own localhost port.

The SQL engine, the HTTP/UI stack, and the port numbers are open. They do not change this decision.

## Alternatives considered

- Browser facades only, with no SQL engine and no attempt to run queries.
- Vendor-shaped APIs close enough that official clients or dbt adapters could connect.

## Consequences

- Official SDKs and the dbt-snowflake adapter are out of scope.
- The warehouse is only as analytical as the local engine we pick next.
- Source-system screens can stay small: lists, detail records, and a few filters. They do not have to reproduce product chrome.
- See [[docs/goals/corporate-data-playground]], [[docs/adr/0001-cargo-workspace-from-the-start]], and [[docs/adr/0003-one-company-with-source-shaped-extracts]].
