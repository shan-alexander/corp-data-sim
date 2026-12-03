---
tags: [adr, ui, axum]
node_type: adr
aliases: [ui-stack, server-rendered-html]
---
# ADR-0007: axum and server-rendered HTML

## Status

Accepted (2026-11-26). The Developer IDE in [[docs/adr/0013-developer-ide]] uses this same server-rendered HTML. Alpine.js and HTMX are [[docs/adr/0016-alpine-and-htmx]].

## Context

[[docs/adr/0002-queryable-warehouse-and-facade-apps]] gives every simulation a browser UI on its own localhost port. The Snowflake screen is a catalog plus a SQL worksheet. The playground should build with Rust alone. DataFusion and `rbt-datalake` are already the data stack in [[docs/adr/0006-datafusion-and-rbt]].

## Decision

Each simulation UI is an **axum** server that renders HTML in Rust.

- No Node toolchain and no WASM UI framework.
- The Snowflake worksheet is an HTML form. It posts SQL and the response renders a result table.
- The orchestrator in `crates/corp-data-sim` is what students run. It will bind one port per simulation. Port numbers are still open. See [[docs/plans/initial-architecture]].
- axum is not a dependency yet. The workspace skeleton has no HTTP server. The first UI crate adds it.

The HTML template crate (Askama, MiniJinja, or written HTML strings) stays open until the first page exists.

## Alternatives considered

- axum JSON APIs plus a Vite frontend.
- Leptos in the browser, with axum behind it.

## Consequences

- Screens stay server-shaped: lists, detail pages, and forms. A rich client can be a later ADR.
- Each simulation crate can grow an axum router without a shared JavaScript app.
- See [[docs/goals/corporate-data-playground]] and [[docs/adr/0001-cargo-workspace-from-the-start]].
