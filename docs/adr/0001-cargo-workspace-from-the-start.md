---
tags: [adr, workspace, packaging]
node_type: adr
aliases: [workspace, multi-crate]
---
# ADR-0001: Cargo workspace from the start

## Status

Accepted (2026-11-26). `cds-ide` joined the workspace in [[docs/adr/0013-developer-ide]].

## Context

`corp-data-sim` began as one hello-world package. The playground is several simulations plus a shared fake-data generator, and each simulation has its own localhost UI.

We chose the layout during the initial planning session, before feature code existed. Splitting later would mean moving modules after they had grown dependencies on each other.

## Decision

Convert the repository into a Cargo workspace before writing simulation code. The root `Cargo.toml` becomes a virtual workspace. Working members:

| Crate | Role |
| --- | --- |
| `crates/corp-data-sim` | Orchestrator binary. Starts each simulation and binds it to a localhost port. |
| `crates/cds-world` | Canonical company model and the fake-data generator. |
| `crates/cds-snowflake` | Snowflake simulation. |
| `crates/cds-dbt` | dbt simulation. |
| `crates/cds-netsuite` | NetSuite ERP simulation. |
| `crates/cds-workday` | Workday simulation. |
| `crates/cds-salesforce` | Salesforce simulation. |

Shared types and generation live in `cds-world`. Simulations depend on that crate. They do not depend on each other.

rustbrain stays a single brain for now. Multi-brain scopes (`rustbrain scopes enable --cargo`) stay available once the crates exist.

## Alternatives considered

- One crate with modules, and a split only after the first simulation shows the seams.
- Two crates first: the simulations together, and the generator separate.

## Consequences

- Each simulation can be built and tested on its own.
- The orchestrator is the only binary students need to run.
- Workspace boilerplate shows up before any UI does.
- Crate names above are the working names. A later ADR can rename a crate. The split itself is settled.
- See [[docs/goals/corporate-data-playground]], [[docs/adr/0002-queryable-warehouse-and-facade-apps]], and [[docs/adr/0003-one-company-with-source-shaped-extracts]].
