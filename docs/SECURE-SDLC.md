# Secure Development Lifecycle (SDLC) — BlackLink Scanner

Enterprise IR tools must treat **security**, **minimal resource use**, and **modular maintainability** as continuous requirements — not late-stage polish.

Operator-facing security policy and reporting: [SECURITY.md](../SECURITY.md). Contributor gates: [CONTRIBUTING.md](../CONTRIBUTING.md).

## 1. Security (always-on)

| Rule | Practice in this repo |
|------|------------------------|
| Defensive IR only | No exploit generation, no PoC payloads, no offensive modules |
| Authorization | Scans require explicit `--i-am-authorized` / GUI checkbox; recorded in `policy_audit` |
| Least privilege network | Local API binds **loopback only** by default; non-loopback needs explicit flag |
| Supply chain | Optional HMAC for `.bltip` / heuristic-packs; payload hash verified |
| Secrets | Tokens via env/file; never log secrets; no hardcoded signing keys |
| Cleanup | Temp headless profiles RAII `Drop`; `kill_on_drop` for child browsers; no host proxy/firewall mutation |
| Safe defaults | robots respected; private redirect follow blocked; TLS verification product choice documented |

**Review gate for every PR/slice**

1. Does this introduce a new network/file side effect? Is it reversible on process exit?
2. Can it run offline (extract / pack load) without calling home?
3. CLI and GUI parity for any user-facing detection control?

## 2. Resource footprint (always-on)

| Rule | Practice |
|------|----------|
| Single policy module | Caps live in `src/resource.rs` — do not invent unbounded maps in features |
| Hard body caps | HTML / sitemap / JS bundle / title probe sizes |
| Bounded caches | DNS / redirect / network with eviction (`cache_insert_bounded`) |
| Recycle per target | `Detector::recycle_runtime_caches` after each target |
| Move not clone at end | `Detector::take_results` at spider finish |
| Full release | `release_after_export` + drop detector at scan end |
| Config sanitize | `sanitize_config_resource_bounds` at ScanService entry (hard caps) |
| Cancel recycle | Multi-target cancel immediately `recycle_runtime_caches` |
| Runtime workers | CLI `run_blocking` clamps Tokio workers via `clamp_runtime_workers` |
| GUI fluidity | Log ring buffer (Simple120/Full400); repaint ~4FPS scan / ~500ms active / ~3s idle; mid-scan recycle ~16; progress every ~8; free evidence; no UI-thread TCP/scan |

When adding a feature that buffers data: **state the cap**, **document recycle**, and prefer streaming.

## 3. Modularity (always-on)

```text
src/
  lib.rs          # crate surface (modules only)
  main.rs         # thin binary shell
  resource.rs     # footprint policy
  service.rs      # ScanService orchestration (only entry for crawl jobs)
  crawler/        # spider + parser peels
  detector/       # intel + heuristics + enrich + recycle
  report/         # export formats
  cli/ gui/ api/  # shells — parity, no divergent detection logic
```

**Rules**

1. Shells (CLI/GUI/API) call `ScanService` / shared extractors — never copy crawl/detect algorithms.
2. Detection-as-data packs (`extract-pack`, `heuristic-pack`, `.bltip`) over hard-coding org-specific rules into binaries when possible.
3. Keep files focused: peels in `parser/text.rs` / packs; orchestration only in `service.rs`.
4. Prefer `pub(crate)` and small public surfaces; document schema IDs in `docs/`.

## 4. Lifecycle checklist (each implementation slice)

- [ ] Security: no new host mutation; auth/audit fields updated if policy changes
- [ ] Resources: caps added to `resource.rs` if new buffers; recycle path called; hard caps considered for config knobs
- [ ] Modules: change lives in the correct package; CLI **and** GUI exposed if user-facing
- [ ] Tests: unit + golden/fixture when detection changes; offline-friendly
- [ ] Docs: progress log + DETECTION-ENGINEERING / this file if policy changes

## 5. Non-goals

- One-click host hardening that mutates OS security policy without explicit product scope
- Auto-loading unsigned remote code packs
- Unbounded crawl memory “for completeness”


## Extract / peel resource gates (#76)

Offline `extract` and online page extract share hard caps from `resource.rs`:
input body size, per-page link inventory, and specialized peel match budgets.
Always prefer recycle/shrink after large temporary vectors; never grow unbounded maps during multipass peels.


## SERVER_INJECT scale gate (#77)

Never use bare `http://`/`https://` as the sole prefilter hit for the large server-inject regex matrix.
Prefer inject carriers (language keywords, rebuild APIs, percent-encoded absolute URLs, dense chr runs).
DOM/anchor extraction remains independent so clean pages still yield links without running inject peels.


## Parser modular boundary (#78)

Server/CMS inject peels live in `parser/text_server.rs` so security review of multi-stack IR recovery
stays scoped. New peels must remain defensive (absolute-URL recovery only), budgeted
(`MAX_PEEL_MATCHES`), and covered by offline fixtures/golden specs.


## Inject matrix capture budget (#79)

SERVER_INJECT is the largest peel matrix. In addition to page-level prefilters, cap absolute-URL
captures per page (`MAX_SERVER_INJECT_CAPTURES_PER_PAGE`) so a single dump page cannot unbounded-grow
the findings working set. Always pair with link inventory caps and recycle paths.


## SEO steganography peels (#80)

Zero-width character stripping is defensive URL recovery only (no exploit generation).
Keep budgets on peel match counts and reclaim temporary decoded strings after raw extract.


## UI/UX quality (continuous, #81)

Analyst desktop quality is part of enterprise completeness — not cosmetic-only polish.
See `docs/UX.md`. Every shell change must preserve:
- keyboard-first IR paths
- bounded GUI buffers (`MAX_GUI_LOG_LINES`)
- non-blocking UI thread for network/API
- CLI parity for user-facing product controls
