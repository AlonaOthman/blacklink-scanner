# Contributing — BlackLink Scanner

Thank you for helping improve BlackLink. Contributions must stay **defensive IR**, maintain **CLI/GUI/API parity**, and pass **offline-first** gates.

## Before you start

1. Read [SECURITY.md](SECURITY.md) and [docs/SECURE-SDLC.md](docs/SECURE-SDLC.md).
2. Read [docs/ENGINEERING-HYGIENE.md](docs/ENGINEERING-HYGIENE.md) (file-size, cleanup, gates).
3. Read [ARCHITECTURE.md](ARCHITECTURE.md) (ScanService core; thin shells).
4. Prefer platform quality (UX, contracts, packs, latency/RSS) over stacking multi-stack peel depths.

## Development defaults

| Topic | Rule |
|-------|------|
| Shell | PowerShell 7 on Windows for scripts |
| Core | All crawl/detect via `ScanService` — no duplicated logic in CLI/GUI |
| Packs | Prefer `examples/extract-packs` + `examples/heuristic-packs` (see `examples/PACKS.md`) |
| Help text | Extend `src/cli/help_text/*` + `src/help_zh/*` (do not re-create a mega help file); resource/latency notes align with GUI F1 / `src/resource.rs` (~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence) |
| File size | Keep non-HOT WARN empty (`scripts/check-file-sizes.ps1`) |
| Root clutter | No agent harness logs at repo root; use `scripts/cleanup-workspace.ps1` |

## Slice checklist

- [ ] Security: no exploit/PoC; auth/audit fields if policy changes
- [ ] Resources: new buffers capped in `src/resource.rs` with recycle path (GUI discoverability: ~4FPS / ~500ms / ~3s · Simple120/Full400 · mid-scan ~16 · progress ~8 · free evidence)
- [ ] Parity: user-facing control on CLI **and** GUI/API (or documented intentional gap)
- [ ] Tests: unit + contracts; pack/fixture tests when detection changes
- [ ] Docs: `docs/IMPLEMENTATION-v2-progress.md` + UX/REDESIGN when analyst path changes
- [ ] Gates green (below)

## Offline gate ladder (close a slice)

```powershell
cargo check --offline
cargo test --offline --lib contracts::
cargo test --offline --lib all_scenarios_have_unique_pair_paths
cargo test --offline --lib catalog_
pwsh -File scripts/check-file-sizes.ps1
pwsh -File scripts/offline-pack-smoke.ps1        # packs + SOC help map (no network)
# Optional heavy extract matrix:
# pwsh -File scripts/offline-smoke.ps1
pwsh -File scripts/live-auth-matrix.ps1          # DryRun default
```

## SOC analyst path (keep help/docs aligned)

```text
simple: authorize → scan → triage (F/B/S auto-next) → export SARIF
full: authorize → profile / scenario packs → scan | monitor → triage (pack-rule) → case export SARIF packAudit
```

Root map: `blacklink-scanner --help` · packs: `examples/PACKS.md` · F1 in GUI.


## GUI onboarding map (guided simple mode)

Default `ui_simple` is **on** so first-time operators see a calm path, not a full SOC console.

**Daily IR loop (simple):** authorize → **Step 3 · Scan** → auto-jump Findings (Open filter) → `F`/`B`/`S` (auto-advances) → export SARIF when open=0 → **Copy path** / **Scan next target** (retry CTA if export fails).  
**If lost:** status bar **① Scan → ② Findings → ③ Export** (same as Settings Daily path / F1). Rules optional (skip & scan). Status **Open** pill → Findings.

| Surface | Simple default | Full console (toggle off in Settings) |
|---------|----------------|----------------------------------------|
| Welcome | 3-step IR wizard once | — |
| Home | What to do now card (non-zero KPIs only); complete CTA mirrors Findings | Monitor posture, packs, pipeline |
| Scan | Daily path ① card (authorize → URL → Scan); More options optional (expert nested) | Profiles, packs, depth, pack/policy audit |
| Findings | Auto-select open + mark-and-next; quiet duty strip; complete CTA | Filters, density, CLI footers |
| Hosts | Find hosts; empty states → Scan/Findings first | Bulk allow/export primary |
| History | Open → Findings triage; export done/fail CTAs (copy/retry) | Monitor/export/compare full |
| Rules | **Skip & scan** primary; packs optional | Paths, signing, CLI helpers |
| Settings | Daily path + language/appearance; safety/API/monitor under More settings | Density/zoom + full cards when simple off |

**F1**: simple mode shows a short daily three-step ①②③ map; full mode shows the dense SOC keyboard/API map.

**Do not** treat `继续` as multi-stack peel by default — prefer the next UX/platform slice in `docs/REDESIGN-v3.md` / `docs/IMPLEMENTATION-v2-progress.md`.

## Detection changes

- Defensive absolute-URL recovery only; budget peels (`MAX_PEEL_MATCHES` / pack budgets).
- Fixture + unit assert for new carriers; prefer packs over peel treadmill.
- Update `docs/DETECTION-ENGINEERING.md` when matrix policy changes.

## Pull request expectations

- Clear problem statement and authorization/security impact.
- Minimal focused diff; no unrelated peel depth spam.
- Green offline gates listed above.
- No secrets, signing keys, or live target credentials in the tree.

## Agent / automation notes

See [AGENTS.md](AGENTS.md). After sessions run:

```powershell
pwsh -File scripts/cleanup-workspace.ps1
```
