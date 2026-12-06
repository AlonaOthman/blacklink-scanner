//! Help path routing and root help.
use super::super::Lang;

pub(crate) fn clean_zh_help(path: &[&str]) -> &'static str {
    match path {
        [] => include_str!("../../help_zh/root.txt"),
        ["features"] => include_str!("../../help_zh/features.txt"),
        ["extract"] => include_str!("../../help_zh/extract.txt"),
        ["api"] => include_str!("../../help_zh/api.txt"),
        ["monitor"] => include_str!("../../help_zh/monitor.txt"),
        ["monitor", _] => include_str!("../../help_zh/monitor.txt"),
        ["scan"] => include_str!("../../help_zh/scan.txt"),
        ["batch"] => include_str!("../../help_zh/batch.txt"),
        ["gui"] => include_str!("../../help_zh/gui.txt"),
        ["profile"] => include_str!("../../help_zh/profile.txt"),
        ["profile", _] => include_str!("../../help_zh/profile.txt"),
        ["case"] => include_str!("../../help_zh/case.txt"),
        ["case", "findings"] => include_str!("../../help_zh/case_findings.txt"),
        ["case", "evidence"] => include_str!("../../help_zh/case_evidence.txt"),
        ["case", "bulk-triage"] => include_str!("../../help_zh/case_bulk_triage.txt"),
        ["case", _] => include_str!("../../help_zh/case.txt"),
        ["data"] => include_str!("../../help_zh/data.txt"),
        ["data", "update"] => include_str!("../../help_zh/data_update.txt"),
        ["data", "status"] => include_str!("../../help_zh/data_status.txt"),
        ["data", "export"] => include_str!("../../help_zh/data_export.txt"),
        ["data", "import"] => include_str!("../../help_zh/data_import.txt"),
        ["data", "verify"] => include_str!("../../help_zh/data_verify.txt"),
        ["data", "cleanup"] => include_str!("../../help_zh/data_cleanup.txt"),
        ["data", "custom"] => include_str!("../../help_zh/data_custom.txt"),
        ["data", "custom", "add"] => include_str!("../../help_zh/custom_add.txt"),
        ["data", "custom", "remove"] => include_str!("../../help_zh/custom_remove.txt"),
        ["data", "custom", "list"] => include_str!("../../help_zh/custom_list.txt"),
        ["data", "allow"] => include_str!("../../help_zh/data_allow.txt"),
        ["data", "allow", "add"] => include_str!("../../help_zh/allow_add.txt"),
        ["data", "allow", "remove"] => include_str!("../../help_zh/allow_remove.txt"),
        ["data", "allow", "list"] => include_str!("../../help_zh/allow_list.txt"),
        ["data", "enterprise"] => include_str!("../../help_zh/data_enterprise.txt"),
        ["data", "heuristic-pack"] => include_str!("../../help_zh/data_heuristic_pack.txt"),
        ["data", "heuristic-pack", "sign"] => {
            include_str!("../../help_zh/data_heuristic_pack_sign.txt")
        }
        ["data", "heuristic-pack", "verify"] => {
            include_str!("../../help_zh/data_heuristic_pack_verify.txt")
        }
        _ => include_str!("../../help_zh/root.txt"),
    }
}

pub(crate) fn help_path(args: &[String]) -> Vec<&str> {
    let mut path = Vec::new();
    let mut skip_next = false;

    for arg in args.iter().skip(1) {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg == "help" {
            continue;
        }
        if arg == "--lang" {
            skip_next = true;
            continue;
        }
        if arg.starts_with("--lang=") || arg == "--help" || arg == "-h" {
            continue;
        }
        if arg.starts_with('-') {
            continue;
        }
        path.push(arg.as_str());
    }

    path
}

pub(crate) fn help_root(lang: Lang) -> &'static str {
    lang.t(
        // ZH body also in help_zh/root.txt (clean_zh path); keep in sync.
        r#"
BlackLink Scanner - 网络安全应急响应黑链检测工具

用法:
  blacklink-scanner [选项] <命令>

命令:
  scan        扫描目标 URL（需 --i-am-authorized；可叠加 extract/heuristic pack）
  batch       从文件批量扫描 URL
  extract     离线从本地 HTML/JS 样本提取链接（无网络；可 --extract-pack）
  profile     查看/校验扫描配置档（quick/incident/deep/offline）
  case        管理案件/历史（list/triage/export SARIF packAudit / .blcase）
  monitor     持续监控任务（add/tick/run；需授权；成功写入案件库）
  api         启动本机 loopback HTTP API（scan/case export/monitor）
  data        管理本地 .bltip 威胁情报包
  features    查看扫描能力、规则包与导出交接说明
  gui         启动桌面图形界面（与 CLI/API 同源核心）
  help        显示帮助

全局选项:
  --lang <zh|en>     输出语言，默认 zh
  -h, --help         显示帮助
  -V, --version      显示版本

资源与延迟:
  GUI F1 资源标签与 features 说明对齐（约 4FPS / 500ms / 3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存）

SOC 快速路径:
  1) 授权扫描 + 规则包: scan --help / examples/PACKS.md
  2) 分诊与交接: case triage · case export -o out.sarif
  3) 持续监控: monitor add URL --i-am-authorized · monitor tick
  4) 本机 API: api --help · GET /api/v1/cases/{id}/export?format=sarif

示例:
  blacklink-scanner scan https://example.com --profile incident --i-am-authorized
  blacklink-scanner case export <CASE_ID> -o out.sarif
  blacklink-scanner monitor add https://example.com --interval 60 --i-am-authorized
  blacklink-scanner gui
"#,
        r#"
BlackLink Scanner - web security incident-response link scanner

Usage:
  blacklink-scanner [OPTIONS] <COMMAND>

Commands:
  scan        Scan a target URL (requires --i-am-authorized; optional extract/heuristic packs)
  batch       Batch scan URLs from a file
  extract     Offline extract links from local HTML/JS (no network; optional --extract-pack)
  profile     List/show/validate scan profiles (quick/incident/deep/offline)
  case        Manage cases/history (list/triage/export SARIF packAudit / .blcase)
  monitor     Continuous monitoring jobs (add/tick/run; auth required; writes cases)
  api         Local loopback HTTP API (scan/case export/monitor)
  data        Manage the local .bltip threat package
  features    Explain scan features, packs, and export handoff
  gui         Desktop GUI (same core as CLI/API)
  help        Show help

Global Options:
  --lang <zh|en>     Output language, default zh
  -h, --help         Show help
  -V, --version      Show version

Resources & latency:
  GUI F1 Resources Label aligns with features (~4FPS / 500ms / 3s · log 120/400 · mid-scan ~16 pages · progress ~8 · free evidence memory)

SOC quick path:
  1) Authorized scan + packs: scan --help / examples/PACKS.md
  2) Triage & handoff: case triage · case export -o out.sarif
  3) Continuous monitor: monitor add URL --i-am-authorized · monitor tick
  4) Local API: api --help · GET /api/v1/cases/{id}/export?format=sarif

Examples:
  blacklink-scanner scan https://example.com --profile incident --i-am-authorized
  blacklink-scanner scan https://example.com --extract-pack examples/extract-packs/db-admin-sinks.json \
    --heuristic-pack examples/heuristic-packs/db-console-exposure.json --i-am-authorized
  blacklink-scanner extract examples/fixtures/static/pack-soc-scenario-sinks.html \
    --extract-pack examples/extract-packs/db-admin-sinks.json --external-only
  blacklink-scanner case export <CASE_ID> -o out.sarif
  blacklink-scanner monitor add https://example.com --interval 60 --i-am-authorized
  blacklink-scanner features
  blacklink-scanner gui
"#,
    )
}

