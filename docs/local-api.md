# Local HTTP API (blacklink.local-api.v1)

Thin **loopback** shell over `ScanService`, `CaseStore`, and `MonitorStore` for internal automation.
CLI `api`, GUI Settings, and this document share the same core.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

Related: [SECURITY.md](../SECURITY.md) · [docs/monitor.md](monitor.md) · [ARCHITECTURE.md](../ARCHITECTURE.md) · `api --help`

## Safety

| Rule | Practice |
|------|----------|
| Bind | Default `127.0.0.1:8787` (loopback only) |
| Non-loopback | Requires `--allow-non-loopback` (trusted networks only) |
| Token | Optional `--token` or env `BLACKLINK_API_TOKEN` |
| Client auth | `Authorization: Bearer <token>` or `X-BlackLink-Token: <token>` |
| Scan / monitor run | Requires `i_am_authorized: true` (CLI `--i-am-authorized` / GUI checkbox parity → `policy_audit`) |
| Defensive IR only | No exploit endpoints; authorized targets only |

## Start

```bash
blacklink-scanner api --bind 127.0.0.1:8787 --token dev-secret
blacklink-scanner api --help
```

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/v1/health` | Liveness + case count |
| GET | `/api/v1/version` | Schema/version (`blacklink.local-api.v1`) |
| GET | `/api/v1/cases` | Recent case summaries |
| GET | `/api/v1/cases/{id}` | Full case record |
| GET | `/api/v1/cases/{id}/findings` | Findings list + evidence density/timeline (CLI `case findings` JSON parity) |
| GET | `/api/v1/cases/{id}/evidence?fingerprint=` | Single-finding evidence timeline (CLI `case evidence` parity) |
| GET | `/api/v1/cases/{id}/export?format=` | Pipeline export: `sarif` · `html` · `md` · `json` · `blcase` |
| POST | `/api/v1/scan` | Run scan (blocking JSON report; optional case autosave) |
| POST | `/api/v1/cases/{id}/triage` | Triage one finding |
| GET | `/api/v1/monitor/jobs` | List monitor jobs |
| POST | `/api/v1/monitor/jobs` | Add monitor job |
| GET | `/api/v1/monitor/jobs/{id}` | Show job |
| DELETE | `/api/v1/monitor/jobs/{id}` | Delete job |
| POST | `/api/v1/monitor/jobs/{id}/pause` | Pause job |
| POST | `/api/v1/monitor/jobs/{id}/resume` | Resume job |
| POST | `/api/v1/monitor/jobs/{id}/run` | Run job once |
| POST | `/api/v1/monitor/tick` | Run all due jobs |

### GET /api/v1/cases/{id}/export

Pipeline handoff parity with GUI History **Pipeline export** and CLI `case export`.

| `format` | Artifact |
|----------|----------|
| `sarif` | SARIF 2.1 + `runs[].properties.packAudit` (extract/heuristic paths) + pack-rule hits |
| `html` | HTML report (includes pack audit panel when packs applied) |
| `md` | Incident-response Markdown |
| `json` | Report / case JSON |
| `blcase` | Portable case pack (`blacklink.case-pack.v1`) |

```bash
curl -H "Authorization: Bearer dev-secret" \
  "http://127.0.0.1:8787/api/v1/cases/{id}/export?format=sarif" -o out.sarif

# CLI parity
blacklink-scanner case export {id} -o out.sarif
```

### POST /api/v1/scan

```json
{
  "target": "https://example.com",
  "profile": "incident",
  "i_am_authorized": true,
  "max_depth": 2,
  "save_case": true,
  "extract_packs": ["examples/extract-packs/db-admin-sinks.json"],
  "heuristic_packs": ["examples/heuristic-packs/db-console-exposure.json"]
}
```

Notes:

- `i_am_authorized` is required for execution (rejected / audited when false).
- `extract_packs` / `heuristic_packs` are optional Detection-as-Data paths (same as CLI `--extract-pack` / `--heuristic-pack`; GUI Scenario launch pairs). Applied via `api::apply_api_scan_body_to_config` into `ScanService` config (one product surface).
- Optional: `heuristic_pack_signing_key`, `require_heuristic_pack_signature` (CLI HMAC gate parity).
- `block_private_redirects` defaults **true** (CLI/GUI secure default; set `false` only for lab).
- Successful scans with `save_case` write the shared case DB used by History / `case export` / export endpoint.

### POST /api/v1/cases/{id}/triage

```json
{
  "fingerprint": "…",
  "status": "false_positive",
  "note": "CDN asset"
}
```

Status wire: `open` · `confirmed` · `false_positive` · `suppressed` (aliases like `fp` may be accepted).

### Monitor

```json
POST /api/v1/monitor/jobs
{
  "target": "https://example.com",
  "profile": "incident",
  "interval_minutes": 60,
  "i_am_authorized": true,
  "run_now": false,
  "note": "soc-followup"
}
```

- Jobs without `i_am_authorized: true` can be stored but **execution** (tick/run) skips scanning with an error (CLI parity).
- Successful runs autosave cases and diff vs previous `last_case_id`.
- Handoff: `GET /api/v1/cases/{last_case_id}/export?format=sarif` or CLI `case export`.

See [docs/monitor.md](monitor.md).

## SOC quick path (API)

```text
1) POST /scan (i_am_authorized + optional packs)  OR  monitor jobs + tick
2) POST /cases/{id}/triage
3) GET  /cases/{id}/export?format=sarif   # packAudit handoff
```

Matches root help / README / GUI: authorize → packs → scan|monitor → triage → export.

## Related CLI

```bash
blacklink-scanner api --help
blacklink-scanner case export <ID> -o out.sarif
blacklink-scanner monitor add URL --interval 60 --i-am-authorized
blacklink-scanner scan --help
```
