//! Profile / extract / API / monitor help bodies.
use super::super::Lang;

pub(crate) fn help_profile(lang: Lang) -> &'static str {
    lang.t(
        include_str!("../../help_zh/profile.txt"),
        r#"
Scan profiles (presets) for CLI and GUI parity.

Usage:
  blacklink-scanner profile list
  blacklink-scanner profile show <quick|incident|deep|offline>
  blacklink-scanner profile validate <FILE.toml>
  blacklink-scanner scan --profile incident --i-am-authorized <URL>
  blacklink-scanner scan --profile-file profiles/incident-strict.toml --i-am-authorized <URL>

Notes:
  Profiles set depth/concurrency/timeout defaults; explicit scan/batch flags still override.
  GUI Scan profile selector matches these presets (Scan readiness / Settings parity).
  Layer Detection-as-Data packs with --extract-pack / --heuristic-pack (GUI Scenario launch pairs them).
  Authorization still requires --i-am-authorized (GUI Scan checkbox parity).
  After scan: case export / History pipeline export for SARIF packAudit handoff.
  Resources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory · compact layout lowers draw load

Profiles:
  quick     shallow/fast triage
  incident  default IR balance (GUI default)
  deep      broader crawl / verification
  offline   no online intel refresh assumptions

Example:
  blacklink-scanner scan https://target.example/ --profile incident \
    --extract-pack examples/extract-packs/db-admin-sinks.json \
    --heuristic-pack examples/heuristic-packs/db-console-exposure.json \
    --i-am-authorized
  blacklink-scanner case export <CASE_ID> -o out.sarif
"#,
    )
}

pub(crate) fn help_extract(lang: Lang) -> &'static str {
    lang.t(
        r#"
离线链接提取（无网络）

用法:
  blacklink-scanner extract <PATH> [--base-url URL] [--format text|json] [--external-only] [--source-tag TAG] [--extract-pack PATH]

说明:
  对本地 HTML/JS fixture 运行与扫描相同的提取器（含 JS 去混淆 / 注入还原）。
  适合应急样本离线研判与回归验证，不发起网络请求。

示例:
  blacklink-scanner extract examples/fixtures/static/hidden-seo.html --external-only
  blacklink-scanner extract examples/fixtures/js/obfuscated.js --format json
  blacklink-scanner extract examples/fixtures/php/comment-inject.html --base-url https://victim.example/
  blacklink-scanner extract examples/fixtures/php/http-clients.html --external-only
  blacklink-scanner extract examples/fixtures/asp/powershell-download.html --source-tag server-injection --external-only
  blacklink-scanner extract examples/fixtures/static/base-hijack.html --external-only
  blacklink-scanner extract examples/fixtures/static/cloaking-seo.html --external-only
  blacklink-scanner extract examples/fixtures/js/spa-router-hooks.js --external-only
  blacklink-scanner extract examples/fixtures/static/robots-meta-pack.html --extract-pack examples/extract-packs/demo-seo-sinks.json --external-only
  blacklink-scanner extract examples/fixtures/static/pack-multistack-ir.html --extract-pack examples/extract-packs/multi-stack-ir-peels.json --external-only
  blacklink-scanner extract examples/fixtures/static/sw-worker-multilang.html --external-only
  blacklink-scanner extract examples/fixtures/static/ir-seo-campaign.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-webshell-stack.html --source-tag server-injection --external-only
  blacklink-scanner extract examples/fixtures/static/ir-importmap-modulepreload.html --source-tag importmap --external-only
  blacklink-scanner extract examples/fixtures/static/ir-dom-createelement-inject.html --source-tag javascript --external-only
  blacklink-scanner extract examples/fixtures/php/ir-composite.html --external-only
  blacklink-scanner extract examples/fixtures/jsp/ir-java-composite.html --external-only
  blacklink-scanner extract examples/fixtures/asp/ir-aspnet-composite.html --external-only
  blacklink-scanner extract examples/fixtures/static/ir-static-composite.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-magento-stack.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-shopify-stack.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-thinkphp-ecommerce.html --external-only
  blacklink-scanner extract examples/fixtures/js/ir-obfuscated-loader.js --external-only

资源与延迟（GUI 对齐；详见 features）: 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 日志简约120/完整400 · 缓存回收约每 16 页 · 进度约每 8 页 · Findings 可释放证据内存 · 紧凑布局降低绘制负荷
"#,
        r#"
Offline link extraction (no network)

Usage:
  blacklink-scanner extract <PATH> [--base-url URL] [--format text|json] [--external-only] [--source-tag TAG] [--extract-pack PATH]

Notes:
  Runs the same extractors as live scans (including JS deobfuscation / injection recovery)
  against a local HTML/JS fixture. Useful for air-gapped IR samples and regression checks.

Examples:
  blacklink-scanner extract examples/fixtures/static/hidden-seo.html --external-only
  blacklink-scanner extract examples/fixtures/js/obfuscated.js --format json
  blacklink-scanner extract examples/fixtures/php/comment-inject.html --base-url https://victim.example/
  blacklink-scanner extract examples/fixtures/php/http-clients.html --external-only
  blacklink-scanner extract examples/fixtures/asp/powershell-download.html --source-tag server-injection --external-only
  blacklink-scanner extract examples/fixtures/static/base-hijack.html --external-only
  blacklink-scanner extract examples/fixtures/static/cloaking-seo.html --external-only
  blacklink-scanner extract examples/fixtures/js/spa-router-hooks.js --external-only
  blacklink-scanner extract examples/fixtures/static/robots-meta-pack.html --extract-pack examples/extract-packs/demo-seo-sinks.json --external-only
  blacklink-scanner extract examples/fixtures/static/pack-multistack-ir.html --extract-pack examples/extract-packs/multi-stack-ir-peels.json --external-only
  blacklink-scanner extract examples/fixtures/static/sw-worker-multilang.html --external-only
  blacklink-scanner extract examples/fixtures/static/ir-seo-campaign.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-webshell-stack.html --source-tag server-injection --external-only
  blacklink-scanner extract examples/fixtures/static/ir-importmap-modulepreload.html --source-tag importmap --external-only
  blacklink-scanner extract examples/fixtures/static/ir-dom-createelement-inject.html --source-tag javascript --external-only
  blacklink-scanner extract examples/fixtures/php/ir-composite.html --external-only
  blacklink-scanner extract examples/fixtures/jsp/ir-java-composite.html --external-only
  blacklink-scanner extract examples/fixtures/asp/ir-aspnet-composite.html --external-only
  blacklink-scanner extract examples/fixtures/static/ir-static-composite.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-magento-stack.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-shopify-stack.html --external-only
  blacklink-scanner extract examples/fixtures/php/ir-thinkphp-ecommerce.html --external-only
  blacklink-scanner extract examples/fixtures/js/ir-obfuscated-loader.js --external-only

Resources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory · compact layout lowers draw load
"#,
    )
}

pub(crate) fn help_api(lang: Lang) -> &'static str {
    lang.t(
        "\u{542f}\u{52a8}\u{672c}\u{673a} loopback HTTP API\n\n\u{7528}\u{6cd5}:\n  blacklink-scanner api [--bind 127.0.0.1:8787] [--token SECRET] [--profile incident]\n\n\u{8bf4}\u{660e}:\n  \u{4ec5}\u{7ed1}\u{5b9a}\u{56de}\u{73af}\u{5730}\u{5740}\u{ff08}\u{9ed8}\u{8ba4} 127.0.0.1:8787\u{ff09}\u{ff1b}\u{975e}\u{56de}\u{73af}\u{9700} --allow-non-loopback\n  \u{53ef}\u{9009} Bearer Token\u{ff08}--token \u{6216}\u{73af}\u{5883}\u{53d8}\u{91cf} BLACKLINK_API_TOKEN\u{ff09}\n  \u{8584}\u{5c01}\u{88c5} ScanService / CaseStore\u{ff0c}\u{4e0e} CLI/GUI \u{540c}\u{6e90}\n\n\u{7aef}\u{70b9}:\n  GET  /api/v1/health\n  GET  /api/v1/cases\n  GET  /api/v1/cases/{id}\n  GET  /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase\n  POST /api/v1/scan          JSON: targets/target, i_am_authorized=true, profile?\n  POST /api/v1/cases/{id}/triage  JSON: fingerprint, status?, note?\n\n\u{793a}\u{4f8b}:\n  blacklink-scanner api --token dev-secret\n  curl -H \"Authorization: Bearer dev-secret\" http://127.0.0.1:8787/api/v1/health\n\n\n资源与延迟（GUI 对齐；详见 features）: 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 日志简约120/完整400 · 缓存回收约每 16 页 · 进度约每 8 页 · Findings 可释放证据内存",
        "Start local loopback HTTP API\n\nUsage:\n  blacklink-scanner api [--bind 127.0.0.1:8787] [--token SECRET] [--profile incident]\n\nNotes:\n  Loopback-only by default (127.0.0.1:8787); non-loopback requires --allow-non-loopback\n  Optional bearer token (--token or BLACKLINK_API_TOKEN)\n  Thin shell over ScanService / CaseStore (same core as CLI/GUI)\n\nEndpoints:\n  GET  /api/v1/health\n  GET  /api/v1/cases\n  GET  /api/v1/cases/{id}\n  GET  /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase\n       # SARIF includes packAudit (extract/heuristic paths) and pack-rule hits\n  POST /api/v1/scan          JSON: targets/target, i_am_authorized=true, profile?, extract_packs?, heuristic_packs?, require_heuristic_pack_signature?, block_private_redirects?\n  POST /api/v1/cases/{id}/triage  JSON: fingerprint, status?, note?\n  GET  /api/v1/monitor/jobs\n  POST /api/v1/monitor/jobs  JSON: target, i_am_authorized=true, profile?, interval_minutes?, note?, run_now?\n  GET  /api/v1/monitor/jobs/{id}\n  POST /api/v1/monitor/jobs/{id}/pause|resume|run\n  DELETE /api/v1/monitor/jobs/{id}\n  POST /api/v1/monitor/tick\n\nAuthorization:\n  POST /scan and monitor execution require i_am_authorized=true (CLI --i-am-authorized / GUI Scan checkbox parity).\n  Successful monitor runs write cases; export SARIF packAudit via /cases/{id}/export.\n\nExamples:\n  blacklink-scanner api --token dev-secret\n  curl -H \"Authorization: Bearer dev-secret\" http://127.0.0.1:8787/api/v1/health\n  curl -H \"Authorization: Bearer dev-secret\" \"http://127.0.0.1:8787/api/v1/cases/{id}/export?format=sarif\" -o out.sarif\n\n\nResources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory",
    )
}

pub(crate) fn help_monitor(lang: Lang) -> &'static str {
    lang.t(
        include_str!("../../help_zh/monitor.txt"),
        r#"
Continuous monitoring jobs (local SQLite + ScanService).

Usage:
  blacklink-scanner monitor status
  blacklink-scanner monitor list [--limit N] [--format text|json]
  blacklink-scanner monitor add <URL> [--profile incident] [--interval MIN] [--i-am-authorized] [--note TEXT] [--run-now]
  blacklink-scanner monitor show <JOB_ID> [--format text|json]
  blacklink-scanner monitor pause|resume|delete <JOB_ID>
  blacklink-scanner monitor set-interval <JOB_ID> <MINUTES>
  blacklink-scanner monitor once <JOB_ID>
  blacklink-scanner monitor tick [--limit N] [--format text|json]
  blacklink-scanner monitor run [--poll-secs 60] [--max-ticks N]

Default database:
  <executable-dir>/monitor/monitor.db  (override: BLACKLINK_MONITOR_DIR)

Notes:
  Jobs require --i-am-authorized to actually scan (policy gate). Unauthorized jobs can be stored but tick/run skip scanning.
  Each successful run autosaves a case and diffs vs previous last_case_id.
  Handoff: export last_case_id as SARIF packAudit / .blcase (GUI History pipeline export parity).
    blacklink-scanner case export <CASE_ID> -o out.sarif
    blacklink-scanner case export-pack <CASE_ID> -o handoff.blcase
    API: GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase
  GUI Settings requires Scan-page authorization checkbox (writes i_am_authorized=true).
  GUI Settings / Local API / CLI share the same monitor store.

Resources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory · compact layout lowers draw load

API:
  GET/POST /api/v1/monitor/jobs (POST JSON needs i_am_authorized=true for execution)
  GET /api/v1/monitor/jobs/{id}
  POST /api/v1/monitor/jobs/{id}/pause|resume|run
  DELETE /api/v1/monitor/jobs/{id}
  POST /api/v1/monitor/tick
"#,
    )
}

