//! GUI and case help bodies.
use super::super::Lang;

pub(crate) fn help_gui(lang: Lang) -> &'static str {
    lang.t(
        include_str!("../../help_zh/gui.txt"),
        r#"
Start the desktop GUI (same ScanService / CaseStore core as CLI).

Usage:
  blacklink-scanner gui

Enterprise analyst desktop:
  - First-run welcome wizard; progressive disclosure shell-wide; post-scan next-step CTA; Findings auto-selects first open; F/B/S auto-advances; triage-complete export CTA; simple nav quieter (language/log in Settings); Scan three-step primary CTA; Settings daily-path card; History/Hosts empty states align to Scan→Findings; Rules skip-and-scan; shorter welcome + open-aware status; F1 dual-mode (simple 3-step vs full SOC map); README + CONTRIBUTING onboarding map
  - Keys 1–7 navigate workspaces · F1 / Shift+/ shortcuts · Esc closes help
  - L / Ctrl+L toggles log side panel (use Ctrl+L on Findings) · Ctrl+, opens Settings · Ctrl+Shift+E SARIF packAudit
  - Settings: compact density (SOC), log panel, safety defaults, local API / continuous monitoring
  - Continuous monitoring: authorize on Scan first, then add jobs; after tick export last_case_id via History / case export
  - Empty states on Scan / Inventory / Findings also jump to Settings continuous monitoring (parity with Dashboard/History)
  - Findings Active case context bar: case id / Mon badge / SARIF packAudit export / History handoff
  - Inventory shares the same Active case context bar (inventory JSON/CSV + optional case SARIF)
  - Scan result shares the Active case context bar (Open Findings + SARIF/HTML/JSON/IR + monitor handoff)
  - Status bar API:--/ok/err micro-posture (≤5s health probe when local API runs; click → Settings)
  - Findings triage keys match CLI case triage / bulk-triage; filter pack-rule for Detection-as-Data hits
  - Status bar semantic levels + bounded log ring buffer (resource discipline)
  - Resources & latency: ~4FPS scan / ~500ms active / ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load
  - Scenario launch / profiles / extract+heuristic packs align with CLI scan --help · profile · PACKS.md

Example:
  blacklink-scanner gui
  blacklink-scanner scan https://example.com --profile incident --extract-pack … --heuristic-pack … --i-am-authorized
  blacklink-scanner monitor add https://example.com --interval 60 --i-am-authorized
  blacklink-scanner case export <CASE_ID> -o out.sarif
"#,
    )
}

pub(crate) fn help_case(lang: Lang) -> &'static str {
    lang.t(
        include_str!("../../help_zh/case.txt"),
        r#"
Manage local scan cases/history (SQLite).

Usage:
  blacklink-scanner case status
  blacklink-scanner case list [--limit N] [--monitor-only]
  blacklink-scanner case show <CASE_ID>
  blacklink-scanner case findings <CASE_ID> [--format text|json] [--only-status STATUS] [--contains TEXT] [--hidden-only] [--injection-only] [--source-tag TAG] [--min-severity SEV] [--limit N] [--timeline] [--timeline-limit N]
  blacklink-scanner case evidence <CASE_ID> [--fingerprint FP|DOMAIN] [--contains TEXT] [--format text|json] [--limit N] [--hidden-only] [--injection-only] [--source-tag TAG]
  blacklink-scanner case iocs <CASE_ID> [--format text|json|csv|domains|urls] [--only-status STATUS] [--contains TEXT] [--hidden-only] [--injection-only] [--source-tag TAG] [--min-severity SEV] [-o FILE]
  blacklink-scanner case inventory <CASE_ID> [--format text|json] [--limit N] [--suspicious-only]
  blacklink-scanner case note <CASE_ID> <NOTE>
  blacklink-scanner case compare <LEFT_ID> <RIGHT_ID> [--format text|json]
  blacklink-scanner case triage <CASE_ID> <FINGERPRINT> [--status STATUS] [--note NOTE]
  blacklink-scanner case export <CASE_ID> -o <FILE.json|.blcase|.sarif|.html|.md>
  blacklink-scanner case export-pack <CASE_ID> -o <FILE.blcase>
  blacklink-scanner case import-pack <FILE.blcase>
  blacklink-scanner case delete <CASE_ID>

Default database:
  <executable-dir>/cases/cases.db

Notes:
  Finished scans autosave into the case DB. GUI History uses the same database for notes, triage write-back, and case compare.
  Monitor ticks stamp case notes as monitor:<job_id>; `case list` Origin=Mon / `--monitor-only` and API cases include monitor_origin/monitor_job_id (GUI History Mon filter parity).
  `.blcase` is a portable IR case pack (schema blacklink.case-pack.v1). `case export -o x.blcase` and `export-pack` write the envelope; `import-pack` upserts into local cases.db. Bare CaseRecord JSON from older exports still imports.
  `case export -o` also accepts pipeline formats by extension: `.sarif` (packAudit), `.html`, `.md` (IR Markdown) — GUI History pipeline export parity.
  Pipeline handoff examples (SOC):
    blacklink-scanner case export <ID> -o out.sarif
    blacklink-scanner case export <ID> -o out.html
    blacklink-scanner case export <ID> -o out.md
    blacklink-scanner case export-pack <ID> -o handoff.blcase
  SARIF exposes runs[].properties.packAudit (extract/heuristic paths) and pack-rule hits; parity with scan --format sarif / GUI Ctrl+Shift+E.
  API parity: GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase (loopback; token header when required).
  Export after triage so handoff artifacts include latest statuses (case triage / bulk-triage then export).
  Resources & latency (GUI-aligned; see features): ~4FPS / ~500ms / ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence memory
  findings / iocs share placement filters with the GUI Findings queue (hidden/injection/source-tag/min-severity/status/search).
  Text findings output includes evidence density (occ/hidden/inject/pages/tag mix) with review-ordered evidence timeline lines.
  Use `case evidence` for a full single-finding timeline (GUI Findings right-pane parity). `findings --timeline` expands steps in list mode.
"#,
    )
}

