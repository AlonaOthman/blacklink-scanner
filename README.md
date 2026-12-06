# BlackLink Scanner

BlackLink Scanner is a Rust-based web security emergency-response tool for detecting suspicious external links, malicious redirects, hidden links, phishing indicators, and high-risk domains.

It supports CLI and GUI workflows, online threat-source updates, offline enterprise package handoff, and analyst-maintained custom rules.



## Quick start (GUI, guided simple mode)

Default desktop UX is **guided simple mode** (first-run welcome wizard; preferences in `cases/gui-prefs.json`):

1. `blacklink-scanner gui` (or `cargo run --offline -- gui`)
2. Welcome → **Start guided scan** (or Skip) — focuses authorization on Scan
3. On **Scan**: authorize (highlighted) → paste target URL → **Step 3 · Scan**
4. With open items, GUI **auto-jumps to Findings** (pref `post_scan_jump_findings`, default on) and seeds the **Open** filter
5. `F` / `B` / `S` triage (auto-advances) · `O` reopen · status **Open** pill also jumps to Findings
6. When open = 0 → **Export SARIF** (Ctrl+Shift+E) → success shows path + **Copy path** + **Scan next target**
7. If export fails → **Retry export SARIF** on the same card; if lost → status bar **①②③** steps or **Settings → Daily path** (Scan / Findings / F1)

Rules page is optional (**① Scan** anytime). Sidebar primary: **Home · ① Scan · ② Findings**; Settings/Hosts/Rules/History under **More tools**. **F1** = short ①②③ map in simple mode.

## Analyst Workspace (v3)

BlackLink is evolving from a deep multi-stack detector into an **IR analysis platform kernel** with a calm, keyboard-first SOC desktop:

| Surface | Job |
| --- | --- |
| **Home / Dashboard** | Simple: “What to do now” card (non-zero KPIs only); full: SOC posture, monitor, scenario packs |
| **Scan** | Daily path ① card (authorize → URL → Scan); More options optional (profile/depth/IR packs; expert nested) |
| **Findings** | Auto-select open + F/B/S mark-and-next; duty strip quiet; complete CTA exports SARIF |
| **Home / Settings** | Home mirrors complete/open CTAs; Settings Daily path returns to Scan/Findings |
| **Inventory / History** | Hosts & case library — plain empty states pointing back to Scan → Findings |
| **Settings** | Language + simple mode + safety primary; API/monitor under More settings |

**Shells share one core:** CLI ↔ GUI ↔ loopback API all go through `ScanService` (see `ARCHITECTURE.md`, `docs/REDESIGN-v3.md`, `docs/PHASE-E-WORKSPACE.md`).

**Quality gates (offline-first):**

```powershell
pwsh -File scripts/offline-smoke.ps1
pwsh -File scripts/offline-pack-smoke.ps1            # Detection-as-Data packs + SOC scenarios (no network)
pwsh -File scripts/check-file-sizes.ps1
pwsh -File scripts/live-auth-matrix.ps1              # dry-run plan (default, no network)
# Live only on authorized targets:
# pwsh -File scripts/live-auth-matrix.ps1 -IAmAuthorized -DryRun:$false -MaxTargets 5
```

Detection depth (packs + multi-stack peels) remains; **default development priority is platform quality** (latency/RSS, contracts, UX), not endless peel depths.

## Core Features

- Crawl target websites and extract links from HTML, scripts, metadata, forms, CSS, and inline handlers.
- Discover associated site URLs from same-site/subdomain links, `robots.txt`, and `sitemap.xml`; respect robots crawl rules by default unless `--ignore-robots` is used.
- Fetch pages concurrently according to `--concurrency`; JavaScript rendering is automatically capped to a safer lower concurrency to avoid spawning too many browser processes.
- Match URL, domain, IP, and CIDR indicators from the local `.bltip` threat-intelligence package.
- Resolve URL hosts to IPs with bounded DNS lookups and compare the results against IP/CIDR intelligence.
- Verify suspicious external redirect chains and record HTTP status, final URL, content type, title, resolved IPs, CDN hints, and best-effort RDAP network ownership.
- Run heuristic checks for suspicious TLDs, direct IP URLs, long or high-entropy domains, suspicious ports, URL obfuscation, and phishing/malware keywords.
- Generate terminal, HTML, JSON report, and incident-response Markdown outputs.
- Update authoritative/community threat sources on an internet-connected endpoint.
- Export/import enterprise offline threat packages using `.bltip` only.
- Maintain custom analyst rules from both CLI and GUI.

## CLI Usage

```bash
# Root map / SOC commands
blacklink-scanner --help
blacklink-scanner features

# Authorized IR scan (+ optional Detection-as-Data packs)
blacklink-scanner scan https://example.com --profile incident --i-am-authorized
blacklink-scanner scan https://example.com --profile incident \
  --extract-pack examples/extract-packs/db-admin-sinks.json \
  --heuristic-pack examples/heuristic-packs/db-console-exposure.json \
  --format sarif --output report.sarif --i-am-authorized

# Profiles / offline extract
blacklink-scanner profile list
blacklink-scanner extract examples/fixtures/static/pack-soc-scenario-sinks.html \
  --extract-pack examples/extract-packs/db-admin-sinks.json --external-only

# Case handoff (SARIF packAudit / .blcase)
blacklink-scanner case list
blacklink-scanner case export <CASE_ID> -o out.sarif

# Continuous monitoring + local API
blacklink-scanner monitor add https://example.com --interval 60 --i-am-authorized
blacklink-scanner monitor tick
blacklink-scanner api --bind 127.0.0.1:8787
blacklink-scanner gui
```

See `scan --help`, `case --help`, `monitor --help`, `api --help`, and `examples/PACKS.md` for full SOC playbooks.

### Scan Options

| Option | Meaning | Default |
| --- | --- | --- |
| `<URL>` | Target URL | Required |
| `--depth` | Crawl depth | `5` |
| `--concurrency` | Worker count | `20` |
| `--timeout` | Page timeout in seconds | `10` |
| `--max-pages` | Maximum pages | `50000` |
| `--retries` | Failed page request retries | `1` |
| `--delay-ms` | Delay between page requests | `0` |
| `--state-db` | SQLite scan state database | None |
| `--resume` | Resume queued pages from state DB | `false` |
| `--quick` | Quick scan, depth 2 | `false` |
| `--render-js` | Render pages with local Edge/Chrome Headless | `false` |
| `--render-timeout` | Dynamic rendering timeout | `12` |
| `--format` | `terminal`, `json`, `html`, or `all` | `all` |
| `--output` | Report output file | None |
| `--ir-output` | Incident worksheet Markdown path | None |
| `--proxy` | HTTP(S) proxy | None |
| `--no-heuristic` | Disable heuristic checks | `false` |
| `--no-dns` | Disable DNS resolution for IP/CIDR matching | `false` |
| `--dns-timeout` | DNS lookup timeout in seconds | `3` |
| `--max-dns-lookups` | Maximum DNS lookups per scan | `1000` |
| `--no-external-verify` | Disable external redirect final-target verification | `false` |
| `--external-timeout` | External verification timeout | `5` |
| `--max-external-checks` | Maximum external verifications | `300` |
| `--baseline` | Compare against a `.blbase` baseline | None |
| `--save-baseline` | Save this scan as a `.blbase` baseline | None |
| `--allowlist` | Enterprise `.blallow` allowlist | Auto-loads exe-dir `allowlist.blallow` if present |
| `--no-redirect` | Do not follow redirects | `false` |
| `--ignore-robots` | Ignore robots.txt | `false` |
| `--ignore-static` | Ignore static resources | `false` |

## Threat Intelligence Packages

BlackLink uses `.bltip` as its enterprise threat-intelligence package format.
New packages are written as a binary compressed BlackLink container, not plain JSON text. Older plain `.bltip` packages are still readable for compatibility.

Default package location:

- `blacklist.bltip` in the same directory as the running executable

### Online To Offline Flow

If the executable starts on a machine without a local `.bltip` package, BlackLink tries one initial online source update and writes the generated package automatically. If the machine has no internet access, scanning continues with built-in seed rules until a `.bltip` package is imported.

On an internet-connected endpoint:

```bash
blacklink-scanner data update
blacklink-scanner data export -o blacklink-threat-intel.bltip
```

On an offline endpoint:

```bash
blacklink-scanner data import blacklink-threat-intel.bltip
blacklink-scanner data status
```

GUI:

- Click **Threat Package**.
- Import a transferred `.bltip` package or export the current local package.
- The window shows package path, schema, entry counts, source counts, and source metadata.
- Click **Update Rules** or **Threat Package** -> **Update from sources** to refresh online sources manually.

Rule package import/export is `.bltip` only.

## Built-In Threat Sources

`data update` currently adapts these built-in sources:

- abuse.ch URLhaus hostfile
- abuse.ch URLhaus online URL list
- OpenPhish community feed
- abuse.ch Feodo Tracker C2 IP blocklist
- Emerging Threats compromised IPs
- CINS Score badguys IP list
- DShield top attacking subnets
- CERT Polska Warning List
- Spamhaus DROP

The built-in data set intentionally covers more than C2 indicators: active malware URLs, phishing URLs, malicious domains, compromised IPs, attacking/scanning IP ranges, botnet/C2 IPs, and abusive network ranges are normalized into the same `.bltip` package.

## Link Discovery And Protected Sites

The crawler extracts candidate links from anchors, frames, forms, scripts, styles, media resources, `srcset`, selected `data-*` URL attributes, meta refresh, JavaScript redirects, CSS imports, raw page URLs, and nested redirect parameters. Discovered URLs are normalized, deduplicated, scoped to associated domains for crawling, and checked against URL, domain, resolved IP, and CIDR indicators.

External redirect verification is enabled by default with bounded limits. When a discovered external link does not directly match rules, BlackLink probes its 3xx redirect chain, checks the final landing URL against the same URL/domain/IP/CIDR intelligence, and records matches as `external-redirect` evidence. For matched findings, reports include status code, final URL, redirect chain, content type, page title, resolved IPs, CDN hints, and best-effort RDAP network ownership. CLI controls:

```bash
blacklink-scanner scan https://example.com \
  --external-timeout 5 \
  --max-external-checks 300

blacklink-scanner scan https://example.com --no-external-verify
```

For JavaScript-heavy sites, enable dynamic rendering with a locally installed Edge/Chrome browser. This renders normally accessible pages and extracts links from the resulting DOM:

```bash
blacklink-scanner scan https://example.com --render-js --render-timeout 12
```

Dynamic rendering is not a WAF/Cloudflare bypass. Protected pages are still recorded as protected/limited coverage instead of being circumvented.

The desktop GUI shows live scan progress while a scan is running, including scanned page count, discovered link count, queue length, and current URL.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS while scanning · ~500ms active repaint · ~3s idle · log cap Simple120/Full400 · mid-scan cache recycle every ~16 pages · progress findings every ~8 pages · free evidence memory on Findings (auto/manual) · compact layout lowers draw load. Caps (indicative): external links ~2K · snippets ~512 · hits ~64. See `blacklink-scanner features` / F1 help.

Large scans can be made recoverable with a SQLite state database:

```bash
blacklink-scanner scan https://example.com --state-db scan-state.db
blacklink-scanner scan https://example.com --state-db scan-state.db --resume
```

Scan baselines use the `.blbase` extension. Save a known-good or post-cleanup baseline, then compare later scans to highlight newly introduced external links and suspicious domains:

```bash
blacklink-scanner scan https://example.com --save-baseline example.blbase
blacklink-scanner scan https://example.com --baseline example.blbase
```

Enterprise allowlists use the `.blallow` extension and are applied at scan time to suppress confirmed legitimate business links before threat matching:

```bash
blacklink-scanner data allow add cdn.partner.example \
  --reason "Approved CDN used by the web team"

blacklink-scanner data allow list

blacklink-scanner scan https://example.com --allowlist allowlist.blallow
```

Allowlist entries support `allow` and `gray` modes. `allow` suppresses confirmed business links; `gray` keeps the finding but lowers confidence and explains the business exception. Entries can include owner and RFC3339 expiration:

```bash
blacklink-scanner data allow add REGEX:trusted\\.example \
  --mode gray \
  --owner SOC \
  --expires 2099-01-01T00:00:00Z \
  --reason "Known partner domain pattern"
```

Authorized enterprise threat feeds can be adapted with a `.blsrc` JSON config and imported into `.bltip`:

```bash
blacklink-scanner data enterprise update --config enterprise-sources.blsrc
```

See `docs/example-enterprise-sources.blsrc` for a starter config. Keep API tokens in environment variables and reference them with `token_env`; do not hard-code secrets in the config file.

New `.bltip` packages include a payload SHA-256 integrity hash, producer metadata, source summaries, and source-health fields such as previous entry count, consecutive failures, and last error.

`data status` and the GUI Threat Package window flag source-health risks such as repeated failures and sharp entry-count drops/spikes.

Rule package saves and exports use atomic replacement with a temporary file and short-lived `.bak` backup so interrupted writes are less likely to corrupt the active `.bltip` package.

When a page is protected by Cloudflare/WAF/anti-bot challenge, BlackLink records the protection state in scan errors and continues the scan. It does not attempt to bypass access controls; authorized enterprise scans should use allowlisted source networks, owner-provided access, or server-side logs for protected assets.

Update behavior is source-synchronized:

- Successful source update replaces that source's previous entries with the current feed.
- Failed source update keeps that source's previous entries.
- Source fetches use bounded retries and fallback URLs where available.
- Custom analyst rules are never touched by internet source synchronization.

Domestic China-based threat-intelligence platforms such as ThreatBook/微步在线, QAX/奇安信, CNCERT-related sharing channels, and other enterprise feeds are better handled as authenticated enterprise adapters because they usually require API keys, contracts, or portal access. They are not hard-coded into the default no-key updater; their indicators can be imported through `.blsrc`, added through custom rules, or packaged into `.bltip` for offline handoff.

## Custom Analyst Rules

Custom rules are saved into the same `.bltip` package with `source = "custom"`.
They can be domains, exact URLs, IP addresses, CIDR ranges, `*.example.com` wildcards, `REGEX:` rules, or `KEYWORD:` rules. BlackLink infers the indicator type when saving the package.

CLI:

```bash
blacklink-scanner data custom add suspicious.example \
  --threat-type phishing \
  --severity high \
  --description "Confirmed during incident IR-2026-001" \
  --confidence 0.95

blacklink-scanner data custom list
blacklink-scanner data custom remove suspicious.example
```

GUI:

- Open the app.
- Click **Custom Rules**.
- Add, edit, delete, and list analyst-maintained rules.
- Changes are written back to the local `.bltip` package.

## Reports

`--format all` writes:

- JSON scan report
- HTML scan report
- Markdown incident-response worksheet

JSON here is a report output format, not a rule-package import/export format.

## Build

```bash
cargo build --release
```

## Project Layout

```text
src/
  cli.rs
  config.rs
  gui.rs
  model.rs
  crawler/
  detector/
  report/
data/
  blacklist.txt
docs/
```



## Scan Profiles (CLI/GUI parity)

Built-in profiles:

| Profile | Use case |
| --- | --- |
| `quick` | Shallow triage (depth 2, smaller page budget) |
| `incident` | Default IR posture (verify + DNS on) |
| `deep` | Higher coverage / optional JS render defaults |
| `offline` | Conservative concurrency for air-gapped use |

CLI:

```bash
blacklink-scanner profile list
blacklink-scanner scan https://example.com --profile incident --format all
blacklink-scanner batch examples/targets.txt --profile quick
```

GUI: choose the same profiles on **New Scan** / **Settings**. Both shells run through `ScanService` and write `policy_audit` into reports.

## Exit Codes

| Code | Meaning |
| --- | --- |
| `0` | Success; no open High/Critical findings (unless `--fail-on-any-finding`) |
| `1` | Runtime / scan failure |
| `2` | Success, but open risk findings present |
| `3` | Invalid arguments / target / profile |



## Case History (CLI/GUI parity)

Completed scans are autosaved to a local SQLite case database:

- Default path: `cases/cases.db` next to the executable (or `./cases/cases.db`)

```bash
blacklink-scanner case status
blacklink-scanner case list --limit 20
blacklink-scanner case show case-YYYYMMDD...
blacklink-scanner case export case-YYYYMMDD... -o case.json
blacklink-scanner case note case-YYYYMMDD... "IR follow-up"
blacklink-scanner case delete case-YYYYMMDD...
```

GUI **History** page opens the same store. Findings triage in the GUI updates the active case.

## SARIF output

```bash
blacklink-scanner scan https://example.com --profile incident --format sarif -o report.sarif
# or with all artifacts:
blacklink-scanner scan https://example.com --format all
```

SARIF 2.1.0 results include severity level, fingerprints, evidence locations, and policy audit metadata for CI/pipeline import.


## Declarative Extract Packs

Example multi-stack IR peels (PHP/Java/.NET/static) for offline and live scan parity.
Also listed under lacklink-scanner features and GUI Scan advanced (hint + tooltip).

`ash
blacklink-scanner extract dump.html --extract-pack examples/extract-packs/multi-stack-ir-peels.json
blacklink-scanner extract examples/fixtures/static/pack-multistack-ir.html --extract-pack examples/extract-packs/multi-stack-ir-peels.json --external-only
blacklink-scanner scan https://example.com --extract-pack examples/extract-packs/multi-stack-ir-peels.json --i-am-authorized
`

Relative pack paths resolve via cwd, repo parents, and executable-adjacent search (see docs/extract-pack.md). Packs are opt-in (not auto-loaded).

See docs/extract-pack.md and examples/extract-packs/.

## Engineering standards

- Security policy: [SECURITY.md](SECURITY.md)
- Contributing / gates: [CONTRIBUTING.md](CONTRIBUTING.md)
- Secure SDLC + resource + modularity: [docs/SECURE-SDLC.md](docs/SECURE-SDLC.md)
- Engineering hygiene (offline gate ladder): [docs/ENGINEERING-HYGIENE.md](docs/ENGINEERING-HYGIENE.md)
- Footprint policy code: `src/resource.rs` (GUI F1 / CLI help: ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence)
- Modularity: [docs/MODULARITY.md](docs/MODULARITY.md)


## Detection packs (Detection-as-Data)

Prefer declarative packs under `examples/` over new peel depths. See `examples/PACKS.md`.

- GUI: Dashboard → **IR pack scan** / **Detection-as-Data packs**
- CLI: `scan --extract-pack examples/extract-packs/web-compromise-sinks.json --heuristic-pack examples/heuristic-packs/ir-url-indicators.json --i-am-authorized <URL>`
## Local API & monitor

- Local HTTP API: [docs/local-api.md](docs/local-api.md)
- Continuous monitoring: [docs/monitor.md](docs/monitor.md)

## Architecture & Roadmap

- Active redesign: [docs/REDESIGN-v3.md](docs/REDESIGN-v3.md) (platform quality)
- Living architecture: [ARCHITECTURE.md](ARCHITECTURE.md)
- Progress log: [docs/IMPLEMENTATION-v2-progress.md](docs/IMPLEMENTATION-v2-progress.md)
- Foundation plan: [docs/REDESIGN-v2.md](docs/REDESIGN-v2.md)
- ADRs: [docs/adr/](docs/adr/)

## License

MIT


## Offline fixture extraction

Use the same extractors as live scans without network:

```bash
blacklink-scanner extract examples/fixtures/php/comment-inject.html --external-only
blacklink-scanner extract examples/fixtures/js/obfuscated.js --format json
```

Sample fixtures live under `examples/fixtures/{static,php,jsp,asp,js}/`.

