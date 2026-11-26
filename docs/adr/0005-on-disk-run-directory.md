---
tags: [adr, storage, generator]
node_type: adr
aliases: [run-directory, persistence]
---
# ADR-0005: On-disk run directory

## Status

Accepted (2026-11-26)

## Context

Students and the orchestrator both need a generated company to survive a process restart. External tools, including the transform runner, need stable paths. An in-memory world disappears when the orchestrator stops.

## Decision

Each generated company is one directory on disk. The orchestrator creates it and the simulations open it.

The directory holds:

- the warehouse data (one engine file, or a folder of table files — that follows the SQL engine decision)
- source-shaped extracts for Snowflake
- the records each operational simulation serves
- the transform project (models and project config)

A new generation creates a new directory. It does not overwrite another run unless the student asks.

## Alternatives considered

- Regenerating an in-memory world on every process start.
- Committing a fixture dataset and treating the generator as optional.

## Consequences

- Paths inside the run directory are part of the product. The first layout is [[docs/concepts/run-directory]].
- Tests can point at a temporary run directory.
- Disk use grows with each generation. Cleanup is a later UX concern.
- See [[docs/adr/0003-one-company-with-source-shaped-extracts]] and [[docs/analysis/sql-engine-and-transform-runner-2026-11-26]].
