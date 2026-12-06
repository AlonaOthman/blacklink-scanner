# Phase E — Workspace crate boundary freeze (design only)

> Status: **design-ready, not executed**  
> Date: 2026-07-20  
> Prerequisite: v3 Phase A–D++ platform quality landed; GUI shell modules SRP-stable

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Why wait

Splitting into Cargo workspace crates too early freezes the wrong seams. As of Phase D++:

- Core already lives behind `ScanService` + library modules (`src/lib.rs`)
- Shells (CLI / GUI / loopback API) share models and contracts
- GUI pages/ops modules are now small enough to move **without** crate graph churn

## Proposed crates (when frozen)

| Crate | Owns | Must NOT own |
| --- | --- | --- |
| `blacklink-core` | crawler, detector, service, model, resource, case_store, report, packs | UI widgets, clap, egui |
| `blacklink-cli` | `src/cli/*`, clap, terminal formatters | egui |
| `blacklink-gui` | `src/gui/*` (app, pages, windows, theme, widgets) | crawl/detect logic |
| `blacklink-api` (optional later) | loopback HTTP types + router | could stay in core until multi-binary needed |
| `blacklink-scanner` | thin binary `main` that links shells | business logic |

## Freeze criteria (all must hold)

1. **No new peel treadmill** as default dev track (packs preferred)
2. GUI file-size gate: no HOT under `src/gui/**` for ≥1 release cycle (WARN also cleared as of #2128 app_init/app_update; hold ≥1 cycle)
3. `contracts::shell_parity` covers every user-facing scan control
4. Offline smoke + live-auth-matrix DryRun green on CI/agent
5. Public API of core limited to: `ScanService`, `ScanRequest`/`ScanEvent`, case/profile/data packages, report writers

## Migration steps (when unblocked)

1. `cargo new --lib blacklink-core` and move modules; keep path deps
2. Extract CLI binary crate; keep feature flags parity
3. Extract GUI binary crate (`eframe` only here)
4. Single product binary workspace member that re-exports or depends on both shells **or** ship `blacklink` meta-binary
5. Update `ARCHITECTURE.md` + release smoke scripts for multi-package build

## Explicit non-goals for Phase E start

- Dynamic plugin `.so` loading
- Multi-tenant remote SaaS API
- Offensive exploit frameworks
- Infinite multi-stack peel depths as product roadmap

## Current recommendation

**Do not start crate split this sprint.** Continue:

- Analyst UX polish on dense Scan advanced rows (already extracted)
- Pack / detection-as-data depth instead of new peel modules
- Authorized live matrix runs in real customer environments

