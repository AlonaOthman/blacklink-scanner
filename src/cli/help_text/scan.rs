//! Scan / batch help bodies.
use super::super::Lang;

pub(crate) fn help_scan(lang: Lang) -> &'static str {
    lang.t(
        r#"
扫描目标 URL

用法:
  blacklink-scanner scan [选项] <URL>

选项:
  -d, --depth <N>          最大扫描深度，默认 5
  -c, --concurrency <N>    并发工作数，默认 20
  -t, --timeout <SEC>      页面请求超时秒数，默认 10
      --max-pages <N>      最大页面数，默认 50000
      --retries <N>        页面请求重试次数，默认 1
      --delay-ms <MS>      页面请求间隔毫秒数，默认 0
      --state-db <FILE>    SQLite 扫描状态库，用于异常中断后的断点续扫
      --resume             从状态库恢复未完成队列
      --quick              快速模式，深度 2
      --render-js          使用本机 Edge/Chrome Headless 渲染动态页面
      --render-timeout <SEC> 动态渲染超时秒数，默认 12
      --extract-pack <PATH> 声明式 extract-pack JSON（可重复；在线扫描与 extract 对齐）
  -o, --output <FILE>      报告输出路径
      --ir-output <FILE>   应急响应 Markdown 报告输出路径
      --format <FMT>       terminal / json / html / all，默认 terminal
      --proxy <URL>        HTTP(S) 代理
      --no-heuristic       关闭启发式检测
      --heuristic-modules <LIST>
                           仅启用指定启发式模块（逗号分隔；如 tld,direct_ip,placement）
      --disable-heuristic-modules <LIST>
                           禁用指定启发式模块（优先于 --heuristic-modules）
      --heuristic-pack <PATH>
                           声明式启发式规则包 JSON（blacklink.heuristic-pack.v1，可重复）
      --heuristic-pack-signing-key <KEYFILE>
                           启发式规则包 HMAC 密钥文件（也可用 BLACKLINK_HPACK_SIGNING_KEY）
      --require-heuristic-pack-signature
                           要求每个 heuristic-pack 带有效 HMAC（企业门禁）
      --no-dns             关闭 DNS 解析与 IP/CIDR 情报比对
      --dns-timeout <SEC>  DNS 超时秒数，默认 3
      --max-dns-lookups <N> 最大 DNS 查询数，默认 1000
      --no-external-verify 关闭外链最终落点验证
      --allow-private-redirects 允许跟随到私网跳转目标（默认禁止）
      --external-timeout <SEC> 外链验证超时秒数，默认 5
      --max-external-checks <N> 最大外链验证数，默认 300
      --baseline <FILE>    对比已有 .blbase 扫描基线
      --save-baseline <FILE> 保存本次扫描为 .blbase 基线
      --allowlist <FILE>   使用白名单 .blallow
      --no-redirect        不跟随重定向
      --ignore-robots      忽略 robots.txt
      --ignore-static      忽略静态资源链接
  -h, --help               显示帮助

SOC 场景 / Detection-as-Data 示例（需 --i-am-authorized；与 GUI Scenario launch 对等）:
  # DB 控制台暴露
  blacklink-scanner scan --extract-pack examples/extract-packs/db-admin-sinks.json \
    --heuristic-pack examples/heuristic-packs/db-console-exposure.json \
    --i-am-authorized https://target.example/
  # Vault / 密钥管理
  blacklink-scanner scan --extract-pack examples/extract-packs/secrets-manager-sinks.json \
    --heuristic-pack examples/heuristic-packs/vault-secrets-exposure.json \
    --i-am-authorized https://target.example/
  # K8s / 可观测性
  blacklink-scanner scan --extract-pack examples/extract-packs/k8s-service-mesh-sinks.json \
    --heuristic-pack examples/heuristic-packs/observability-ui-exposure.json \
    --i-am-authorized https://target.example/
  # 消息队列
  blacklink-scanner scan --extract-pack examples/extract-packs/message-queue-sinks.json \
    --heuristic-pack examples/heuristic-packs/mq-broker-exposure.json \
    --i-am-authorized https://target.example/
  # 完整场景表见 examples/PACKS.md；GUI Dashboard/Intel Scenario launch 一键配对

资源与延迟（GUI 对齐；详见 features）: 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 日志简约120/完整400 · 缓存回收约每 16 页 · 进度约每 8 页 · Findings 可释放证据内存 · 紧凑布局降低绘制负荷
"#,
        r#"
Scan a target URL

Usage:
  blacklink-scanner scan [OPTIONS] <URL>

Options:
  -d, --depth <N>          Maximum crawl depth, default 5
  -c, --concurrency <N>    Worker count, default 20
  -t, --timeout <SEC>      Page timeout in seconds, default 10
      --max-pages <N>      Maximum pages, default 50000
      --retries <N>        Page request retry count, default 1
      --delay-ms <MS>      Delay between page requests in milliseconds, default 0
      --state-db <FILE>    SQLite scan state DB for resumable scans
      --resume             Resume queued pages from the state DB
      --quick              Quick mode, depth 2
      --render-js          Render pages with local Edge/Chrome Headless before extracting links
      --render-timeout <SEC> Dynamic render timeout, default 12
      --extract-pack <PATH> Declarative extract-pack JSON (repeatable; live scan parity with extract)
  -o, --output <FILE>      Report output path
      --ir-output <FILE>   Incident-response Markdown output path
      --format <FMT>       terminal / json / html / all, default terminal
      --proxy <URL>        HTTP(S) proxy
      --no-heuristic       Disable heuristic checks
      --heuristic-modules <LIST>
                           Enable only listed heuristic modules (comma-separated; e.g. tld,direct_ip,placement)
      --disable-heuristic-modules <LIST>
                           Disable listed heuristic modules (wins over --heuristic-modules)
      --heuristic-pack <PATH>
                           Declarative heuristic-pack JSON (blacklink.heuristic-pack.v1, repeatable)
      --heuristic-pack-signing-key <KEYFILE>
                           HMAC key file for heuristic-packs (or BLACKLINK_HPACK_SIGNING_KEY)
      --require-heuristic-pack-signature
                           Require valid HMAC on every heuristic-pack (enterprise gate)
      --no-dns             Disable DNS resolution for IP/CIDR matching
      --dns-timeout <SEC>  DNS timeout in seconds, default 3
      --max-dns-lookups <N> Maximum DNS lookups per scan, default 1000
      --no-external-verify Disable external redirect final-target verification
      --allow-private-redirects Allow following redirects into private targets (default blocked)
      --external-timeout <SEC> External verification timeout, default 5
      --max-external-checks <N> Maximum external verifications, default 300
      --baseline <FILE>    Compare against an existing .blbase scan baseline
      --save-baseline <FILE> Save this scan as a .blbase baseline
      --allowlist <FILE>   Enterprise allowlist .blallow
      --no-redirect        Do not follow redirects
      --ignore-robots      Ignore robots.txt
      --ignore-static      Ignore static resource links
  -h, --help               Show help

SOC scenarios / Detection-as-Data examples (requires --i-am-authorized; GUI Scenario launch parity):
  # DB console exposure
  blacklink-scanner scan --extract-pack examples/extract-packs/db-admin-sinks.json \
    --heuristic-pack examples/heuristic-packs/db-console-exposure.json \
    --i-am-authorized https://target.example/
  # Vault / secrets manager
  blacklink-scanner scan --extract-pack examples/extract-packs/secrets-manager-sinks.json \
    --heuristic-pack examples/heuristic-packs/vault-secrets-exposure.json \
    --i-am-authorized https://target.example/
  # K8s / observability
  blacklink-scanner scan --extract-pack examples/extract-packs/k8s-service-mesh-sinks.json \
    --heuristic-pack examples/heuristic-packs/observability-ui-exposure.json \
    --i-am-authorized https://target.example/
  # Message queue
  blacklink-scanner scan --extract-pack examples/extract-packs/message-queue-sinks.json \
    --heuristic-pack examples/heuristic-packs/mq-broker-exposure.json \
    --i-am-authorized https://target.example/
  # Full scenario table: examples/PACKS.md; GUI Dashboard/Intel Scenario launch one-click pairs

Resources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory · compact layout lowers draw load
"#,
    )
}

pub(crate) fn help_batch(lang: Lang) -> &'static str {
    lang.t(
        r#"
从文件批量扫描 URL

用法:
  blacklink-scanner batch <FILE> [选项]

选项:
  --format <FMT>       terminal / json / html / all，默认 terminal
  -o, --output <DIR>   报告输出目录
      --extract-pack <PATH> 声明式 extract-pack JSON（可重复）
      --no-heuristic       关闭启发式
      --heuristic-modules <LIST> 仅启用指定模块
      --disable-heuristic-modules <LIST> 禁用指定模块
  -h, --help           显示帮助

资源与延迟（GUI 对齐；详见 features）: 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 日志简约120/完整400 · 缓存回收约每 16 页 · 进度约每 8 页 · Findings 可释放证据内存 · 紧凑布局降低绘制负荷
"#,
        r#"
Batch scan URLs from a file

Usage:
  blacklink-scanner batch <FILE> [OPTIONS]

Options:
  --format <FMT>             terminal / json / html / all, default terminal
  -o, --output <DIR>         Report output directory
  --depth <N>                Maximum crawl depth, default 3
  --max-pages <N>            Maximum pages per target, default 50000
  --concurrency <N>          Worker count, default 20
  --timeout <SEC>            Page timeout in seconds, default 10
  --retries <N>              Page request retry count, default 1
  --delay-ms <MS>            Delay between page requests in milliseconds, default 0
  --query-policy <POL>       URL query dedup policy: smart / path / full
  --no-dns                   Disable DNS resolution for IP/CIDR matching
  --no-external-verify       Disable external redirect final-target verification
  --allow-private-redirects  Allow following redirects into private targets
  --external-timeout <SEC>   External verification timeout, default 5
  --max-external-checks <N>  Maximum external verifications per target, default 300
  --ignore-robots            Ignore robots.txt
  --ignore-static            Ignore static resource links
      --extract-pack <PATH>  Declarative extract-pack JSON (repeatable)
      --no-heuristic         Disable heuristics
      --heuristic-modules <LIST> Enable only listed modules
      --disable-heuristic-modules <LIST> Disable listed modules
  -h, --help                 Show help

Resources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory · compact layout lowers draw load
"#,
    )
}

