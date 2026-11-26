---
tags: [adr, data, generator, warehouse]
node_type: adr
aliases: [source-extracts, one-company]
---
# ADR-0003: One company with source-shaped extracts

## Status

Accepted (2026-11-26). The tiny proof fixture mentioned in the decision is removed by [[docs/adr/0009-harborline-warehouse-layout]].

## Context

The playground has to feel like one corporate environment. Independent datasets per product would not let students join Salesforce to NetSuite to Workday. A fully integrated warehouse handed to students would skip the work data engineers actually do: shaping raw source extracts into a model.

## Decision

`cds-world` generates **one fictional company**. That canonical model is the only place a business event is invented.

Each operational simulation stores its own projection:

- NetSuite, Workday, and Salesforce keep their own records and their own keys.
- Snowflake holds **raw extracts** of those systems, not a pre-built star schema.
- dbt is how students integrate the extracts.
- The generator may emit realistic mismatches: missing keys, renamed fields, and late-arriving records. The crosswalk from canonical id to system id belongs to the generator.

Clean integrated tables are outputs of student (or reference) dbt models. They are not generator output.

The company profile that was open here is decided in [[docs/adr/0008-harborline-source-model]]. A tiny proof profile remains a generator fixture.

## Alternatives considered

- One company with the same clean ids already aligned in every system and in Snowflake.
- Independent datasets per simulation, with no guaranteed links.

## Consequences

- Raw warehouse relations should look like source extracts (for example Salesforce accounts, NetSuite customers), not cleaned dimensions.
- Each simulation depends on `cds-world` for generation and for the canonical model. See [[docs/adr/0001-cargo-workspace-from-the-start]].
- Mismatch knobs need a default that is realistic and still debuggable. How strong those mismatches are is open.
- See [[docs/goals/corporate-data-playground]] and [[docs/adr/0002-queryable-warehouse-and-facade-apps]].
