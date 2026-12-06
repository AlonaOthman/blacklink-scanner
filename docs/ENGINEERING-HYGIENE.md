# Engineering Hygiene & SDLC Standards

This document constrains **how** BlackLink Scanner is developed. Quality must approach perfection across function, resource use, security, maintainability, and CLI/GUI parity.

## Non-negotiables (every change)

1. **Secure SDLC** — defensive IR only; no exploit payloads; no host proxy/firewall mutation; RAII cleanup on exit/panic paths for any temporary system touch.
2. **Minimal RSS + strong recycle** — respect `src/resource.rs` caps; no unbounded peels/buffers; reclaim after heavy extract. Operator discoverability (GUI F1 / CLI help): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory.
3. **Modular maintainability** — library-first; thin CLI/GUI shells; prefer small modules over mega-files.
   - Gate: `scripts/check-file-sizes.ps1` (warn ≥800, hot ≥1000). Parser tests live in `parser/tests.rs`.
   - Scan console split: `scan_input.rs` (cold input) + `scan.rs` (results) — v3 #193.
   - History split: `history_cases.rs` (open/list helpers) + `history.rs` (page) — v3 #194.
4. **CLI ↔ GUI ↔ report parity** — any user-facing detection/control must be reachable from CLI and visible in GUI (and reflected in reports/API where applicable).
5. **Offline-first verification** — fixtures + golden matrix under `examples/fixtures/`; prefer `target-t74` + `-j 1` under memory contention.
6. **Workspace hygiene** — never leave agent harness logs/pids/scripts at repo root. Use `scripts/cleanup-workspace.ps1`.

## Repository layout (allowed root clutter)

**Allowed root files:** `Cargo.toml`, `Cargo.lock`, `README.md`, `AGENTS.md`, `ARCHITECTURE.md`, `build.bat`, `build.sh`, `.gitignore`, `.editorconfig`, optional `LICENSE` / `SECURITY.md` / `CONTRIBUTING.md`.

**Allowed dirs:** `src/`, `examples/`, `docs/`, `scripts/`, `templates/`, `data/`, `reports/`, `target/` (local), at most one shared offline `target-t74/`.

**Forbidden at root (auto-cleaned):** `.t*`, `._*`, `_p*.py`, `*.log`, `*.pid`, harness `*_err.txt` / `*_out.txt`, ad-hoc `.ps1` test runners outside `scripts/`.

## Build / test isolation

| Purpose | Dir | Jobs |
|---------|-----|------|
| Daily offline extract matrix | `target-t74` | `CARGO_BUILD_JOBS=1`, `--test-threads=1` |
| Default local | `target` | as host allows |
| Never accumulate | `target-t51`…`target-ux*` | delete via cleanup `-AlsoTargets` |

```powershell
$env:CARGO_TARGET_DIR = "$PWD\target-t74"
$env:CARGO_BUILD_JOBS = "1"
cargo test --lib --offline -j 1 <filter> -- --test-threads=1
```

Canonical offline gates (run in order when closing a platform slice):

```powershell
cargo check --offline
cargo test --offline --lib contracts::
cargo test --offline --lib all_scenarios_have_unique_pair_paths
cargo test --offline --lib catalog_
pwsh -File scripts/check-file-sizes.ps1          # non-HOT WARN should stay empty
pwsh -File scripts/offline-smoke.ps1             # heavy extract matrix (optional for pure UX/help slices)
pwsh -File scripts/offline-pack-smoke.ps1        # Detection-as-Data packs + SOC help map (no network)
pwsh -File scripts/live-auth-matrix.ps1          # DryRun plan default; live needs -IAmAuthorized
```

Analyst CLI map (must stay aligned with root help / README):

```text
blacklink-scanner --help
  scan | batch | extract | profile | case | monitor | api | data | features | gui
SOC quick path:
  authorize → profile/scenario packs → scan|monitor → triage → case export SARIF packAudit
Help sources: src/cli/help_text/{routing,features,scan,gui_case,data,tools}.rs + src/help_zh/*
```

## Dead code & warnings policy

- Target: **warning-free** cargo test --lib --no-run (and release check) on the active 	arget-t74 profile.

- Prefer **delete** unused private helpers over `#[allow(dead_code)]`.
- Reserved UX/API surface may keep a single-line `#[allow(dead_code)]` with a **reason** (module + slice id).
- New public API without callers is a design smell — wire CLI/GUI or keep private.
- Do not “fix” by silencing lints project-wide.

## Detection / fixture engineering

- Every multi-stack depth slice: fixture + golden JSON + unit assert + `golden_extract_matrix_per_stack`.
- SERVER_INJECT prefilter must **not** treat bare `http(s)://` as hit.
- Packs are opt-in; never auto-load every pack on scan.
- Machine `source_tag` / JSON chip tags stay English; UI may localize.

## Progress documentation

- Landed slices: `docs/IMPLEMENTATION-v2-progress.md` (`## Done (#N)`).
- Detection table: `docs/DETECTION-ENGINEERING.md`.
- Do not claim Done until targeted offline tests are green (or solo re-run after host contention `-1`).

## Cleanup commands

```powershell
# Root harness files only
pwsh -File scripts/cleanup-workspace.ps1

# Also remove stale target-* (keeps target-t74)
pwsh -File scripts/cleanup-workspace.ps1 -AlsoTargets

# Dry-run
pwsh -File scripts/cleanup-workspace.ps1 -AlsoTargets -DryRun
```

## Quality bar

Function, resource, security, modularity, and UI/UX must all be treated as first-class. Prefer fusing best ideas from multiple designs when it reduces complexity and raises reliability.

## Parser lowercase memo (v3 Phase C)

- Prefer `resource::with_ascii_lowercase` for full-body keyword gates.
- Do not re-allocate lowercase of the same page body in each multi-stack peel; the helper memoizes by `(ptr, len)` per thread.
- Always call `reclaim_ascii_lowercase_scratch` at end of extract (already in `extract_links_inner`).

## Specialized peel batching (v3 Phase C+)

- Multi-stack peels are dispatched from `text_server::run_specialized_keyword_peels` (function table).
- Do **not** reintroduce hundreds of sequential peel call sites in `extract_server_side_injection_urls`.
- Link inventory budget: stop remaining peels once `MAX_EXTRACTED_LINKS_PER_PAGE` is reached.
- Diagnostics: `resource::peel_budget_stats()` → `(ran, skipped_by_budget)`.

## Report RSS reclaim (v3)

- After scan finish, call `ScanReport::reclaim_heavy_buffers` before long-lived GUI retention.
- Caps: `MAX_GUI_OBSERVED_EXTERNAL_LINKS`, `MAX_OCCURRENCE_SNIPPET_CHARS`, `MAX_REDIRECT_CHAIN_STEPS` in `resource.rs`.
- Does not drop findings; case DB / export paths still receive full data at save time when applicable.

## Shell parity contracts (v3 Phase D)

- Expand `src/contracts.rs` (`shell_parity` + report wire tests) when adding CLI/GUI/API user-facing controls.
- Profile wire names: `quick|incident|deep|offline` (+ aliases `ir`, `airgap`).
- Finding triage wire: snake_case `open|confirmed|false_positive|suppressed` (API also accepts `fp` aliases).
- Local API schema: `blacklink.local-api.v1`; scan body requires `i_am_authorized`.

## Live authorization matrix (v3 Phase D)

- Default: `pwsh -File scripts/live-auth-matrix.ps1` (DryRun plan JSON under `reports/live-matrix/`).
- Live: require `-IAmAuthorized` and explicit `-DryRun:$false`; polite limits only.
- Never point live matrix at unauthorized hosts.
- Offline pack gate: `scripts/offline-pack-smoke.ps1` (SOC fixtures + case/scan/monitor/api/root help strings).
- Offline extract matrix: `scripts/offline-smoke.ps1` (heavy; not required for pure docs/help slices).
## GUI module map (v3 Phase D++)

Prefer adding surface logic under `src/gui/pages/*` or focused ops modules rather than growing `app.rs`:

| Module | Responsibility |
| --- | --- |
| `app.rs` | App state, `eframe::App::update` event loop |
| `api_ops.rs` | Loopback API + monitor helpers |
| `rules_ops.rs` | Threat package bootstrap/update workers |
| `pages/display.rs` | Analyst labels + nav helpers |
| `pages/findings*.rs` | Orchestrator + filters + queue/evidence + actions |
| `pages/scan*.rs` | Input/result + start worker + advanced controls |
| `windows/*` | Modal panels: custom_rules, allowlist_ui, package |

## Phase E workspace crates

See docs/PHASE-E-WORKSPACE.md. Do not split crates until freeze criteria pass.

- GUI History: `history.rs` + `history_handoff.rs` + `history_tools.rs` (Phase D #130).
- GUI core: `app.rs` + `app_shell.rs` + `app_status.rs` (Phase D #131).
- GUI Scan: `scan.rs` + `scan_controls.rs` + `scan_nudge.rs` (+ advanced/start) (Phase D #132).
- GUI Home/Findings: `dashboard_home.rs` + `findings_evidence.rs` (Phase D #133).
