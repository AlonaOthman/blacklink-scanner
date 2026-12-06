# BlackLink Scanner — 再架构与开发规划 v2.0

> 状态：执行中（v2 核心已落地，持续演进）  
> 日期：2026-07-11  
> 范围：架构、模块边界、UI/UX、软件工程规范、分阶段路线图  
> 前提：在现有 Rust 单体能力之上演进，不推倒业务价值，优先可落地重构

---

## 0. 执行摘要

BlackLink Scanner 已具备真实应急响应价值：站点爬取、外链提取、威胁情报匹配、DNS/IP 比对、跳转链核实、启发式检测、`.bltip` 离线交接、基线对比、CLI/GUI 双入口、IR Markdown 输出。

当前最大问题不是“功能不够”，而是：

1. **架构文档滞后于实现**（v1 路线图多项已完成，文档仍写“后续扩展”）。
2. **单体巨石文件**（`gui.rs` ~2.8k、`parser.rs` ~2k、`cli.rs` ~1.7k），演进成本高。
3. **引擎与壳层耦合**（扫描核心、威胁包、报告、GUI 状态机交织）。
4. **GUI 偏“表单工具”而非“分析师工作台”**，分诊/证据/历史/对比体验不足。
5. **可扩展性停留在自定义规则**，缺少插件/检测器契约与稳定领域模型。
6. **工程质量体系不完整**（配置即代码、契约测试、模糊测试、发布供应链、遥测策略偏弱）。

v2 目标：**把 BlackLink 从“能用的应急脚本产品”升级为“可演进的应急分析平台内核 + 双壳”**，同时把 UI/UX 改成 **IR Analyst Workspace**。

---

## 1. 现状审计（As-Is）

### 1.1 已验证的产品定位（应保留）

| 维度 | 现状 | 评价 |
|------|------|------|
| 场景 | Web 应急：挂马/黑链/钓鱼跳转/隐蔽外链 | 场景清晰，差异化明确 |
| 运行形态 | 单二进制，CLI + GUI | 企业现场友好 |
| 威胁情报 | `.bltip` 在线更新 + 离线交接 | 契合隔离网环境，是核心护城河 |
| 检测深度 | 精确/通配/正则/关键词 + 启发式 + DNS/CIDR + 外链核实 | 覆盖面已超过“域名黑名单工具” |
| 交付物 | Terminal / HTML / JSON / IR Markdown | 对值守与汇报都有用 |
| 工程语言 | Rust + tokio + reqwest + scraper + egui | 性能与分发策略正确 |

### 1.2 代码体量与热点

| 文件 | 约行数 | 问题 |
|------|--------|------|
| `src/gui.rs` | 2826 | UI、状态机、线程通信、i18n 文案、业务编排全部混杂 |
| `src/crawler/parser.rs` | 2016 | 提取策略堆叠，缺少策略表驱动 |
| `src/cli.rs` | 1755 | 命令、帮助、业务执行、展示耦合 |
| `src/crawler/spider.rs` | 1358 | 调度、取消、进度、状态库交织 |
| `src/detector/blacklist.rs` | 1329 | 包格式、远程源、本地存储、兼容层同文件 |
| `src/detector/mod.rs` | 1126 | DNS、跳转核实、RDAP、匹配结果聚合过重 |

### 1.3 架构文档 vs 实现差距

`ARCHITECTURE.md` v1 仍写后续扩展：

- [x] JS 渲染（已有 `--render-js`）
- [x] 中英 UI（已有）
- [x] DNS / 网络归属相关能力（已部分实现）
- [ ] 持续监控
- [ ] 插件系统
- [ ] SSL/WHOIS 深度关联（部分 RDAP）

结论：**先让文档对齐现实，再规划下一跳**；否则团队会重复造已完成能力。

### 1.4 体验与工程痛点

1. **GUI 单页 + 多个模态窗**：扫描、威胁包、自定义规则、白名单彼此割裂。
2. **Findings 缺乏分诊工作流**：缺确认/误报/抑制/指派/备注闭环。
3. **进度信息偏“计数器”**：缺阶段管道可视化（Crawl / Extract / Match / Verify / Report）。
4. **配置模型不统一**：CLI 参数很多，但没有一等公民的 Profile/Preset。
5. **库/二进制未分离**：无法被其他内部工具以 crate 方式复用。
6. **测试偏单元**：解析/匹配有测试，端到端与回归矩阵未完全自动化。
7. **安全工具自身安全**：代理、证书校验、扫描速率、目标授权声明等策略应产品化。

---

## 2. 行业实践输入（Why redesign this way）

综合现代安全扫描器与软件工程实践，归纳到本项目的可迁移原则：

### 2.1 安全工具架构原则

1. **Core / Shell 分离**  
   扫描引擎是库；CLI、GUI、未来 API/服务只是壳。  
   参考：Nuclei（引擎 + templates）、ZAP（core + add-ons）、多数成熟 scanner。

2. **管道化阶段（Pipeline）**  
   `Target → Discover → Collect → Analyze → Enrich → Correlate → Report → Action`  
   每一阶段可观测、可取消、可限流、可插拔。

3. **检测即数据（Detection-as-Data）**  
   规则/情报/启发式尽量声明式；代码只负责解释器与证据采集。  
   利于企业自定义与离线分发（这与现有 `.bltip` 方向一致，应强化）。

4. **证据优先（Evidence-first）**  
   每个 Finding 必须绑定：来源 URL、提取上下文、匹配规则、严重度、置信度、核实结果、时间戳、扫描指纹。  
   报告是证据的视图，不是另起一套模型。

5. **安全默认与合法使用护栏**  
   默认尊重 robots、默认速率限制、目标授权提示、明确“仅授权资产”声明；  
   危险选项（ignore-robots、高并发、禁用证书校验）需显式开启并写入报告元数据。

6. **可复现扫描**  
   输入（URL、配置、规则包哈希、版本）→ 输出可复现；支持 resume/baseline/diff。

### 2.2 软件工程规则（本项目强制）

| 规则 | 要求 |
|------|------|
| 单一职责 | 单文件默认 < 800 行；> 1000 行必须拆分计划 |
| 库优先 | `blacklink-core` 不含 GUI/CLI UI 代码 |
| 稳定契约 | 领域模型、报告 schema、威胁包 schema 有版本号 |
| 错误处理 | 边界用 `thiserror`/`anyhow` 分层；用户错误可本地化 |
| 测试金字塔 | 单元 > 契约 > 集成 smoke；发布门禁脚本化 |
| 可观测 | 结构化 tracing；扫描 trace-id；阶段耗时 |
| 配置即产品 | Profile + CLI flag 覆盖；禁止“只存在于 GUI 内存”的关键配置 |
| i18n | 文案资源外置，禁止业务逻辑中大段硬编码双语分支扩张 |
| 变更纪律 | 行为变更需更新 `docs/`、测试矩阵、样例报告 |
| 供应链 | lockfile、release 校验、依赖审计、符号剥离策略文档化 |

### 2.3 UI/UX 原则（安全分析工具）

1. **分析师工作流 > 参数表单**：先看风险队列，再看证据，再做动作。
2. **严重度与置信度双轴**：避免“有告警=高危”的误导。
3. **实时流 + 可回溯历史**：扫描中可看增量 findings，结束后可归档对比。
4. **一屏决策**：顶部 KPI、中部队列、右侧证据/动作。
5. **低噪音**：默认折叠低置信/已允许项；白名单变更即时反馈。
6. **键盘友好**：应急人员需要快捷键启停、过滤、导出。
7. **深色专业主题 + 明确状态色**：Critical/High/Medium/Low/Info 统一色板。
8. **中英一致信息架构**：切换语言不改变布局与操作路径。

---

## 3. 目标架构（To-Be）

### 3.1 产品分层

```text
┌────────────────────────────────────────────────────────────┐
│  Shells                                                    │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ CLI (clap)   │  │ GUI (egui)   │  │ Future: HTTP API │  │
│  └──────┬───────┘  └──────┬───────┘  └────────┬─────────┘  │
│         └─────────────────┼───────────────────┘            │
│                           ▼                                │
│                  blacklink-app (编排层)                     │
│           ScanService / PackageService / ReportService     │
└───────────────────────────┬────────────────────────────────┘
                            ▼
┌────────────────────────────────────────────────────────────┐
│  blacklink-core                                            │
│  pipeline · crawler · extractor · detector · enricher      │
│  baseline · allowlist · scan_state · policy                │
└───────────────┬─────────────────────────────┬──────────────┘
                ▼                             ▼
┌──────────────────────────┐   ┌────────────────────────────┐
│ blacklink-intel          │   │ blacklink-report           │
│ .bltip schema · sources  │   │ terminal/html/json/ir/sarif│
│ custom rules · signing   │   │ templates · i18n strings   │
└──────────────────────────┘   └────────────────────────────┘
```

### 3.2 Cargo Workspace 建议

```text
blacklink-scanner/
├── Cargo.toml                 # workspace
├── crates/
│   ├── blacklink-core/        # 扫描引擎与领域模型
│   ├── blacklink-intel/       # 威胁包、源更新、签名校验
│   ├── blacklink-report/      # 多格式报告
│   ├── blacklink-cli/         # CLI 壳
│   ├── blacklink-gui/         # GUI 壳（可按 feature 裁剪）
│   └── blacklink-bin/         # 统一二进制入口
├── rules/                     # 内置启发式/样例规则（声明式）
├── profiles/                  # 扫描预设：quick/ir/deep/offline
├── docs/
├── tests/
│   ├── contract/              # schema 契约
│   ├── fixtures/              # HTML/跳转样例
│   └── e2e/                   # 低并发真实站点 smoke
└── scripts/
```

> 迁移策略：先“逻辑拆分 + 模块目录”，再物理 crate 化，避免一次性大爆炸。

### 3.3 核心领域模型（稳定契约）

```text
ScanJob
  id, created_at, profile, target(s), options_hash, intel_hash, tool_version

ScanEvent (流式)
  StageChanged | PageFetched | LinkExtracted | FindingEmitted
  | EnrichmentDone | Warning | Finished | Cancelled

Finding
  id, fingerprint
  severity, confidence, category, status(Open/Confirmed/FP/Suppressed)
  indicator, match_type, rule_id, source
  evidence[] (page_url, snippet, location, raw_attr)
  enrichment (dns[], redirect_trace, network_owner, cdn, title)
  analyst_note, tags

ScanReport V2
  job_meta + summary + findings[] + inventory(external_links)
  + baseline_diff + policy_audit + errors[]
```

**关键变化：**

- `suspicious_domains` 升级为通用 `findings`（域名只是 indicator 的一种）。
- 增加 `fingerprint` 以支持跨扫描去重与基线 diff。
- 增加 `status` 支持分诊状态持久化（`.blcase` 案件包，可选）。

### 3.4 扫描管道

```text
           ┌──────── PolicyGate ────────┐
Target ──► │ 授权声明/速率/范围/robots  │
           └─────────────┬──────────────┘
                         ▼
                   Seed Expansion
              (sitemap/robots/同站发现)
                         ▼
                   Crawl Scheduler
              (并发、延迟、resume DB)
                         ▼
                   Content Collect
           (HTTP / 可选 JS render 池)
                         ▼
                   Extractors*
           (html/js/css/meta/form/header)
                         ▼
                   Detectors*
        (intel match / heuristic / hidden link)
                         ▼
                   Enrichers*
        (DNS / redirect verify / RDAP / cert*)
                         ▼
                   Correlate & Score
                         ▼
                   Report + Baseline Diff
```

`*` 表示可插拔扩展点（trait + 注册表）。

### 3.5 插件/扩展契约（不先做动态 .so）

第一阶段采用 **进程内编译期/配置期插件**（更稳、更安全）：

```rust
#[async_trait]
pub trait Extractor: Send + Sync {
    fn id(&self) -> &str;
    fn extract(&self, ctx: &PageContext) -> Vec<ExtractedLink>;
}

#[async_trait]
pub trait Detector: Send + Sync {
    fn id(&self) -> &str;
    async fn detect(&self, ctx: &DetectContext) -> Vec<RawFinding>;
}

#[async_trait]
pub trait Enricher: Send + Sync {
    fn id(&self) -> &str;
    async fn enrich(&self, finding: &mut Finding, ctx: &EnrichContext) -> Result<()>;
}
```

第二阶段再考虑：

- 声明式规则包扩展（YAML/TOML rule packs）
- 企业私有 detector 动态库（需签名与权限模型）

### 3.6 威胁情报子系统

保持 `.bltip` 为企业主格式，升级要求：

| 项 | v2 要求 |
|----|---------|
| Schema | 明确 `schema_version`，兼容读取 N-1 |
| 完整性 | 包哈希 + 可选签名（企业私钥） |
| 溯源 | 每条 indicator 保留 source、fetched_at、ttl |
| 分层 | seed / community / enterprise / custom / allow |
| 互操作 | 提供 STIX/CSV 导入导出适配器（非主格式） |
| 安全 | 远程更新 HTTPS、校验收件、失败可回滚上一版本 |

### 3.7 配置与 Profile

```text
profiles/
  quick.toml        # depth=2, 低并发, 快速 triage
  incident.toml     # 应急默认：外链核实开、IR 报告开
  deep.toml         # 深爬 + JS render + 更高预算
  offline-airgap.toml
```

优先级：

`内置默认 < profile 文件 < 环境变量 < CLI/GUI 显式参数`

所有最终生效配置写入报告 `policy_audit`，保证审计可追。

---

## 4. UI/UX 再设计（Analyst Workspace）

### 4.1 设计目标

把 GUI 从：

> “URL 输入框 + 参数 + 结果列表 + 弹窗管理规则”

升级为：

> “案件工作台：扫描控制台 · 发现分诊 · 证据查看 · 情报运维 · 历史对比”

### 4.2 信息架构（IA）

```text
左侧导航（固定）
├── 工作台 Dashboard
├── 新扫描 New Scan
├── 发现队列 Findings
├── 资产清单 Inventory（外链/域名/IP）
├── 情报中心 Intel
│   ├── 威胁包
│   ├── 自定义规则
│   └── 白名单
├── 历史与基线 History
└── 设置 Settings
```

### 4.3 关键页面线框

#### A. 工作台 Dashboard

- KPI 卡：打开案件数、高危 findings、规则包年龄、最近扫描
- 快捷动作：应急快扫 / 导入威胁包 / 打开最近报告
- 健康状态：规则是否过期、本地包完整性、代理可用性

#### B. 新扫描

两段式：

1. **目标区**：URL / 批量文件 / 粘贴列表  
2. **策略区**：Profile 选择（大按钮）+ “高级参数”折叠  
3. **护栏区**：授权确认勾选、robots/速率提示  
4. **运行区**：开始 / 停止 / 保存为案件

扫描中切换为 **Pipeline 视图**：

```text
[Discover] → [Crawl 128/500] → [Match 36] → [Verify 12] → [Report]
```

实时日志可折叠，默认只显示警告以上。

#### C. 发现队列 Findings（核心）

三栏布局：

| 左：过滤器 | 中：队列表 | 右：证据与动作 |
|-----------|-----------|----------------|
| 严重度 | severity · indicator · page | 证据片段 |
| 类别 | confidence · status | 跳转链 / DNS |
| 状态 | 来源规则 | 标记 FP / 加白 / 加规则 |
| 搜索 | 排序 | 复制 IOC / 导出 |

交互要求：

- 单击选中，双击打开源页面 URL（系统浏览器）
- `F` 确认、`B` 加白、`N` 下一条（可配置）
- 支持批量：选中多项 → 统一抑制/导出

#### D. 情报中心

Tab：威胁包状态 / 源列表 / 自定义规则 / 白名单 / 导入导出  
替换当前多个独立 `Window` 弹窗，降低上下文丢失。

#### E. 历史与基线

- 历史扫描列表（本地 SQLite `cases.db`）
- 一键 baseline diff（新增/消失/恶化）
- 打开旧报告（HTML/JSON/IR）

#### F. 设置

- 语言、主题、默认 profile
- 路径：威胁包、报告目录、状态库
- 网络：代理、证书策略、超时预算
- 隐私：是否保存完整页面片段

### 4.4 视觉系统

| Token | 建议 |
|------|------|
| 主题 | 默认 Dark Security（深灰底 + 高对比文字） |
| Critical | `#FF4D4F` |
| High | `#FF7A45` |
| Medium | `#FAAD14` |
| Low | `#1677FF` |
| Info/OK | `#52C41A` |
| 字体 | 中文优先系统 UI 字体；等宽用于 URL/IOC |
| 密度 | 默认舒适，提供 Compact 模式给大屏 SOC |

仍建议保留 **egui**（与“单二进制、少依赖、离线现场”一致）。  
若未来要 Web 控制台，再以 `blacklink-core` 复用，不把 GUI 重写成前置条件。

### 4.5 CLI UX 同步升级

1. 子命令保持稳定：`scan` / `batch` / `data` / `gui`  
2. 新增：
   - `blacklink profile list|show`
   - `blacklink case list|show|export`
   - `blacklink find triage`（可选）
3. `--format sarif`（对接代码扫描/平台流水线）
4. 退出码规范：
   - `0` 成功且无 High+  
   - `1` 运行失败  
   - `2` 成功但存在 High/Critical  
   - `3` 参数/授权错误

### 4.6 报告 UX

HTML 报告升级为“可分诊阅读器”：

- 顶部执行摘要 + 风险分数
- Findings 可筛选
- 每个 finding 含证据与建议动作
- 附录：配置审计、规则包哈希、扫描指纹
- IR Markdown 保留“值守工单”风格，增加勾选框状态段

---

## 5. 模块重构蓝图（代码落点）

### 5.1 从巨石文件到模块

#### `gui.rs` → `blacklink-gui`

```text
gui/
  app.rs              # App 状态与 update 循环
  theme.rs
  i18n/
  components/         # KPI、表格、标签、对话框原子组件
  pages/
    dashboard.rs
    scan.rs
    findings.rs
    intel.rs
    history.rs
    settings.rs
  services/           # 调 core 的异步桥接
```

#### `cli.rs` → `blacklink-cli`

```text
cli/
  args.rs
  commands/{scan,batch,data,profile,case}.rs
  help/               # 中英帮助资源
  render_terminal.rs
```

#### `crawler/*`

```text
crawler/
  spider/scheduler.rs
  spider/worker.rs
  spider/state.rs
  extractors/{html,js,css,meta,header}.rs
  normalize.rs
  robots.rs
  render_js.rs
```

#### `detector/*`

```text
detect/
  engine.rs
  intel_matcher.rs
  heuristics/
  enrich/{dns,redirect,rdap,cdn}.rs
  scoring.rs
```

#### `blacklist.rs` → `blacklink-intel`

```text
intel/
  package/{read,write,migrate}.rs
  sources/
  custom_rules.rs
  allowlist.rs
  update.rs
```

### 5.2 运行时与线程模型

- GUI：UI 线程 + `tokio` runtime（专用）  
- 扫描任务通过 `ScanHandle`：`subscribe_events() / cancel() / await_report()`  
- 禁止 GUI 直接 new `Spider`；统一走 `ScanService`

### 5.3 数据落盘

| 文件 | 用途 |
|------|------|
| `blacklist.bltip` | 威胁情报包 |
| `allowlist.blallow` | 企业白名单 |
| `profiles/*.toml` | 扫描配置 |
| `state/*.sqlite` | resume 队列 |
| `cases/*.blcase` 或 `cases.db` | 历史案件与分诊状态 |
| `reports/` | 输出物 |

---

## 6. 安全、合规与产品护栏

1. **启动与报告页固定免责声明**：仅用于授权测试/应急响应。  
2. **危险选项审计**：`ignore_robots`、`verify_ssl=false`、超高并发写入 report meta。  
3. **默认速率限制**：即使 `delay_ms=0` 也有软上限策略（profile 可覆盖）。  
4. **SSRF/内网保护**：默认不跟随跳转到 link-local/private（可企业关闭）。  
5. **秘密信息**：代理密码、路径等不进日志明文。  
6. **更新安全**：威胁源 HTTPS + 哈希校验 + 失败回滚。  
7. **供应连**：`cargo deny` / `cargo audit` 进入发布门禁。

---

## 7. 质量体系与发布工程

### 7.1 测试分层

| 层 | 内容 |
|----|------|
| Unit | 归一化、匹配、提取、评分 |
| Fixture | 本地 HTML/跳转样例，不访问外网 |
| Contract | `.bltip` / report JSON schema |
| Integration | `scan_state` resume、baseline diff |
| Smoke | `docs/release-test-matrix.md` 自动化精简版 |
| GUI | 关键页面 smoke（可选 `egui` 测试或截图清单人工） |

### 7.2 发布门禁（强化现有矩阵）

```text
fmt → test → clippy -D warnings → deny/audit → build release
→ CLI help i18n → offline package import/export
→ local fixture scan → optional low-pressure online smoke
```

### 7.3 可观测与调试

- `RUST_LOG=blacklink=debug`
- 每次扫描生成 `scan_id`
- `--debug-dump dir` 输出规范化后的提取物（脱敏）

---

## 8. 分阶段开发路线图

> 原则：**先拆可测内核，再改工作台 UX，再加平台能力**。  
> 每个阶段必须可发布，不允许长时间不可运行。

### Phase 0 — 对齐与冻结（3–5 天）

**目标**：现实与文档一致，建立重构安全网。

- [x] 现状审计（本文）
- [x] 建立 `docs/adr/`（架构决策记录）目录
- [x] 定义 Finding fingerprint 算法草案（`finding_fingerprint`）
- [x] 冻结 CLI 主命令兼容（新增 `profile`，原 `scan/batch/data/gui` 保留）
- [x] 更新 `ARCHITECTURE.md` 为现行实现说明（2026-07-12）
- [x] report JSON v2 契约测试（`src/contracts.rs`）
- [x] bltip schema 契约测试（`contracts::bltip_contracts`）

**完成标准**：任何重构都有回归锚点。

### Phase 1 — 内核边界重构（1.5–2.5 周）

**目标**：抽出 `ScanService` 与事件流，CLI/GUI 共用。

- [x] `model` 升级到 Finding 中心模型（`fingerprint/status/policy_audit`，保留 `suspicious_domains` 字段名）
- [x] `ScanEvent` + `ScanService`（`src/service.rs`）
- [x] `cli/run_scan` 与 `gui/start_scan` 共用 `ScanService`
- [x] 配置 Profile 落地（quick/incident/deep/offline + CLI `profile` 子命令）
- [x] 拆分 `detector/mod.rs` 的 enrich 逻辑（enrich/netinfo/util）
- [x] 威胁包完整性/可选 HMAC 签名（`package_sign`）；读写仍在 blacklist，签名门禁已落地

**完成标准**：CLI 与 GUI 行为一致；单测不降。

### Phase 2 — 模块物理拆分（1–2 周）

**目标**：workspace / 目录级模块化，消融巨石文件。

- [x] `gui` 模块拆分（`gui/{mod,app,theme,widgets}.rs`）
- [x] `cli` 模块拆分（`cli/{mod,help_text}.rs`）
- [x] `gui/pages/*` 已按页面拆分；`parser/detector` 仍可继续拆
- [x] `cli` 拆 `data` 子模块 + `help_text`（其余 commands 持续拆）
- [ ] `parser` 策略表驱动提取器
- [~] i18n 资源外置（至少 GUI 字符串）— `src/i18n.rs` seed landed; gradual migration from App::t
- [ ] 行数门槛进入 CI 提示（非阻塞→阻塞）

**完成标准**：无单文件 > 1000 行；导航式代码可维护。

### Phase 3 — UI/UX 工作台重做（2–3 周）

**目标**：Analyst Workspace 可用。

- [x] 左侧导航 + 多页面状态（Dashboard/Scan/Findings/Intel/History/Settings）
- [x] Findings 分诊队列（过滤/搜索/确认/误报/抑制）
- [x] Pipeline 进度可视化
- [x] 情报中心入口（仍复用既有包/规则/白名单窗体）
- [x] 严重度色板
- [x] 历史案件 SQLite 持久化（`cases/cases.db`，CLI `case` + GUI History）
- [x] 案件备注（CLI `case note` + GUI 编辑）
- [x] 键盘快捷键（Findings: F/B/S/O/N/A + 批量勾选）与深色主题
- [x] 空态引导增强（Findings 空态/无匹配 + 快捷键与 CLI 提示）
- [x] Findings 证据密度（tag mix / hidden-inject / pages；CLI case findings 对齐）

**完成标准**：应急人员可在 GUI 完成“扫→判→加白/加规则→导出”闭环，无需 CLI。

### Phase 4 — 检测与情报增强（2 周，可并行部分）

- [x] 规则包 HMAC 签名与校验（回滚仍靠 `.bltip.bak` 原子写）
- [x] 启发式模块插件化（内置命名模块边界 + 声明式 heuristic-pack.v1）
- [x] 插件签名机制（.bltip HMAC 已有；heuristic-pack HMAC 已复用 package_sign）
- [x] SARIF 输出（CLI `--format sarif` + GUI 导出）
- [ ] SSL 证书基础 enrich（可选）
- [ ] 更稳健 JS render 资源池与熔断
- [x] 私网跳转跟随保护（默认开启，`--allow-private-redirects` / GUI 可关）

### Phase 5 — 平台化能力（按需）

- [ ] 持续监控 / 定时任务
- [x] 案件包 `.blcase` 导入导出（case-pack.v1 JSON 信封；CLI/GUI）
- [x] 简易本地 API（供内部系统调用）pi + GUI Settings
- [~] 声明式 rule pack — extract-pack v1 (URL regex peels) landed; threat rule-pack still bltip/custom
- [ ] 插件签名机制

---

## 9. MVP 重构优先级（如果只能先做 10 件事）

1. Finding 统一模型 + fingerprint  
2. `ScanService` 事件总线  
3. Profile（quick/incident）  
4. GUI 拆分为 pages，先改信息架构  
5. Findings 三栏分诊（含加白/确认）  
6. 报告写入 policy_audit（配置+规则哈希）  
7. `blacklink-intel` 读写与更新隔离  
8. i18n 外置，停止继续扩大硬编码双语  
9. fixture 回归测试扩充  
10. 更新架构文档与 ADR，废止过期路线图表述  

---

## 10. 明确不做什么（Anti-Goals）

1. **不为了“更好看”先上 Electron/Tauri Web 全重写**（现场单文件优势会受损）。  
2. **不把产品做成通用漏洞扫描器**（SQL 注入/XSS 全量检测会失焦）。  
3. **不引入强制在线账号体系**。  
4. **不破坏 `.bltip` 离线交接主路径**。  
5. **不在未授权场景优化“攻击性绕过”能力**（WAF bypass 等仅可做防御性健壮性）。  

---

## 11. 成功指标（How we know it worked）

| 指标 | 目标 |
|------|------|
| 平均应急闭环时间（扫到出 IR） | 下降 30%+ |
| 误报处理路径 | GUI 内 2 步内可加白/抑制 |
| 内核复用 | CLI/GUI 调用同一 ScanService |
| 可维护性 | 业务热点文件 < 800 行 |
| 回归 | fixture + schema 测试稳定绿 |
| 兼容 | 旧 `.bltip` / 主 CLI 命令继续可用 |
| 体验 | 新用户 5 分钟内完成一次快扫并读懂 findings |

---

## 12. 建议的立即下一步（本周可执行）

1. 评审并冻结本文 v2 决策（尤其：保留 egui、Finding 模型、workspace 渐进拆分）。  
2. 写 ADR-0001：Core/Shell 分离；ADR-0002：Finding 中心模型。  
3. 实现 `ScanService` 骨架与事件枚举（不改 UI 外观也可先接通 CLI）。  
4. 为现有 HTML 报告样例做 schema 快照，防止重构 silent break。  
5. 出 GUI 低保真线框（可先 ASCII/Figma）后进入 Phase 3。  

---

## 13. 附录 A — 现行能力与 v2 映射

| 现行能力 | v2 落点 |
|----------|---------|
| Spider 爬取 | core/crawler |
| parser 提取 | core/extractors |
| blacklist/matcher | intel + detect/intel_matcher |
| 启发式 | detect/heuristics/* |
| DNS/redirect/RDAP | detect/enrich/* |
| allowlist/baseline | core/policy + core/baseline |
| scan_state sqlite | core/scan_state |
| report/* | report crate |
| cli/gui | shells |
| `.bltip` | intel package |
| IR markdown | report/incident |

## 14. 附录 B — 参考方向（实践来源）

- 扫描器插件/模板化：Nuclei 类 “detection as data”  
- 应用安全平台模块化：ZAP add-on 边界思维  
- 情报互操作：STIX 思想（本项目以 `.bltip` 为主，STIX 为适配）  
- 工程基本功：语义化版本、契约测试、发布门禁、结构化日志  
- 分析师 UX：分诊队列、证据面板、严重度色板、案件历史  

---

**文档维护**：本文件是 v2 规划源；实现推进时同步更新 Phase 勾选状态，并在 `docs/adr/` 记录重大偏离。
