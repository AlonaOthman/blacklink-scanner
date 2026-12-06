# Modularity Guide — BlackLink Scanner

## Why

Enterprise maintainability requires clear module boundaries so security review, resource policy, and CLI/GUI parity stay enforceable.

## Crate layout

| Module | Owns | Must not own |
|--------|------|----------------|
| `resource` | Caps, sanitize, cache eviction helpers; GUI/CLI discoverability (~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence) | Detection logic |
| `service` | Job lifecycle, policy_audit, recycle orchestration | HTML regex peels |
| `crawler::spider` | Fetch, queue, body caps, headless RAII | Threat package IOCs |
| `crawler::parser` | Link extract peels + extract-packs | Network / DNS |
| `detector` | Match, enrich, bounded caches, take/recycle | GUI state |
| `cli` / `gui` / `api` | Shells + parity controls | Forked crawl algorithms |
| `api::apply_api_scan_body_to_config` | #2129 single API→Config apply (packs/safety) | Per-route ad-hoc config forks |
| `report` / `case_store` | Export & history | Live crawl |

## Adding a feature (checklist)

1. Put logic in the table row that owns it.
2. If user-facing: CLI **and** GUI (and API if scan-related).
3. If buffers data: add cap to `resource.rs` + recycle path.
4. If security-sensitive: update `docs/SECURE-SDLC.md` review notes.
5. Prefer detection-as-data packs over growing `text.rs` infinitely when org-specific.

## Large-file policy

- Prefer splitting when a file exceeds ~80–100 KiB **and** has a natural seam (e.g. `parser/{html,text,extract_pack,util}` already).
- Next candidates: `parser/text.rs` (JS vs server peels), `cli/mod.rs` (already partially split), `gui/app.rs` (pages/* ongoing).

## Tests

- Unit tests next to modules (`resource`, `extract_pack`, golden matrix).
- Binary shell stays thin: `main.rs` only dispatches.


## Parser text split (#75)

| File | Role |
|------|------|
| `parser/text.rs` | JS/CSS extractors, expanders, shared decode helpers |
| `parser/text_server.rs` | SERVER_INJECT apply, rebuild peels, CMS platform peels (#78) |
| `parser/text_re_cache.rs` | `LazyLock` regex tables (`SERVER_INJECT`, CMS_*, JS sinks, SPA, etc.) |
| `parser/extract_pack.rs` | Declarative packs |
| `parser/html.rs` | DOM extractors |
| `parser/util.rs` | normalize / visibility helpers |

Wire-up:
- `text.rs`: `#[path = "text_re_cache.rs"] pub(super) mod text_re_cache`
- `parser/mod.rs`: sibling `mod text_server` (not nested under `text`)
- `text_server` imports decode helpers from `super::text` and regex cache from `super::text::re_cache`


## Extract footprint (#76)

| Cap | Location | Purpose |
|-----|----------|---------|
| `MAX_EXTRACT_INPUT_BYTES` | `resource` + CLI extract | Align offline fixtures with spider body policy |
| `MAX_EXTRACTED_LINKS_PER_PAGE` | `parser::extract_links_inner` | Prevent unbounded link vectors on dump pages |
| `MAX_PEEL_MATCHES` / `MAX_PEEL_EXPAND_BYTES` | peels + multipass expand | Bound specialized rebuild work |


## Mid-extract recycle (#77)

| Helper | When |
|--------|------|
| `resource::reclaim_string` | After SERVER_INJECT loop frees entity-decoded page body |
| Prefilter inject-only markers | Clean pages skip SERVER_INJECT matrix entirely |


## Multi-lang peels (#79)

| Area | Location |
|------|----------|
| `MLANG_*` regex tables | `parser/text_re_cache.rs` |
| `peel_multilang_remote_urls` | `parser/text_server.rs` |
| Prefilter multi-lang markers | `server_inject_prefilter_hit` |
| Capture budget | `resource::MAX_SERVER_INJECT_CAPTURES_PER_PAGE` |


## SEO cloak helpers (#80)

| Helper | Module |
|--------|--------|
| `strip_zero_width_chars` / visibility cloak signals | `parser/util.rs` |
| `peel_zero_width_broken_urls` | `parser/text.rs` (raw extract path) |
| Extra `data-*` SEO attrs | `parser/mod.rs` attribute table |


## GUI UX modules (#81)

| File | Role |
|------|------|
| `gui/theme.rs` | Security palette, `StatusLevel`, density modes |
| `gui/widgets.rs` | Shared chrome: pills, KPI, page header, empty state, status row, nav item |
| `gui/app.rs` | Types + thin update orchestration (#2128) |
| `gui/app_init.rs` · `app_update.rs` | #2128 cold-start construction · ScanUpdate drain / repaint |
| `gui/pages/*` | Workspace surfaces; keep private field access via nested modules |
| `gui/pages/history_{list,active}` · `settings_advanced` | #2127 SRP / file-size (History library vs ③ handoff; Settings More cards) |
| `docs/UX.md` | Continuous enterprise UI/UX quality bar |

Rules:
- Prefer widgets/theme over page-local colors
- User-facing GUI knobs need CLI help/parity notes when they control product behavior
- Log buffer always capped by `resource::MAX_GUI_LOG_LINES` / `MAX_GUI_LOG_LINES_SIMPLE` (F1: Simple120/Full400; repaint ~4FPS/~500ms/~3s; mid-scan ~16; progress ~8; free evidence)


## Template / SPA peels (#82)

| Area | Location |
|------|----------|
| `TPL_*` regex tables | `parser/text_re_cache.rs` |
| `peel_template_engine_urls` | `parser/text_server.rs` |
| `extract_template_attr_links` + AMP tags | `parser/html.rs` + `parser/mod.rs` tag table |
| Provenance | `template-injection` (labels + enrich) |
| Pack rules | `examples/extract-packs/multi-stack-ir-peels.json` (+4) |


## HTML template / EventSource (#83)

| Area | Location |
|------|----------|
| HTML_TEMPLATE + NET_SINKS EventSource | parser/text_re_cache.rs |
| extract_html_template_urls | parser/text.rs |
| Pipeline wire | parser/mod.rs after noscript |
| Provenance | html-template labels + enrich + source_priority |
| Workspace chrome | Findings/Inventory/History/Scan widgets page_header / empty_state |


## ASP.NET peels (#84)

| Area | Location |
|------|----------|
| ASP_* regex | parser/text_re_cache.rs |
| peel_aspnet_urls | parser/text_server.rs |
| Prefilter markers | server_inject_prefilter_hit |
| Golden | examples/fixtures/golden/asp-ir-aspnet-enterprise.json |


## Parser depth2 band split (#2130)

| File | Role |
|------|------|
| `text_peels_depth2.rs` | Orchestrator: re-exports all #120+ peels for PEELS table |
| `text_peels_depth2_a.rs` | Depth 120–159 peels |
| `text_peels_depth2_b.rs` | Depth 160–199 peels (+ PS-encoded helpers) |
| `text_peels_depth2_c.rs` | Depth 200–239 peels |
| `text_peels_depth2_d.rs` | Depth 240–269 peels |
| Policy | No new peels in maintainability slices; Detection-as-Data packs preferred |


## Regex depth band split (#2131)

| File | Role |
|------|------|
| `text_re_depth.rs` | Orchestrator re-exports all #102–#269 LazyLocks for `text_re_cache` |
| `text_re_depth_a.rs` | #102–159 pattern cache |
| `text_re_depth_b.rs` | #160–199 pattern cache |
| `text_re_depth_c.rs` | #200–239 pattern cache |
| `text_re_depth_d.rs` | #240–269 pattern cache |
| Policy | Maintainability only — no new patterns in platform slices |


## Multi-stack test band split (#2132)

| File | Role |
|------|------|
| `tests_stack.rs` | Orchestrator registers composite + depth modules |
| `tests_stack_composite.rs` | IR composite + golden extract matrix |
| `tests_stack_depth_a.rs` | #100–159 depth regression |
| `tests_stack_depth_b.rs` | #160–199 depth regression |
| `tests_stack_depth_c.rs` | #200–239 depth regression |
| `tests_stack_depth_d.rs` | #240–269 depth regression |
| Policy | Maintainability only — no new peels/fixtures in platform slices |


## Regex cache façade (#2133)

| File | Role |
|------|------|
| `text_re_cache.rs` | Core extract regexes + `pub use text_re_depth::*` (thin façade) |
| `text_re_depth.rs` | Orchestrator for depth-band LazyLocks |
| Policy | One product path `re_cache::NAME`; no per-symbol re-export lists |


## Server peel orchestration (#2134)

| File | Role |
|------|------|
| `text_server.rs` | SERVER_INJECT matrix + PEELS runner (thin orchestration) |
| `text_peels_core.rs` | Non-depth specialized rebuild peels (PEELS table targets) |
| `text_peels_depth*.rs` | Depth multi-stack peels (#103+) |
| Policy | Glob re-exports into server; generator harvests core+depth modules |


## Domain model test split (#2135)

| File | Role |
|------|------|
| `model.rs` | IR domain types + impls (findings, reports, stages, policy audit) |
| `model_tests.rs` | Unit tests (triage, inventory, evidence, IOC) |
| `model_reclaim_tests.rs` | Reclaim / evidence-weight caps |
| Policy | Keep product types free of large inline test modules |


## Parser util/tests split (#2136)

| File | Role |
|------|------|
| `util.rs` | push/normalize/dedup/domain/visibility helpers |
| `util_host_plausibility_tests.rs` | Host plausibility unit tests |
| `util_crawlable_api_seed_tests.rs` | Crawlable API path unit tests |
| `tests.rs` | Orchestrator for extract regression |
| `tests_html.rs` | HTML / visibility / smart-dedup tests |
| `tests_carriers.rs` | Multi-stack / carrier / prefilter tests |


## text extract vs decode (#2137)

| File | Role |
|------|------|
| `text.rs` | JS/CSS/raw/JSON/SPA/SVG extractors + re_cache façade |
| `text_decode.rs` | Obfuscation expand, base64/hex/gzip inflate, rot13, percent decode |
| Policy | Re-export decode helpers from `text` so caller paths stay `text::try_decode_*` |


## Blacklist store split (#2138)

| File | Role |
|------|------|
| `detector/blacklist.rs` | `BlacklistStore` API, package IO, custom entries |
| `detector/blacklist_remote.inc.rs` | Builtin sources, fetch/parse, indicator normalize (`include!`) |
| `detector/blacklist_tests.rs` | Package sign/hash, dshield/threatfox parse, health warnings |
| Policy | Same-module include keeps private helpers callable from store methods |


## Depth2 band C sub-split (#2139)

| File | Role |
|------|------|
| `text_peels_depth2_c.rs` | Band C orchestrator re-exports c1+c2 |
| `text_peels_depth2_c1.rs` | Depth peels #200–219 |
| `text_peels_depth2_c2.rs` | Depth peels #220–239 |
| Policy | Parent `text_peels_depth2` import list unchanged |


## Depth2 band B sub-split (#2140)

| File | Role |
|------|------|
| `text_peels_depth2_b.rs` | Band B orchestrator re-exports b1+b2 |
| `text_peels_depth2_b1.rs` | Depth peels #160–179 (+ PS helpers) |
| `text_peels_depth2_b2.rs` | Depth peels #180–199 |
| Policy | Parent `text_peels_depth2` import list unchanged |


## Depth2 band A sub-split (#2141)

| File | Role |
|------|------|
| `text_peels_depth2_a.rs` | Band A orchestrator re-exports a1+a2 |
| `text_peels_depth2_a1.rs` | Depth peels #120–139 |
| `text_peels_depth2_a2.rs` | Depth peels #140–159 |
| Policy | Parent `text_peels_depth2` import list unchanged |


## Depth2 band D sub-split (#2142)

| File | Role |
|------|------|
| `text_peels_depth2_d.rs` | Band D orchestrator re-exports d1+d2 |
| `text_peels_depth2_d1.rs` | Depth peels #240–254 |
| `text_peels_depth2_d2.rs` | Depth peels #255–269 |
| Policy | Parent `text_peels_depth2` import list unchanged; A/B/C/D all sub-banded |


## Carrier tests split (#2143)

| File | Role |
|------|------|
| `tests_carriers.rs` | Orchestrator for carrier regression |
| `tests_carriers_fixtures.rs` | Multi-stack fixture matrix |
| `tests_carriers_specialized.rs` | Obfuscation/CMS/multilang/prefilter carriers |


## Model report plane (#2144)

| File | Role |
|------|------|
| `model.rs` | Findings, stages, evidence, discovery primitives + re-exports |
| `model_report.inc.rs` | PolicyAudit, ScanReport, inventory (`include!`, same module) |
| Policy | Keep `crate::model::*` paths stable; no new peels |
