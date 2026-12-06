# ADR-0003: Keep egui Desktop Shell

- Status: Accepted (planned)
- Date: 2026-07-11

## Context

Alternative desktop stacks (Tauri/Electron) offer richer web UI but weaken single-binary offline distribution and increase supply-chain surface.

## Decision

Keep `egui/eframe` for v2 GUI redesign. Invest in information architecture and workflow UX rather than web rewrite.

## Consequences

- Custom UI work stays in immediate mode paradigm
- Distribution story remains simple for IR field use
