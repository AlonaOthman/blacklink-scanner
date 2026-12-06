# Agent / contributor notes (BlackLink Scanner)

These rules apply to **every** development slice:

1. **Secure SDLC** — see `docs/SECURE-SDLC.md` and root `SECURITY.md` (defensive IR only, auth, loopback API, RAII cleanup).
2. **Minimal resources + strong recycle** — caps and helpers in `src/resource.rs`; call recycle/take_results; no unbounded maps.
3. **Modular design** — see `docs/MODULARITY.md` and `ARCHITECTURE.md`; shells call `ScanService`; CLI/GUI/API parity for user-facing detection.
4. Prefer PowerShell 7 for scripts on Windows.
5. Do not generate exploits or mutate host security policy without explicit product scope.
6. **Default development priority** is platform quality (UX, contracts, packs, latency/RSS), **not** multi-stack peel treadmill. Say “peel” only when explicitly requested.

## Engineering hygiene

See `docs/ENGINEERING-HYGIENE.md`.

```powershell
pwsh -File scripts/cleanup-workspace.ps1
```

## Offline gate ladder (platform slices)

```powershell
cargo check --offline
cargo test --offline --lib contracts::
cargo test --offline --lib all_scenarios_have_unique_pair_paths
cargo test --offline --lib catalog_
pwsh -File scripts/check-file-sizes.ps1
pwsh -File scripts/offline-pack-smoke.ps1
pwsh -File scripts/live-auth-matrix.ps1   # DryRun default
```

Heavy extract matrix (`scripts/offline-smoke.ps1`) is optional for pure UX/help/docs slices.

## Help / docs map

- CLI help modules: `src/cli/help_text/` + `src/help_zh/` (resource/latency notes align with GUI F1 / `src/resource.rs`: ~4FPS · ~500ms · ~3s · 120/400 · ~16 · ~8)
- Operator map: root `--help`, `README.md`, `examples/PACKS.md`
- Progress: `docs/IMPLEMENTATION-v2-progress.md`
- Contributing: `CONTRIBUTING.md`
