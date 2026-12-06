# Release Test Matrix

This matrix records low-pressure release smoke tests for crawler coverage, URL normalization, DNS/IP handling, and false-positive control. Keep concurrency low when testing public sites.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Command Template

```powershell
target\release\blacklink-scanner.exe scan <URL> --depth 1 --max-pages 3 --concurrency 1 --timeout 8 --retries 0 --delay-ms 200 --no-external-verify --ignore-static --format terminal
```

Use `--no-dns` only when isolating parser/crawler behavior. Use `--ignore-robots` only on intentionally tiny checks where the site permits access and the test scope is minimal.

## Real-Site Categories

| Category | Example target | Purpose |
| --- | --- | --- |
| Static baseline | `https://example.com/` | Clean, small HTML baseline |
| Standards / registry | `https://www.iana.org/` | Normal site links, policy pages, mixed paths |
| Language / docs site | `https://www.rust-lang.org/` | Documentation navigation and asset-heavy pages |
| PHP application | `https://www.php.net/index.php` | `.php` routing and high link count pages |
| Parameterized PHP | `https://bugs.php.net/bug.php?id=81719` | Query-bearing application URLs |
| ASPX / protected site | `https://www.federalreserve.gov/apps/h2a/h2asearch.aspx` | Challenge/WAF or coverage-limited warning behavior |
| CGI 403 path | `https://www.sec.gov/cgi-bin/browse-edgar?CIK=MSFT&owner=exclude&action=getcompany` | Graceful permission/403 handling |
| CGI success path | `https://www.iana.org/cgi-bin/whois?q=example.com` | CGI URL and query crawling |
| CFM application | `https://www.stlouis-mo.gov/government/departments/information-technology/web-development/create-index-page.cfm` | `.cfm` pages and generated resources |
| Search portal | `https://cn.bing.com/` | Query-dedup pressure and tracking parameters |
| Wiki / multilingual | `https://www.wikipedia.org/` | Large link sets and language paths |
| CMS / blog | `https://wordpress.org/news/` | WordPress-style paths, feeds, and version parameters |

## IP URL Scenarios

| Scenario | Example | Expected behavior |
| --- | --- | --- |
| Public IPv4 HTTP | `http://1.1.1.1/` | Scan target is checked as direct public IP if URL parses |
| Public IPv4 HTTPS path | `https://1.1.1.1/cdn-cgi/trace` | Direct-IP finding with source `scan-target`; non-HTML warning is acceptable |
| Public IPv4 HTML 200 | `http://45.33.32.156/` | Direct-IP finding on a real HTML response |
| Public IPv4 HTML 404 | `http://185.199.109.153/` | Direct-IP finding even when virtual-host edge returns an HTML error page |
| Public IPv4 HTTPS edge | `https://104.16.124.96/` | Direct-IP finding on an HTTPS IP URL; HTTP 403/421 is still a valid response |
| Public IPv4 security/provider edge | `https://146.112.62.105/` | Direct-IP finding on another independently operated IP URL |
| Private IPv4 | `http://127.0.0.1/` | No direct-IP finding; connection errors stay as crawl warnings |
| Malformed IPv4 | `http://1..1.1.1/` | Friendly invalid target URL/IP error before scan starts |
| Obfuscated IPv4 | `http://0x01010101/` | Normalized by the URL parser and checked as direct public IP |

## DNS Coverage Checks

| Capability | Expected behavior |
| --- | --- |
| Domain to IP/CIDR threat match | Resolved IP is compared against `.bltip` exact IP and CIDR entries |
| Public-looking domain to private/reserved IP | Lower-confidence `NetworkAbuse` finding for analyst review |
| Public IP literal target | Direct-IP URL heuristic, source `scan-target` |
| Private/loopback IP literal target | Not flagged by direct-IP heuristic |
| DNS budget | Respects `--dns-timeout` and `--max-dns-lookups` |

## Release Gates

```powershell
cargo fmt
cargo test
cargo clippy -- -D warnings
cargo build --release
target\release\blacklink-scanner.exe help scan
target\release\blacklink-scanner.exe --lang en help scan
target\release\blacklink-scanner.exe scan https://1.1.1.1/cdn-cgi/trace --depth 0 --max-pages 1 --concurrency 1 --timeout 5 --retries 0 --no-dns --no-external-verify --ignore-robots --format terminal
target\release\blacklink-scanner.exe scan http://1..1.1.1/ --depth 0 --max-pages 1 --format terminal
```


## v2 Analyst Workflow Gates (offline)

```powershell
cargo test
target\debug\blacklink-scanner.exe help case
target\debug\blacklink-scanner.exe help profile
target\debug\blacklink-scanner.exe profile validate examples\profiles\incident-strict.toml
target\debug\blacklink-scanner.exe case status
# expected failure path:
target\debug\blacklink-scanner.exe case inventory missing-id
```

Also covered by `scripts/release-enterprise-smoke.ps1` offline cases (`v2-help-case`, `v2-profile-validate`, ...).

## Live Authorization Matrix (v3)

Plan-only (safe default, no network):

```powershell
pwsh -File scripts/live-auth-matrix.ps1
pwsh -File scripts/live-auth-matrix.ps1 -MaxTargets 5 -Categories Baseline,PhpApp,Docs
```

Authorized live smoke (public baselines or customer-authorized assets only):

```powershell
pwsh -File scripts/live-auth-matrix.ps1 -IAmAuthorized -DryRun:$false -MaxTargets 5
```

Outputs under `reports/live-matrix/<timestamp>/` (`summary.json` + per-target logs). Aligns with the command template above and does not replace `scripts/release-enterprise-smoke.ps1` offline gates.

## Detection packs (offline)

Prefer declarative packs under `examples/` for coverage growth. See `examples/PACKS.md`.

```powershell
# Offline extract (no network)
target\debug\blacklink-scanner.exe extract examples/fixtures/static/pack-multistack-ir.html `
  --extract-pack examples/extract-packs/supply-chain-script-sinks.json --external-only
```