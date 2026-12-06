//! Features / Detection-as-Data help bodies.
use super::super::Lang;

pub(crate) fn feature_help_text(lang: Lang) -> &'static str {
    lang.t(
        r#"
BlackLink Scanner 功能说明

用法:
  blacklink-scanner features

扫描深度:
  控制从主 URL 向站内关联页面递归扫描的层级。深度越高覆盖越广，但耗时和队列规模也会增加。

最大页面:
  限制本次任务最多处理多少个页面，防止大型站点或参数陷阱导致扫描无限膨胀。

并发:
  同时请求的页面数量。提高并发可以加快扫描，但也会增加目标站压力和本机资源消耗。

请求超时 / 重试 / 间隔:
  用于控制弱网络或慢站点下的稳定性。请求间隔可以降低对目标站点的访问压力。

断点续扫:
  使用 SQLite 状态库保存恢复必需的队列、处理中和已完成页面。异常退出后再次扫描同一目标，可接着未完成部分继续。状态库采用 WAL、批量写入和耗时节流，减少频繁写盘。

动态渲染:
  使用本机 Edge/Chrome Headless 在授权场景下渲染页面，用于发现普通 HTML 中看不到、由 JavaScript 插入的链接。不用于绕过 WAF 或防护挑战。

DNS 解析:
  解析发现的域名 IP，并与 .bltip 规则包中的 IP/CIDR 情报比对，用于发现域名未命中但解析 IP 可疑的情况。

外链跳转验证:
  主动请求发现的外链，记录状态码、最终跳转地址和跳转链，帮助识别藏在重定向后的黑链。

URL 参数去重:
  smart 会丢弃常见追踪、分页、搜索陷阱参数，但保留可能改变内容或跳转目标的参数；path 忽略全部参数；full 保留全部参数。

基线对比:
  载入历史 .blbase 基线，只突出新增外链、新增可疑域名和新增风险变化。

白名单:
  维护企业确认可信的域名、URL、IP、CIDR 或正则规则，可设置原因、维护人和过期时间，用于降低误报。

Extract-pack（声明式剥链包）:
  离线/在线统一的 detection-as-data 绝对 URL 恢复包（blacklink.extract-pack.v1）。
  推荐企业多栈包: examples/extract-packs/multi-stack-ir-peels.json（PHP/Java/.NET/static）。
  演示包: examples/extract-packs/demo-seo-sinks.json。Web 入侵包: examples/extract-packs/web-compromise-sinks.json。CMS/SEO 包: examples/extract-packs/cms-seo-inject-sinks.json。供应链脚本包: examples/extract-packs/supply-chain-script-sinks.json。跳转混淆包: examples/extract-packs/redirect-obfuscation-sinks.json。实时/Worker 包: examples/extract-packs/websocket-worker-sinks.json。追踪信标包: examples/extract-packs/tracking-beacon-sinks.json。邮件钓鱼包: examples/extract-packs/mail-phish-sinks.json。媒体嵌入包: examples/extract-packs/media-embed-sinks.json。远程接入包: examples/extract-packs/remote-access-sinks.json。K8s/服务网格包: examples/extract-packs/k8s-service-mesh-sinks.json。消息队列包: examples/extract-packs/message-queue-sinks.json。密钥管理包: examples/extract-packs/secrets-manager-sinks.json。数据库控制台包: examples/extract-packs/db-admin-sinks.json。
  用法: --extract-pack <PATH>（可重复）。相对路径会在 cwd、仓库父目录与可执行文件旁解析。
  示例: blacklink-scanner extract examples/fixtures/static/pack-multistack-ir.html --extract-pack examples/extract-packs/multi-stack-ir-peels.json --external-only

启发式规则包（heuristic-pack）:
  声明式 URL 启发式（blacklink.heuristic-pack.v1），可与 extract-pack 场景配对。
  示例: ir-url-indicators / ci-cd-registry-exposure / cloud-console-exposure / secret-config-exposure / backup-storage-exposure / observability-ui-exposure / mq-broker-exposure / vault-secrets-exposure / db-console-exposure。
  GUI 场景预设与 Dashboard「场景启动」会自动配对 extract + heuristic。
  完整场景表: examples/PACKS.md；CLI 示例: scan --help。

资源与延迟（与 GUI F1 资源标签 / resource.rs 对齐）:
  - GUI 刷新：扫描约 4FPS · 活动约 500ms · 空闲约 3s
  - 日志上限：简约 120 / 完整 400 行
  - 扫描中缓存回收约每 16 页 · 进度附带发现约每 8 页
  - Findings 可释放证据内存（扫后自动 / 手动）· 紧凑布局降低绘制负荷
  - 企业上限示意：外链约 2K · 片段约 512 · 命中约 64 · 发现文本约 2K · 说明/建议约 16

导出交接 (Detection-as-Data):
  扫描/分诊后导出 SARIF/HTML/IR/JSON，产物含 packAudit（extract/heuristic 路径）与 pack-rule 命中。
  CLI: scan ... --format sarif | case export <ID> -o out.sarif
  GUI: 工作台「导出交接」· 持续监控(设置) · 历史「管线导出」(monitor last_case_id) · 扫描/发现 · Ctrl+Shift+E
  API: GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase
"#,
        r#"
BlackLink Scanner Feature Help

Usage:
  blacklink-scanner features

Scan depth:
  Controls how many internal-link levels are crawled from the main URL. Higher depth increases coverage, time, and queue size.

Max pages:
  Limits how many pages this task may process to avoid unbounded crawls on large sites or parameter traps.

Concurrency:
  Number of pages requested at the same time. More concurrency is faster but increases target and local resource load.

Timeout / retries / delay:
  Controls stability on unreliable networks or slow sites. Delay reduces request pressure on the target site.

Resume scan:
  Uses a SQLite state DB to store recovery-critical queue, in-progress, and completed-page state. After an unexpected exit, scanning the same target can continue from unfinished work. The state DB uses WAL, batched writes, and elapsed-time throttling to reduce frequent disk writes.

Render JS:
  Uses local Edge/Chrome Headless in authorized scenarios to discover JavaScript-inserted links that static HTML may miss. It is not a WAF or challenge bypass.

DNS lookup:
  Resolves discovered domains and checks their IPs/CIDRs against the .bltip threat package to catch suspicious infrastructure.

External redirect check:
  Actively checks discovered external links, recording status, final URL, and redirect chain to reveal malicious links hidden behind redirects.

URL query dedup:
  smart drops common tracking, paging, and search-trap parameters while keeping content-changing or redirect parameters; path ignores all query strings; full keeps them all.

Baseline comparison:
  Loads a previous .blbase baseline so the scan can highlight newly added external links, suspicious domains, and risk changes.

Whitelist:
  Maintains trusted domains, URLs, IPs, CIDRs, or regex rules with reason, owner, and expiry to reduce false positives.

Extract-pack (declarative peels):
  Detection-as-data absolute-URL recovery packs (blacklink.extract-pack.v1) for offline extract and live scan parity.
  Recommended enterprise pack: examples/extract-packs/multi-stack-ir-peels.json (PHP/Java/.NET/static).
  Demo pack: examples/extract-packs/demo-seo-sinks.json. Web Compromise: examples/extract-packs/web-compromise-sinks.json. CMS/SEO Inject: examples/extract-packs/cms-seo-inject-sinks.json. Supply-Chain Scripts: examples/extract-packs/supply-chain-script-sinks.json. Redirect Obfuscation: examples/extract-packs/redirect-obfuscation-sinks.json. WebSocket/Worker: examples/extract-packs/websocket-worker-sinks.json. Tracking Beacons: examples/extract-packs/tracking-beacon-sinks.json. Mail/Phish: examples/extract-packs/mail-phish-sinks.json. Media Embed: examples/extract-packs/media-embed-sinks.json. Remote Access: examples/extract-packs/remote-access-sinks.json. K8s/Service Mesh: examples/extract-packs/k8s-service-mesh-sinks.json. Message Queue: examples/extract-packs/message-queue-sinks.json. Secrets Manager: examples/extract-packs/secrets-manager-sinks.json. DB Admin: examples/extract-packs/db-admin-sinks.json.
  Usage: --extract-pack <PATH> (repeatable). Relative paths resolve via cwd, repo parents, and executable-adjacent search.
  Example: blacklink-scanner extract examples/fixtures/static/pack-multistack-ir.html --extract-pack examples/extract-packs/multi-stack-ir-peels.json --external-only

Heuristic-pack:
  Declarative URL heuristics (blacklink.heuristic-pack.v1), pairable with extract-pack scenarios.
  Examples: ir-url-indicators / ci-cd-registry-exposure / cloud-console-exposure / secret-config-exposure / backup-storage-exposure / observability-ui-exposure / mq-broker-exposure / vault-secrets-exposure / db-console-exposure.
  GUI scenario presets and Dashboard Scenario launch auto-pair extract + heuristic.
  Full scenario table: examples/PACKS.md; CLI examples: scan --help.

Resources & latency (aligned with GUI F1 Resources Label / resource.rs):
  - GUI repaint: ~4FPS while scanning · ~500ms active · ~3s idle
  - Log cap: Simple 120 / Full 400 lines
  - Mid-scan cache recycle every ~16 pages · progress findings every ~8 pages
  - Free evidence memory on Findings (auto after scan / manual) · Compact layout lowers draw load
  - Enterprise caps (indicative): external links ~2K · snippets ~512 · hits ~64 · finding text ~2K · explanations/recommended ~16

Export handoff (Detection-as-Data):
  After scan/triage, export SARIF/HTML/IR/JSON with packAudit (extract/heuristic paths) and pack-rule hits.
  CLI: scan ... --format sarif | case export <ID> -o out.sarif
  GUI: Dashboard Export handoff · Continuous monitoring (Settings) · History Pipeline export (monitor last_case_id) · Scan/Findings · Ctrl+Shift+E
  API: GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase
"#,
    )
}

pub(crate) fn help_features(lang: Lang) -> &'static str {
    feature_help_text(lang)
}

