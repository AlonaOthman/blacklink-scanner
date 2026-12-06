# BlackLink Scanner — Architecture (Current Implementation)

> Living architecture. Product replan: [docs/REDESIGN-v3.md](docs/REDESIGN-v3.md) (v3 platform quality) · [docs/REDESIGN-v2.md](docs/REDESIGN-v2.md) (v2 foundation).

> **Status**: Living document for the **as-implemented** tree (2026-07-20).  
> **Planning source of truth**: [docs/REDESIGN-v3.md](docs/REDESIGN-v3.md) (active) · [docs/REDESIGN-v2.md](docs/REDESIGN-v2.md) (foundation)  
> **ADRs**: [docs/adr/](docs/adr/)  
> **Progress log**: [docs/IMPLEMENTATION-v2-progress.md](docs/IMPLEMENTATION-v2-progress.md)

This file replaces the outdated v1 “future roadmap” framing. It describes what ships **today**.

---

## 1. Product positioning

BlackLink is a **web incident-response (IR) malicious-link / blacklink scanner**:

- Crawl authorized target sites
- Extract internal/external links from HTML/JS/CSS/meta/headers/hidden surfaces
- Match against a local `.bltip` threat package + heuristics + DNS/IP/CIDR
- Optionally verify external redirect final targets
- Persist cases, triage findings, export Terminal / HTML / JSON / IR Markdown / SARIF
- Dual shell: **CLI + GUI**, one binary
- Discovery metrics (DiscoveryStats (robots/sitemap seeds + optional headless render counters)) for robots/sitemap seed quality
- Offline extract command for fixture/air-gapped samples

**Not in scope**: remote multi-tenant SaaS, dynamic `.so` plugins, offensive exploit frameworks. **In scope (v2/v3)**: local monitor jobs, loopback API, offline extract, Analyst Workspace.

---

## 2. Core / Shell architecture

```text
                 ┌──────────────────── CLI ────────────────────┐
                 │  clap Mode: scan|batch|extract|profile|case|monitor|api|data|features|gui │
                 └───────────────────┬──────────────────────────┘
                                     │
 Target ──► PolicyGate / Profile ──► │ ScanService (src/service.rs)
                                     │   ScanRequest → ScanEvent stream
                                     ▼
                 ┌─────────────────────────────────────────────┐
                 │  crawler (spider + parser/*)                 │
                 │  detector (matcher, rules, blacklist, enrich)│
                 │  resource (footprint caps + recycle policy)│
                 │  case_store / report/* / baseline / allowlist│
                 └─────────────────────────────────────────────┘
                                     ▲
                 ┌───────────────────┴──────────────────────────┐
                 │  GUI Analyst Workspace (egui)                │
                 │  pages: Dashboard/Scan/Findings/Inventory/
                 │  + display/findings_actions; api_ops/rules_ops (shell helpers) /   │
                 │         Intel/History/Settings               │
                 └──────────────────────────────────────────────┘
```

**Rules**

0. **Modular core**: `src/lib.rs` exposes product modules; `main.rs` is a thin binary shell.
1. **Library-first behavior**: scan orchestration lives in `ScanService`; shells must not re-implement crawl/detect.
2. **Evidence-first findings**: `DetectionResult` carries fingerprint, status, evidence, enrichment.
3. **Detection-as-data**: intel lives in `.bltip` packages; custom rules/allowlist are first-class.
4. **Config-as-product**: built-in profiles + on-disk TOML overlays; effective config lands in `policy_audit`.
5. **Safety defaults**: robots respect on by default; optional private-redirect blocking; authorization acknowledgment.

---

## 3. Repository layout (as of v2)

```text
blacklink-scanner/
├── Cargo.toml                 # single binary crate (crate-split deferred)
├── ARCHITECTURE.md            # this file
├── README.md
├── data/                      # seed intel (compiled into package bootstrap)
├── docs/
│   ├── REDESIGN-v2.md
│   ├── IMPLEMENTATION-v2-progress.md
│   ├── threat-intel-package.md
│   ├── release-test-matrix.md
│   └── adr/
├── examples/profiles/
├── scripts/                   # offline-smoke, offline-pack-smoke, check-file-sizes, live-auth-matrix, …
├── src/
│   ├── main.rs                # mode dispatch; scan/batch may auto-bootstrap intel
│   ├── service.rs             # ScanService + policy_audit
│   ├── model.rs               # findings, inventory, report schema v2
│   ├── config.rs / profile.rs
│   ├── case_store.rs          # SQLite cases/cases.db (exe-dir)
│   ├── allowlist.rs / baseline.rs / enterprise_source.rs / contracts.rs
│   ├── cli/                   # CLI shell + help_text/ modules (+ src/help_zh)
│   ├── gui/                   # Analyst Workspace (egui)
│   │   └── pages/              # chrome + dashboard/scan/findings/inventory/intel/history/settings
│   ├── crawler/               # spider + parser/{html,text,util}
│   ├── detector/              # matcher, rules, blacklist, package_sign, enrich, netinfo
│   └── report/                # terminal, html, json, incident, sarif
└── templates/
```

---

## 4. Domain model (stable contracts)

| Concept | Notes |
|--------|------|
| `schema_version` | Report: `blacklink.report.v2` |
| Finding | `DetectionResult` + `fingerprint` + `FindingStatus` (Open/Confirmed/FP/Suppressed) |
| Inventory | Host/URL aggregation linked to findings |
| Policy audit | Effective depth/concurrency/robots/DNS/redirects/auth + package age |
| Case | SQLite autosave under `<exe-dir>/cases/cases.db` |
| Threat package | `.bltip` schema `blacklink.tip.v1`; `payload_sha256` + optional HMAC |

Legacy field name **`suspicious_domains`** is retained for JSON compatibility; treat as findings list.

---

## 5. Scan pipeline

```text
Authorize/Profile → Seed → Crawl → Extract → Match/Heuristic
  → Enrich (DNS / redirect verify / RDAP-ish netinfo)
  → Correlate/score → Report + optional baseline diff → Case autosave
```

Pipeline stages are exposed to GUI as progress UI; CLI uses indicatif + structured logs (`RUST_LOG`).

---

## 6. Threat intelligence package

- Extension `.bltip`, magic `BLACKLINK-TI-PACKAGE`, binary `BLTIP` + gzip JSON
- Online source update on connected hosts; offline import/export handoff
- Integrity: `payload_sha256` always; optional `signature` = HMAC-SHA256 over hex hash
- CLI: `data update|status|export|import|verify|custom|allow|enterprise`
- Key env: `BLACKLINK_TIP_SIGNING_KEY` or `--signing-key`

Details: [docs/threat-intel-package.md](docs/threat-intel-package.md)

---

## 7. CLI surface (parity with GUI)

| Area | Commands |
|------|----------|
| Scan | `scan`, `batch` (+ profiles, extract/heuristic packs, SARIF packAudit, exit codes 0/1/2/3) |
| Extract | `extract` offline fixture recovery (`--extract-pack`, no network) |
| Profiles | `profile list|show|validate` + `--profile-file` |
| Cases | `case status|list|show|inventory|note|compare|triage|export|export-pack|import-pack|delete` |
| Monitor | `monitor status|list|add|tick|run|…` (auth gate; autosaves cases) |
| Local API | `api` loopback HTTP (`/scan`, `/cases/{id}/export`, `/monitor/*`) |
| Intel | `data *` (package, custom, allowlist, enterprise sources, heuristic-pack sign/verify) |
| Help map | `--help` / `features` / subcommand `--help` (`src/cli/help_text/` + `src/help_zh/`) |
| GUI | `gui` Analyst Workspace |

Authorization: CLI `--i-am-authorized`; GUI Scan checkbox → `policy_audit.authorization_acknowledged`; monitor/API reuse the same gate.

SOC quick path (root help / README):

```text
authorize → profile/scenario packs → scan | monitor → triage (pack-rule) → case export SARIF packAudit
```

---

## 8. GUI — Analyst Workspace

Navigation (1–7): Dashboard · Scan · Findings · Inventory · Intel · History · Settings  

- Findings triage keys: F/B/S/O + N·J / P·K  
- Intel tabs reuse shared panels (inline + pop-out)  
- Theme: dark security palette (`gui/theme.rs`)  
- Keep **egui** (ADR-0003): single binary, offline-friendly  

---

## 9. Engineering rules (enforced in redesign)

| Rule | Practice |
|------|----------|
| SRP / file size | Prefer &lt; 800 lines; split when hotspots exceed ~1k |
| Errors | `anyhow` at shell; domain errors stay actionable |
| Tests | Unit + schema contracts + offline-pack-smoke + offline-smoke (as needed) |
| Security tool hygiene | Auth acknowledgment, rate/depth budgets, package integrity, loopback API default |
| Docs | Behavior changes update `docs/` + progress log; root help/README stay SOC-map aligned |
| CLI/GUI/API parity | New capability lands in shells that own the workflow or is documented as intentional gap |
| File-size | non-HOT WARN empty; modularize before re-growing mega files (`help_text/`, `case_store/`, …) |

---

## 10. Known residual (not complete)

- Further GUI page/module splits (`app.rs` still large)
- HOT parser peel giants remain (not default work; prefer packs / latency-RSS over peel treadmill)
- Phase E workspace crates deferred (`docs/PHASE-E-WORKSPACE.md`)
- Latency/RSS: peel batching / lowercase cache already partially landed; further tuning as live cost rises
- CLI further `commands/*` split
- Live-site release matrix automation
- Optional asymmetric package signing / continuous monitoring
- Full crate workspace (`blacklink-core` etc.) — deferred until module boundaries stabilize

---

## 11. Related ADRs

- ADR-0001 Core/Shell separation  
- ADR-0002 Finding-centric model  
- ADR-0003 Keep egui shell  
- ADR-0004 Private redirect follow protection (default on)  


## Secure SDLC, resources, modularity

Continuous requirements (not optional polish):

- **Security**: [docs/SECURE-SDLC.md](docs/SECURE-SDLC.md)
- **Resource policy**: `src/resource.rs` (caps, `cache_insert_bounded`, runtime worker clamp)
- **Recycle**: `Detector::recycle_runtime_caches` / `take_results` / `release_after_export`; spider temp profile `Drop`
- **CLI/GUI/API parity**: detection controls must exist in all shells that expose scanning
---

## Industry-aligned design rules (v3)

Drawn from defensive scanner / SOC console practice (engine–shell separation, detection-as-data, evidence-first triage):

1. **Core / Shell** — crawl/detect/report live in library modules; CLI, GUI, and loopback API are thin IO shells over `ScanService`.
2. **Authorization gate** — every live crawl requires operator acknowledgment (`--i-am-authorized` / GUI checkbox / API `i_am_authorized`); scripts default to DryRun (`scripts/live-auth-matrix.ps1`).
3. **Evidence-first findings** — fingerprint, severity, source tags, snippets, redirect chains; triage statuses are first-class wire fields.
4. **Resource bounds** — peel budgets, link caps, `reclaim_heavy_buffers`, lowercase memo; the scanner must not be an unbounded attacker against itself. Operator GUI F1 / CLI help discoverability: ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence (`src/resource.rs`).
5. **Keyboard-first SOC UX** — nav 1–7, triage F/B/S/O, F1 map, progressive disclosure (advanced collapsed), muted helper captions under controls.
6. **Offline-first verification** — fixtures + `offline-smoke.ps1`; networked matrices only on authorized targets.
7. **Supply-chain hygiene** — optional HMAC on `.bltip` / heuristic packs; never auto-load every pack on scan.

### Phase E (deferred)

Workspace crate split is designed in [docs/PHASE-E-WORKSPACE.md](docs/PHASE-E-WORKSPACE.md) and **not** started. Prefer module SRP under the single crate until freeze criteria hold.

## Local API scan body parity (#2129)

`ApiScanBody` → `api::apply_api_scan_body_to_config` → `Config` / `ScanService` shares Detection-as-Data packs and private-redirect defaults with CLI flags and GUI Scan advanced. Contracts in `src/contracts.rs` (`shell_parity`) lock the wire and apply path.

