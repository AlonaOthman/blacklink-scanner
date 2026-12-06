# Continuous monitoring (blacklink.monitor.v1)

Local scheduled re-scan jobs for authorized IR follow-up. Shared by CLI, GUI Settings, and Local API.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Safety

- Each job stores `i_am_authorized`; scans are skipped with an error when false.
- Default DB: `<exe-dir>/monitor/monitor.db` (override with `BLACKLINK_MONITOR_DIR`).
- Diffs use existing case fingerprints (`case_store::diff_reports`).

## CLI

```bash
blacklink-scanner monitor add https://www.example.com --interval 120 --i-am-authorized --run-now
blacklink-scanner monitor list
blacklink-scanner monitor tick
blacklink-scanner monitor run --poll-secs 300
blacklink-scanner monitor pause mon-...
```

## API

- `GET /api/v1/monitor/jobs`
- `POST /api/v1/monitor/jobs` JSON `{ "target", "profile?", "interval_minutes?", "i_am_authorized", "run_now?" }`
- `POST /api/v1/monitor/tick`
- `POST /api/v1/monitor/jobs/{id}/run|pause|resume`
- `DELETE /api/v1/monitor/jobs/{id}`


## GUI (Settings)

Analyst path in the desktop (matches CLI/API):

1. Open **Scan** (key `2`) and check **I am authorized** (same gate as `--i-am-authorized`).
2. Open **Settings** (key `7` or `Ctrl+,`) → **Continuous monitoring**.
3. Confirm the green **Authorized (Scan)** pill; use **Go to Scan (auth)** if not authorized.
4. Set target URL (defaults to Scan page URL) and interval → **Add job**.
5. **Run due tick** (or wait for schedule). List rows show `auth=` and `case=last_case_id`.
6. **Open History handoff** → **Pipeline export** SARIF (packAudit), or CLI `case export <last_case_id> -o out.sarif`.

F1 help documents the same path. See [docs/local-api.md](local-api.md) for automation.

## GUI (Dashboard posture)

Dashboard **Continuous monitoring posture** (below KPI strip) shows job counts (total / active / unauthorized / with case), up to three job previews (`id | status | auth= | case=`), and actions: **Manage monitoring**, **Refresh jobs**, **Run due tick**, **Open History handoff**, **Go authorize Scan**.

Same store as Settings / CLI / API — no separate job database.

Global chrome **status bar** shows `Mon:active/total` (≤5s cache); click opens Settings.

## GUI (Dashboard / History)

Cross-page handoff for continuous monitoring (v3 #82):

1. **Dashboard → Next actions → Continuous monitoring** jumps to Settings monitor panel (authorize on Scan first).
2. When no in-memory report is loaded, Dashboard shows **Monitor & history handoff** (Settings + History path).
3. **History** empty library documents monitor → tick → pipeline export, with **Open continuous monitoring (Settings)**.
4. Active case **Pipeline export** accepts monitor `last_case_id` the same as post-scan cases (SARIF packAudit).
5. **Scan / Inventory / Findings** empty states also link **Continuous monitoring (Settings)** so analysts stay on the same loop without hunting key `7`.

F1 help lists the same loop. See Settings steps above.

## Case handoff after a successful run

Each successful monitor run writes `last_case_id` into the shared case DB. The case note is stamped `monitor:<job_id>` (optional `| job note`) so History shows a **Mon** badge without a separate provenance column. CLI `case list` Origin=Mon and API `monitor_origin` / `monitor_job_id` use the same stamp. Filter with `case list --monitor-only` or GUI History **Monitor origin only**. Findings **Active case context** shows the Mon badge and export actions when that case is open.

```bash
# From CLI
blacklink-scanner case export <last_case_id> -o out.sarif
blacklink-scanner case export-pack <last_case_id> -o handoff.blcase

# From Local API
curl -H "Authorization: Bearer $TOKEN" \
  "http://127.0.0.1:8787/api/v1/cases/<last_case_id>/export?format=sarif" -o out.sarif
```

GUI: Settings continuous monitoring (authorize on Scan first) → History **Pipeline export** (SARIF packAudit).

See [docs/local-api.md](local-api.md) · [SECURITY.md](../SECURITY.md).

