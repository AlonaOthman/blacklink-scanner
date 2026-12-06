# ADR-0001: Core / Shell Separation

- Status: Accepted (planned)
- Date: 2026-07-11

## Context

CLI and GUI currently orchestrate crawling/detection somewhat independently. `gui.rs` and `cli.rs` are large and embed business flow.

## Decision

All scan/intel/report business flows go through application services backed by `blacklink-core`. CLI/GUI are shells only.

## Consequences

- Higher upfront refactor cost
- Single behavior source of truth
- Enables future API/service shell without rewriting engine
