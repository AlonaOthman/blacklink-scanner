# BlackLink Scanner — 再架构与开发规划 v3.0

> 状态：执行中（v2 核心已落地；v3 转向平台质量与分析师体验）  
> 日期：2026-07-20  
> 范围：路线图纠偏、架构边界硬化、UI/UX 工作台升级、工程质量门禁  
> 前提：在 v2 能力与契约之上演进，不推倒业务价值；默认停止“无限 multi-stack peel”作为主线

---

## 0. 执行摘要

> **Platform waterline:** UX #127–#163 Done; latency/RSS **#164–#166 Done**; full-console calm **#167–#170 Done**; hand-feel **#171 Done**; progressive unlock **#172 Done**; scan step-rail **#173 Done**; findings progress **#174 Done**; scan live-progress **#175 Done**; export open-folder **#176 Done**; scan failure recovery **#177 Done**; clean-scan findings **#178 Done**; clean auto-jump **#179 Done**; welcome language **#180 Done**; simple log quieting **#181 Done**; cold-start Scan single-step **#182 Done**; first-open chrome quieting **#183 Done**; Home/Findings empty quieting **#184 Done**; Settings cold quieting **#185 Done**; History/Hosts empty quieting **#186 Done**; Intel cold quieting **#187 Done**; cold-open hand-feel re-audit **#188 Done**; empty peel-gate close **#189 Done**; SERVER_INJECT matrix lowercase prefilter **#190 Done**; SERVER_INJECT apply-mask no full-page clone **#191 Done**; pure cold Scan hide More options **#192 Done**; split scan console modules **#193 Done**; split history case helpers **#194 Done**; Findings ③ export success calm **#195 Done**; Inventory Hosts calm **#196 Done**; Home/Settings daily-path calm **#197 Done**; History/Intel calm **#198 Done**; post-export status + Scan strip residual **#199 Done**; Findings/Home History fold **#200 Done**; post-scan nudge single primary **#201 Done**; Findings triage reopen/copy fold **#202 Done**; Findings/Inventory empty History fold **#203 Done**; monitor handoff + scan error primary **#204 Done**; Hosts allow + monitor posture primary **#205 Done**; Settings monitor ops + History delete fold **#206 Done**; Settings daily-path single primary + History refresh fold **#207 Done**; Export success single primary + Intel/Hosts residual **#208 Done**; Findings/Home/History ③ handoff single primary **#209 Done**; Home open path + History handoff pack fold **#210 Done**; Scan strip clean primary + status/log chrome calm **#211 Done**; Post-scan nudge More + Scan rail / FBS / API calm **#212 Done**; Scan failure More + History open + profile fold **#213 Done**; Intel skip + monitor auth + welcome More **#214 Done**; History export ② fold + filter Clear + auth Change **#215 Done**; Scan profile fold + cold help + export-ready pill **#216 Done**; Settings daily residual + jump fold + open=0 pill quiet **#217 Done**; Settings More merge + Appearance quiet + History row menu **#218 Done**; Hosts/History/log ··· menus + Hosts ② primary **#219 Done**; Findings/Home/Scan strip/nudge ··· recovery **#220 Done**; Export/History/Scan/Intel/API/Hosts residual ··· **#221 Done**; Welcome/Scan auth/Hosts empty/Settings profile/History filter ··· **#222 Done**; Triage/monitor/Settings/Hosts bulk ··· residual **#223 Done**; History handoff formats/case pack + Scan profile + compare ··· **#224 Done**; Intel monitor/pack secondaries + Scan details + History import ··· **#225 Done**; Full-console multi-export ··· residual **#226 Done**; Full-console next-actions/nudge/bulk ··· residual **#227 Done**; History/Findings empty/Intel/Scan/Chrome ··· residual **#228 Done**; Hosts empty/Settings monitor/Intel handoff/History CLI ··· residual **#229 Done**; Findings full triage/Settings profile/Scan clean/Dashboard queue/Hosts export ··· residual **#230 Done**; Settings API/Appearance/Scan preview/Dashboard packs/advanced toggle ··· residual **#231 Done**; History row/Intel strip/Findings reclaim/Dashboard monitor ··· residual **#232 Done**; Dialog toolbars/pack catalog/History compare ··· residual **#233 Done**. Scan advanced multi-card collapse **#234 Done**; Findings filters/Settings more-cards **#235 Done**; Dashboard/Inventory **#236 Done**; History/Intel **#237 Done**; Findings evidence/Scan readiness **#238 Done**; post-scan/package **#239 Done**; welcome/language **#240 Done**; status-bar idle **#241 Done**; full log panel ··· parity **#242 Done**; History pack Import / Intel pop-out ··· **#243 Done**; Intel pack secondary ··· / CLI tips fold **#244 Done**; Findings Status / Settings Safety collapse **#245 Done**; History handoff SARIF-first **#246 Done**; Findings/Inventory/History tip folds **#247 Done**; Intel/pack/scan/filters CLI tip folds **#248 Done**; Findings handoff + Advanced intro folds **#249 Done**. Next: residual calm / live GUI walkthrough / CLI-API parity (**#250+**).


v2 已完成从“应急脚本产品”到 **Core + 双壳（CLI/GUI）+ 本地 API** 的跃迁：`ScanService` 编排、证据优先 Finding、Profile、案件库、SARIF/IR 报告、Analyst Workspace 导航与分诊闭环、检测深度（multi-stack peels / packs）均已具备。

v3 的核心判断：

1. **检测覆盖面已足够深**（NET_SINKS 300+、pack 规则 1000+）；再堆 peel 的边际收益下降，而 **延迟 / RSS / 可维护性** 成本上升。
2. **最大杠杆在平台质量**：GUI 巨石拆分、分析师一屏决策、资源回收、CLI/GUI/API 契约测试、发布矩阵自动化。
3. **文档与默认开发节奏必须纠偏**：`继续` 不应默认等于 `#NNN peel`，而应等于 **平台 backlog 的下一最高价值切片**。

资源/延迟可发现性（与 `src/resource.rs` / GUI F1 对齐）：扫描约 4FPS · 活动约 500ms · 空闲约 3s · 日志简约120/完整400 · 扫描中缓存回收约每 16 页 · 进度约每 8 页 · Findings 可释放证据内存 · 紧凑布局降低绘制负荷。 CLI `help_text`/`help_zh` 与 README/工程文档保持同矩阵。

v3 目标：**把 BlackLink 从“检测很深的单体工具”升级为“可演进的 IR 分析平台内核 + 冷静、键盘优先的 SOC 工作台”**。

---

## 1. 现状审计（As-Is，2026-07）

### 1.1 已验证资产（必须保留）

| 维度 | 现状 | 评价 |
|------|------|------|
| 场景 | Web 应急：挂马 / 黑链 / 钓鱼跳转 / 隐蔽外链 | 场景清晰 |
| 运行形态 | 单二进制：CLI + GUI + loopback API | 现场友好 |
| 编排 | `ScanService` 统一管道与 policy_audit | Core/Shell 已成形 |
| 情报 | `.bltip` + 可选 HMAC；离线交接 | 隔离网护城河 |
| 检测 | 精确/通配/正则 + 启发式 + DNS/CIDR + 跳转核实 + extract/heuristic packs | 深度行业领先 |
| 分诊 | FindingStatus + 指纹 + 批量 triage + case DB | 工作流闭环 |
| 交付 | Terminal / HTML / JSON / IR / SARIF | 值守与汇报齐备 |
| GUI | Dashboard / Scan / Findings / Inventory / Intel / History / Settings | 工作台骨架已在 |

### 1.2 热点与风险

| 热点 | 约体积 | 风险 |
|------|--------|------|
| `parser/text_re_depth.rs` / `text_peels_depth2.rs` | 280–300KB | 继续 peel 抬延迟/RSS；难 review |
| `parser/tests_stack.rs` | ~190KB | 回归资产，勿与产品逻辑混放 |
| **`gui/app.rs`** | ~83KB / ~1900 行 | 状态 + 更新循环 + 快捷键 + 壳层布局仍偏巨石 |
| `model.rs` / `blacklist.rs` | 较大 | 可接受，但新增域模型要克制 |
| Cargo 单体包 | 单 crate | workspace 拆分仍推迟（边界未完全冻结） |

### 1.3 v2 已完成 vs 仍开放

**已完成（摘要）**

- Core/Shell：`service.rs` + CLI/GUI 共用扫描路径
- 领域模型：`blacklink.report.v2`、fingerprint、triage、inventory、policy_audit
- GUI pages 拆分：`pages/{dashboard,scan,findings,...}.rs`
- 安全默认：授权确认、robots、private redirect 阻断
- 供应链：威胁包 HMAC 可选
- 大量 multi-stack IR peel + 离线 fixture 回归

**仍开放（v3 主线）**

1. GUI chrome / state 继续从 `app.rs` 剥离（壳层可测、可演进）
2. Dashboard / Findings 从“表单汇总”升级为“一屏决策工作台”
3. Peel 成本治理：batching、lowercase cache、预算与 recycle（优先于新 depth）
4. 端到端契约：CLI ↔ GUI ↔ API ↔ 报告字段矩阵自动化
5. Live 发布矩阵网络自动化（需授权环境）
6. 可访问性 / 密度 / 大屏 SOC 体验 polish
7. Workspace crates（仅在边界稳定后）

---

## 2. 行业实践输入（Why v3 this way）

综合安全扫描器与 SOC 产品常见做法（Nuclei/ZAP 类引擎壳分离、检测即数据、证据优先、键盘优先分析台）：

### 2.1 架构

1. **Core / Shell** — 引擎是库；CLI/GUI/API 只做 IO 与呈现  
2. **Pipeline 可观测** — –阶段：进度、取消、限流、审计字段  
3. **Detection-as-Data** — 规则/pack 声明式；代码做解释器与证据采集  
4. **Evidence-first** — Finding 必含来源、规则、严重度、置信度、核实  
5. **资源有界** — 安全工具自身也是攻击面；cap + recycle 是功能不是优化项  

### 2.2 SOC UX

1. **键盘优先** — 导航与分诊不离开主区（已有 1–7 / F/B/S/O；继续强化）  
2. **一屏决策** — KPI + 风险队列 + 证据预览 + 下一步动作同屏  
3. **渐进披露** — 默认冷静密度；高级配置折叠  
4. **严重度语义色** — 克制、高对比、非娱乐化  
5. **空状态即 onboarding** — 无案件时给出最短授权→扫描→分诊路径  

### 2.3 软件工程

1. **SRP / 文件体量门禁**（`check-file-sizes.ps1`）  
2. **配置即产品**（Profile + policy_audit）  
3. **三壳对等**（CLI / GUI / API）  
4. **离线优先验证**（fixtures + golden + offline-smoke）  
5. **Secure SDLC**（授权、loopback、无 host-hardening 副作用、无 exploit 产物）  

---

## 3. 目标架构（To-Be）

```text
┌─────────────────────────────────────────────────────────────┐
│ Shells (thin)                                               │
│  CLI  ·  GUI Analyst Workspace  ·  Loopback API / Monitor   │
└───────────────────────────┬─────────────────────────────────┘
                            │ ScanRequest / ScanEvent / Case API
┌───────────────────────────▼─────────────────────────────────┐
│ Core: ScanService                                           │
│  authorize → crawl → extract → match → enrich → report      │
│  + policy_audit + cancel + resource recycle                 │
└───────┬─────────────┬──────────────┬───────────────┬────────┘
        │             │              │               │
   crawler/*     detector/*     case_store      report/*
   parser packs  .bltip/heur     SQLite         SARIF/IR/HTML
```

### 3.1 GUI 目标结构

```text
src/gui/
  mod.rs / theme.rs / widgets.rs
  app.rs              # App state + run + update 编排（薄）
  pages/
    chrome.rs         # nav / status / log / global shortcuts（v3）
    dashboard.rs      # 态势一屏决策（v3 升级）
    scan.rs / findings.rs / inventory.rs / intel.rs
    history.rs / settings.rs / pipeline.rs / exports.rs
  windows/*           # 模态：custom_rules / allowlist_ui / package
```

### 3.2 非目标（v3 明确不做）

- 不默认继续 `#267+` multi-stack peel 作为主线  
- 不在未稳定边界前拆 workspace crates  
- 不做远程多租户 SaaS / 云控  
- 不产出 exploit / PoC / 攻击载荷  

---

## 4. UX 再设计（Analyst Workspace v3）

### 4.1 信息架构

| 表面 | 一句话任务 | v3 体验要点 |
|------|------------|-------------|
| Dashboard | 30 秒判断“现在该干什么” | 风险姿态条 + KPI + 可点击优先队列 + 管道 + 下一步 |
| Scan | 安全发起一次授权扫描 | Profile 优先；高级项折叠；进度管道 |
| Findings | 分诊闭环 | 左队列右证据；密度；快捷键；批量 |
| Inventory | 资产核对 / 放行 | 主机多选与导出 |
| Intel | 包与规则供应链 | 年龄、签名、导入导出 |
| History | 案件切换与对比 | 对比结果可读 |
| Settings | 密度 / 安全默认 / 对等提示 | 不藏关键安全开关 |

### 4.2 交互原则

- **固定壳几何**：nav / center / log 不随窗口乱回流（已有 design canvas）  
- **状态栏语义级别**：Info / Success / Warning / Error / Busy  
- **日志渐进披露**：L 切换；默认不抢主视线  
- **中英切换**不改变机器字段（`source_tag` 等保持英文）  

---

## 5. 分阶段路线图

### Phase A — 文档与节奏纠偏（本轮）

- [x] `docs/REDESIGN-v3.md`  
- [x] `docs/UX.md` / `ARCHITECTURE.md` 轻量对齐 v3  
- [x] progress 日志记录：默认开发主线 = 平台质量  

### Phase B — GUI 可维护性与一屏决策（本轮实现切片）

- [x] `pages/chrome.rs`：从 `app.rs::update` 抽出壳层与全局快捷键  
- [x] Dashboard：风险姿态 + 着色 KPI + 可跳转优先发现队列 + 管道/下一步  
- [x] widgets：复用 `kpi_tile` / `section_card` / severity pills
- [x] Findings 证据优先密度 + sticky triage + pipeline theme chips
- [x] Scan 空状态 onboarding  

### Phase C — 性能与资源

- [x] Lowercase pointer memoization + ASCII fast fold (`resource::with_ascii_lowercase`)
- [x] Hot-path lowercase memo + always-run peel keyword gates (v3 #166)
- [x] Inventory / Settings UX alignment with analyst workspace chrome
- [x] Specialized peel table batching + link-budget early exit + peel_budget_stats
- [x] History / Intel UX alignment (cards / KPI / page_header)
- [x] GUI 大报告 `reclaim_heavy_buffers` + inventory as_ref
- [x] 解析预算 pipeline pill (`peel_budget_stats`)  

### Phase D — 契约与发布

- [x] CLI/GUI/API 字段矩阵自动化（`contracts::shell_parity` + report/policy_audit wire tests）
- [x] a11y chrome：焦点/选中描边加粗 + 导航 shortcut hover / 左侧强调条  
- [x] Live 授权矩阵脚本化（`scripts/live-auth-matrix.ps1`，默认 DryRun；live 需 `-IAmAuthorized`）  
- [x] Settings 表单 a11y：section_card + helper_text + Token 掩码 + Tab 顺序说明（焦点/选中 chrome 已在 Phase D 前半）  

### Phase D+ — Scan form a11y (follow-on)

- [x] Scan `Authorization & target` section_card + helper_text + disabled Scan without auth
- [x] Advanced collapsed caption + policy_audit helper; pack signing key masked

### Phase D++ — GUI module split (SRP / file-size)

- [x] Extract pages/display.rs + pages/findings_actions.rs
- [x] Extract api_ops.rs + rules_ops.rs from app.rs (off HOT)
- [x] Split windows.rs into windows/custom_rules, allowlist_ui, package (GUI HOT cleared)
- [x] Split findings into filters/queue; scan into start/advanced (GUI WARN cleared)

### Phase D++++ — Scan advanced progressive disclosure

- [x] `scan_advanced.rs`: section_card groups (Render / DNS / External / Baseline / Packs / Heuristics)
- [x] Pack quick-fill buttons (enterprise multi-stack + demo extract; SEO heuristic demo)
- [x] Collapsed caption + UX doc for Detection-as-Data pack path

### Phase D+++++ — Findings filters + Detection-as-Data packs

- [x] `findings_filters.rs`: section_card groups (status / source / severity / export / bulk)
- [x] New packs: `examples/extract-packs/web-compromise-sinks.json`, `examples/heuristic-packs/ir-url-indicators.json`
- [x] Scan advanced quick-fill for new packs; unit tests for load/hit
- [x] Docs: UX + progress (Detection-as-Data preferred over peel depth)

### Phase D++++++ — Dashboard Detection-as-Data posture

- [x] Dashboard **IR pack scan** next-action + recommended pack apply/clear/multi-stack
- [x] Pack status pills + truncated path readout; open Scan advanced
- [x] Empty-state + CLI parity hints for pack-first IR path
- [x] Docs: UX + progress (SOC one-screen decision continues)

### Phase D+++++++ — Intel Detection-as-Data packs

- [x] Intel tab **Packs** + Overview section cards (threat health / packs / custom-allow)
- [x] Pack path editors + signing key mask + require-signature (Scan parity)
- [x] Quick apply IR / multi-stack / SEO demo; jump Scan advanced / Dashboard
- [x] CLI help mentions web-compromise extract pack; docs updated

### Phase D++++++++ — History case handoff UX

- [x] History section cards: library / list / active handoff / compare / import
- [x] KPI strip + per-case compare L/R + shared `import_blcase_from_path_field`
- [x] Empty-state IR handoff onboarding (scan · import · triage · export)
- [x] Docs: UX + progress

### Phase D+++++++++ — Inventory asset UX

- [x] Inventory section cards: posture / filter-export / bulk / host list
- [x] Empty onboarding (scan · history · findings · allowlist CLI parity)
- [x] Risk-border host cards + bulk allow/export retained
- [x] Docs: UX + progress

### Phase D++++++++++ — Detection pack expansion

- [x] `cms-seo-inject-sinks` extract pack + unit test
- [x] `malware-delivery-paths` heuristic pack + unit test
- [x] Dashboard / Intel / Scan advanced quick-fill wiring
- [x] `examples/PACKS.md` + CLI help updates

### Phase D+++++++++++ — Findings evidence density

- [x] Evidence pane section cards: summary / density pills / timeline
- [x] Timeline progressive disclosure; raw snippets + verification collapsed by default
- [x] Sticky triage retained; CLI `case evidence` parity hint
- [x] Docs: UX + progress (backlog residual closed)

### Phase D++++++++++++ — Large-report RSS reclaim

- [x] Extended `reclaim_heavy_buffers`: occurrences/finding, explanations, recommended blocks, errors, text caps
- [x] `RetainedEvidenceWeight` + before/after logging on GUI reclaim action
- [x] Findings Export card **Reclaim report memory** button
- [x] contracts resource-cap assertions + reclaim unit test strengthened

### Phase D+++++++++++++ — Peel budget visualization

- [x] Cross-thread atomic peel stats (last page + session totals)
- [x] Pipeline pills: page peels / scan peels with hover + budget-stop color
- [x] `reset_peel_budget_session` at service Discover + GUI scan start
- [x] `status_pill_with_hover`; unit test for session accumulation

### Phase D++++++++++++++ — Supply-chain + OA/ERP packs

- [x] `supply-chain-script-sinks` extract pack + unit test
- [x] `oa-erp-exposure` heuristic pack + unit test
- [x] Dashboard / Intel / Scan quick-fill + PACKS.md / CLI help
- [x] live-auth-matrix DryRun smoke (default safe path)

### Phase D+++++++++++++++ — Redirect + cloud-console packs + offline gates

- [x] `redirect-obfuscation-sinks` extract pack + unit test
- [x] `cloud-console-exposure` heuristic pack + unit test
- [x] GUI quick-fill + PACKS.md
- [x] Offline gates: cargo check, contracts, file-size, live-auth DryRun

### Phase D++++++++++++++++ — WebSocket/Worker + dev-debug packs

- [x] websocket-worker-sinks extract pack + unit test (+ wss/turn scheme allowlist)
- [x] dev-debug-exposure heuristic pack + unit test
- [x] Dashboard / Intel / Scan advanced quick-fill + PACKS.md / help
- [x] Offline gates: pack tests + contracts + DryRun matrix

### Phase D+++++++++++++++++ — Tracking beacons + CI/CD registry packs

- [x] 	racking-beacon-sinks extract pack + unit test
- [x] ci-cd-registry-exposure heuristic pack + unit test
- [x] Dashboard / Intel / Scan advanced quick-fill
- [x] PACKS.md catalog completeness (incl. websocket/dev-debug rows)
- [x] Offline gates: pack tests + contracts + DryRun

### Phase D++++++++++++++++++ — Mail/phish + secret-config packs

- [x] mail-phish-sinks extract pack + unit test
- [x] secret-config-exposure heuristic pack + unit test
- [x] Dashboard / Intel / Scan advanced quick-fill
- [x] PACKS.md catalog + offline gates

### Phase D+++++++++++++++++++ — Pack catalog UX + media/identity packs

- [x] Shared GUI pack catalog picker (pack_catalog.rs) on Dashboard / Intel / Scan advanced
- [x] Replaced long horizontal pack-button rows (SOC density / maintainability)
- [x] media-embed-sinks extract pack + unit test
- [x] identity-sso-exposure heuristic pack + unit test
- [x] PACKS.md + offline gates

### Phase D++++++++++++++++++++ — SOC pack scenarios + F1/help + catalog integrity

- [x] Pack catalog **scenario presets** (IR baseline / supply-chain CI / cloud-redirect / secrets-identity / media-debug)
- [x] F1 shortcuts help documents Detection-as-Data catalog + scenarios + CLI pack flags
- [x] Catalog integrity unit tests (files exist, unique ids, scenario paths)
- [x] Offline gates

### Phase D+++++++++++++++++++++ — Scan readiness + scenario launch

- [x] Scan page **Detection-as-Data readiness** card (auth/extract/heuristic/scenario pills + catalog picker on primary path)
- [x] Dashboard **scenario launch** buttons + IR pack uses launch_scan_with_scenario
- [x] Empty-scan onboarding mentions profile/scenario packs
- [x] Catalog scenario-pair integrity test + offline gates

### Phase D++++++++++++++++++++++ — Post-scan pack audit visibility

- [x] GUI Scan result: Pack audit row (extract/heuristic stems + hpack sig/integrity)
- [x] Terminal policy line: extract_packs + heuristic_packs counts
- [x] IR markdown: Pack audit section with path lists
- [x] Contracts: policy_audit extract/heuristic pack keys in sample + assertions
- [x] pack_paths_summary helper + unit test

### Phase D+++++++++++++++++++++++ — HTML pack audit + Findings pack pill

- [x] HTML report **Pack audit (Detection-as-Data)** panel with extract/heuristic path lists
- [x] Findings queue **Pack** status pill when evidence has `pack-rule` source tags
- [x] Contract test: `html_report_includes_pack_audit_panel`
- [x] Offline gates


### Phase D++++++++++++++++++++++++ — Offline pack smoke + queue Pack pill parity

- [x] Findings queue left-card **Pack** pill when evidence has `pack-rule` (parity with detail)
- [x] `scripts/offline-pack-smoke.ps1` — fast offline extract-pack gate (features + demo + multi-stack fixture + redirect fixture/temp HTML)
- [x] Wire `v3-extract-pack-*` cases into `scripts/release-enterprise-smoke.ps1` offline section
- [x] Docs: PACKS.md offline gates, UX, progress #55

### Phase D+++++++++++++++++++++++++ — SARIF pack audit + Scan export parity

- [x] SARIF run/invocation `properties.packAudit` (extract/heuristic paths, counts, signature require/integrity)
- [x] SARIF finding `properties.packRule` + rule tags `detection-as-data` / `pack-rule`
- [x] Scan page **Export SARIF** button (parity with Findings; CLI `--format sarif`)
- [x] Findings export helper text for pipeline packAudit handoff
- [x] Unit tests: `sarif_includes_pack_audit_and_pack_rule_flag`

### Phase D++++++++++++++++++++++++++ — Dashboard export handoff + keyboard SARIF

- [x] Dashboard **Next actions** → **Export handoff** (SARIF / HTML / JSON / IR) when `report` is loaded
- [x] Global **Ctrl+Shift+E** exports SARIF (log if no report)
- [x] F1 help documents Ctrl+Shift+E + Dashboard export handoff
- [x] Completes SOC loop: triage on Dashboard without navigating to Scan/Findings for pipeline export

### Phase D+++++++++++++++++++++++++++ — History pipeline export + export status feedback

- [x] History **Active case handoff** → **Pipeline export** (SARIF / HTML / JSON / IR) from case store
- [x] Case exports work without loading Findings first (fulfill History onboarding copy)
- [x] Export helpers surface semantic status bar Success/Error/Warning (SOC feedback)
- [x] F1 help documents History pipeline export

### Phase D++++++++++++++++++++++++++++ — CLI case export pipeline parity

- [x] `case export -o` extension routing: `.json` / `.blcase` / `.sarif` / `.html` / `.md`
- [x] `CaseStore::export_by_path` shared core (CLI ↔ GUI History pipeline)
- [x] Unit: `export_by_path_pipeline_formats`
- [x] Inventory export uses semantic status bar (parity with report exports)
- [x] Help (ZH/EN) + History helper CLI line

### Phase D+++++++++++++++++++++++++++++ — case_cmd modularize + remote/backup packs

- [x] Split `src/cli/case_cmd.rs` → `case_cmd/{mod,helpers,query,lifecycle}.rs` (file-size hygiene)
- [x] Extract pack: `remote-access-sinks.json` (VPN/RDP/bastion/tunnel carriers)
- [x] Heuristic pack: `backup-storage-exposure.json` (NAS/S3/backup appliance paths)
- [x] GUI catalog + scenario **Remote/backup** + Dashboard launch chip
- [x] Unit: `remote_access_sinks_pack_recovers_hosts`, `backup_storage_exposure_pack_loads_and_hits`

### Phase D++++++++++++++++++++++++++++++ — API case export pipeline parity

- [x] `CaseStore::export_bytes` shared core (CLI path write + API response body)
- [x] `GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase` (+ optional `lang=`)
- [x] Raw response headers: Content-Type, Content-Disposition, X-BlackLink-Export-Format
- [x] Unit: `export_by_path_pipeline_formats` (bytes), `try_case_export_route_parses_and_rejects`
- [x] Help ZH/EN API endpoint list

### Phase D+++++++++++++++++++++++++++++++ — API module split + Settings/F1 export docs

- [x] Split `src/api.rs` → `src/api/{mod,http,route,client,tests}.rs` (file-size hygiene)
- [x] Settings Local API helper documents `/cases/{id}/export` formats
- [x] F1 help documents local API export handoff (CLI/GUI/API parity)
- [x] Preserve loopback/token Secure-SDLC surface


### Phase D++++++++++++++++++++++++++++++++ — data CLI modularize + K8s/observability packs
- [x] `src/cli/data.rs` → `src/cli/data/{mod,helpers,package,heuristic_pack_cmd,rules}.rs` (file-size WARN clear)
- [x] Extract pack `k8s-service-mesh-sinks` + heuristic `observability-ui-exposure`
- [x] GUI scenario **K8s/observability** + catalog entries
- [x] Unit tests + offline gates


### Phase D+++++++++++++++++++++++++++++++++ — args CLI modularize + message-queue packs
- [x] `src/cli/args.rs` → `src/cli/args/{mod,mode,api,monitor,case,profile,data,extract,scan}.rs`
- [x] Extract pack `message-queue-sinks` + heuristic `mq-broker-exposure`
- [x] GUI scenario **Message queue** + catalog entries
- [x] Unit tests + offline gates


### Phase D++++++++++++++++++++++++++++++++++ — case_store modularize
- [x] `src/case_store.rs` → `src/case_store/{mod,types,store,pack_io,helpers,tests}.rs`
- [x] Preserve CLI/GUI/API export parity surface (`export_bytes` / blcase / compare)
- [x] Unit tests + file-size WARN clear for case_store


### Phase D+++++++++++++++++++++++++++++++++++ — detector/html modularize + secrets packs
- [x] Detector flags helpers + core tests extracted (`flags.rs`, `core_tests.rs`)
- [x] HTML labels/helpers extracted (`html_labels.rs`)
- [x] Extract pack `secrets-manager-sinks` + heuristic `vault-secrets-exposure`
- [x] GUI scenario **Secrets/vault** + unit/offline gates


### Phase D++++++++++++++++++++++++++++++++++++ — heuristic_pack modularize + DB console packs
- [x] `src/detector/heuristic_pack.rs` → `heuristic_pack/{mod,types,sign,compile,parse,tests}.rs`
- [x] Extract pack `db-admin-sinks` + heuristic `db-console-exposure`
- [x] GUI scenario **DB console** + unit/offline gates
- [x] File-size WARN cleared for remaining detector pack module
- [x] `extract_pack_tests.rs` externalized (non-HOT WARN empty)


### Phase D+++++++++++++++++++++++++++++++++++++ — SOC scenario launch UX parity
- [x] Dashboard Scenario launch covers all pack-catalog scenarios (incl. K8s/MQ/Vault/DB)
- [x] F1 help + Scan readiness copy list full SOC playbooks
- [x] CLI `features` documents new extract/heuristic packs
- [x] Catalog exhaustiveness test for 10 scenario pairs


### Phase D++++++++++++++++++++++++++++++++++++++ — Intel scenario-launch parity + PACKS catalog
- [x] Shared scenario-launch chip helper used by Dashboard and Intel
- [x] Intel packs panel documents full SOC playbook set + Scan handoff
- [x] `examples/PACKS.md` catalog repaired/complete for all Detection-as-Data packs
- [x] Gates: catalog exhaustiveness + contracts


### Phase D+++++++++++++++++++++++++++++++++++++++ — CLI scan help + Findings/History handoff
- [x] `help_scan` ZH/EN SOC Detection-as-Data scenario examples (DB/Vault/K8s/MQ, --i-am-authorized)
- [x] Findings empty onboarding: scenario/pack → pack-rule → SARIF packAudit
- [x] Findings filters pack-rule cue + History export handoff copy
- [x] History empty/library/pipeline packAudit / case export / API parity



### Phase D++++++++++++++++++++++++++++++++++++++++ — Shell onboarding parity (F1/Dashboard/Scan)
- [x] F1 map documents packAudit / pack-rule / scan --help SOC examples / PACKS.md
- [x] Dashboard empty + offline CLI parity hints cover scenario chips + DB/Vault + case export
- [x] Scan/Inventory empty states align handoff path with History pipeline export
- [x] Settings auth helper references scan --help + PACKS.md



### Phase D+++++++++++++++++++++++++++++++++++++++++ — Export handoff parity (case/features/GUI)
- [x] case help documents SARIF packAudit pipeline examples + API export + triage-then-export
- [x] features help maps CLI/GUI/API export handoff for Detection-as-Data
- [x] Dashboard + Scan result export helpers align full handoff path



### Phase D++++++++++++++++++++++++++++++++++++++++++ — SOC offline pack smoke + gate entry
- [x] SOC scenario fixture for DB/Vault/K8s/MQ extract-packs
- [x] offline-pack-smoke covers SOC packs + case/scan help export handoff
- [x] release-enterprise-smoke includes combined SOC pack case
- [x] README/PACKS document offline-pack-smoke in quality gates



### Phase D+++++++++++++++++++++++++++++++++++++++++++ — Monitor/API auth + export handoff
- [x] monitor help documents auth gate + case export packAudit + API map
- [x] api help documents monitor endpoints + packAudit export + authorization
- [x] Settings monitor/API UX copy aligned with CLI/API handoff
- [x] offline-pack-smoke gates monitor/api help strings



### Phase D++++++++++++++++++++++++++++++++++++++++++++ — F1/GUI/profile monitor + pack handoff
- [x] F1 documents continuous monitoring + monitor API + profile/monitor CLI
- [x] gui/profile help align pack layering, auth, SARIF packAudit handoff
- [x] offline-pack-smoke gates profile/gui help strings



### Phase D+++++++++++++++++++++++++++++++++++++++++++++ — help_text modularize
- [x] Split help_text.rs into help_text/ modules (routing/features/scan/gui_case/data/tools)
- [x] include_str paths corrected for nested module
- [x] non-HOT WARN empty (help_text off warn list)



### Phase D++++++++++++++++++++++++++++++++++++++++++++++ — Root help + README CLI SOC map
- [x] Root help lists full SOC command map + quick path
- [x] README CLI Usage aligns authorized scan / packs / case export / monitor / API
- [x] offline-pack-smoke gates root --help strings



### Phase D+++++++++++++++++++++++++++++++++++++++++++++++ — Engineering hygiene + architecture map
- [x] docs/ENGINEERING-HYGIENE.md: offline gate ladder + root help SOC map + offline-pack-smoke
- [x] ARCHITECTURE.md: CLI surface includes extract/monitor/api/features/help modules + SOC path
- [x] Repo layout / quality-rule table updated for modular help_text and pack smoke



### Phase D++++++++++++++++++++++++++++++++++++++++++++++++ — SECURITY + CONTRIBUTING gate map
- [x] Root SECURITY.md (auth gates, non-goals, reporting)
- [x] Root CONTRIBUTING.md (slice checklist + offline gates + SOC path)
- [x] AGENTS.md / README / SECURE-SDLC / ENGINEERING-HYGIENE cross-links



### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++ — Local API + monitor export docs
- [x] local-api.md documents export formats + packAudit + packs + monitor auth
- [x] monitor.md documents post-run case export handoff
- [x] README links local-api + monitor



### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++ — Settings monitor UX parity
- [x] Settings monitor auth pill + Scan/History navigation
- [x] List legend + feature help + monitor.md GUI steps
- [x] Empty-list SOC path copy (authorize → add → tick → export)


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++ — Dashboard/History monitor handoff

- [x] Dashboard Next actions: Continuous monitoring → Settings
- [x] Dashboard no-report Monitor & history handoff helper
- [x] History empty: monitor path + Open continuous monitoring (Settings)
- [x] History pipeline export notes monitor last_case_id; F1/features/monitor.md parity


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan/Inventory/Findings monitor empty-state parity

- [x] Scan empty + readiness: continuous monitoring path + Settings/History CTAs
- [x] Inventory/Findings empty: Continuous monitoring button + monitor CLI hints
- [x] F1 / gui help / monitor.md shell-wide loop closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++ — Dashboard continuous monitoring posture

- [x] Dashboard monitor posture card (jobs/active/unauthorized/with-case + previews)
- [x] Actions: manage / refresh / tick / History / Scan authorize
- [x] Intel overview continuous monitoring handoff; F1 + monitor.md


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Status bar monitor micro-posture

- [x] Cached Mon:active/total chip on chrome status bar (≤5s refresh)
- [x] Color by unauthorized/active/none; click → Settings
- [x] Synced after Settings refresh_monitor_jobs; F1 documents chip


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History monitor case provenance

- [x] `monitor:` case note stamp after successful monitor autosave
- [x] History Mon badge + monitor-origin KPI + hover job id
- [x] Shared helpers + shell_parity contract + unit tests


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — CLI/API case list monitor origin

- [x] case list Origin column + monitor-origin footer
- [x] API cases monitor_origin / monitor_job_id / monitor_origin_count
- [x] CaseSummary helpers + shell_parity contract + help


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History/Dashboard monitor-origin filter

- [x] History Monitor origin only + open latest monitor case
- [x] Dashboard open latest monitor case / History filter handoff
- [x] CLI case list --monitor-only + help/smoke


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings active case context

- [x] Findings Active case context bar (case / Mon / open counts / export / handoff)
- [x] Unbound report → open latest monitor case; monitor-origin → Settings
- [x] Status bar API chip clickable → Settings; F1/gui help


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Inventory active case context

- [x] Shared `case_context.rs` for Findings / Inventory
- [x] Inventory context bar + empty open-latest monitor case
- [x] F1/gui help surface map



### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan active case context
- [x] `CaseContextSurface::Scan` + Scan result shared Active case context bar
- [x] Post-scan exports (SARIF/HTML/JSON/IR) + Open Findings + History/monitor handoffs on bar
- [x] Remove redundant Scan export-only row; F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Status bar API health
- [x] Status bar API:--/…/ok/err micro-posture (≤5s health probe when running)
- [x] Hover last probe; click → Settings; quiet OK logs / log failures
- [x] F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Guided simple mode UX
- [x] Default `ui_simple` progressive disclosure on Scan (3-step primary path)
- [x] Full-console calm residual: fold Scan/sidebar chrome + short F1/empty (v3 #167)
- [x] History/Intel full-console calm residual (v3 #168)
- [x] Dashboard/Settings full-console calm residual (v3 #169)
- [x] Inventory full-console calm residual (v3 #170)
- [x] Guided-simple hand-feel code audit (v3 #171)
- [x] Guided simple progressive unlock (v3 #172)
- [x] Scan step-rail + unlock feedback (v3 #173)
- [x] Findings triage progress + remaining count (v3 #174)
- [x] Guided simple scan live-progress calm (v3 #175)
- [x] Export open-in-folder handoff (v3 #176)
- [x] Scan validation + failure recovery (v3 #177)
- [x] Findings clean-scan completion card (v3 #178)
- [x] Clean-scan auto-jump + Home clean wording (v3 #179)
- [x] Welcome language + jump-pref copy (v3 #180)
- [x] Guided simple log panel quieting (v3 #181)
- [x] Settings toggle + Dashboard empty short path + quieter status strip
- [x] F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — First-run welcome wizard
- [x] One-time welcome modal (3-step IR path) + Start guided / Full console / Skip
- [x] Persist gui-prefs.json; Settings re-open; Esc dismiss; default page Scan
- [x] F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Simple-mode empty states
- [x] Findings/Inventory/Scan plain empty paths under `ui_simple`
- [x] Full SOC/CLI empty copy when simple mode off
- [x] Plain nav labels + F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History/Intel simple-mode UX
- [x] History plain empty + hide CLI helper/monitor CTA in simple mode
- [x] Intel plain title/tip + shorter tabs
- [x] Shell-wide empty progressive disclosure closed with #95


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Dashboard simple home
- [x] Simple Home layout (3 KPIs + primary CTA path)
- [x] Full SOC dashboard retained when `ui_simple` is off
- [x] F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings triage progressive disclosure
- [x] Simple Findings: status + search primary; advanced filters collapsed
- [x] Full multi-card filter toolbar when simple off
- [x] F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Settings progressive disclosure
- [x] Simple Settings: primary surface without API/monitor density
- [x] Profile / Local API / Monitor under collapsed More settings
- [x] Modular settings cards + F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Status bar quieting + README quick-start
- [x] Simple status strip hides idle API/Mon chips; Hits pill label
- [x] README GUI Quick start + workspace table simple-mode parity
- [x] F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings evidence progressive disclosure
- [x] Simple Findings evidence: short triage tip; hide CLI/fingerprint/Pack/density
- [x] Timeline 3-step preview + plain helper; CLI footer full-mode only
- [x] F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Inventory progressive disclosure
- [x] Simple Inventory: Find hosts primary; bulk/export under More actions
- [x] Host cards plain metrics + 1 sample URL; full mode density retained
- [x] F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History progressive disclosure
- [x] Simple History: plain list path; monitor/compare/export under More*
- [x] Case cards + active handoff primary Open Findings
- [x] F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Intel progressive disclosure + onboarding map
- [x] Simple Rules overview/packs density + More handoff/options
- [x] CONTRIBUTING GUI onboarding map for guided simple mode
- [x] F1/gui help + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan result + case-context progressive disclosure
- [x] Simple result summary/preview density + pipeline quieting
- [x] Case context primary path Open Findings / SARIF; More exports
- [x] F1/gui help + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — F1 dual-mode onboarding + nav quieting
- [x] Simple F1 three-step map; full F1 SOC keyboard/API map
- [x] Nav footer + Stage quieting in simple mode
- [x] Help/docs closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Post-scan next-step CTA
- [x] Simple mode no silent Findings yank; next-step banner on result
- [x] Open Findings / Export SARIF primary actions + dismiss
- [x] F1/UX docs closed

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings entry auto-select
- [x] Auto-select first Open (else first filtered) on Findings entry
- [x] Simple entry tip + empty-pane Select first open CTA
- [x] Gates + UX/help closed

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Triage mark-and-next
- [x] Auto-advance to next Open after F/B/S (single + bulk)
- [x] Reopen stays put; tips + F1 updated
- [x] Gates + UX closed

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings duty quieting + complete CTA
- [x] Simple duty strip quieting
- [x] Triage-complete export/scan CTA when open=0
- [x] Welcome/post-scan copy alignment + gates

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Home/nav quieting + open status
- [x] Home complete CTA parity with Findings
- [x] Simple nav chrome quieting; status Open pill
- [x] Gates + UX closed

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan three-step primary quieting
- [x] Step labels + strong Scan CTA in simple mode
- [x] Quiet Scan language chrome; open-first result summary
- [x] Gates + UX closed

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Settings daily path + appearance quieting
- [x] Daily path card (Scan / Findings / F1)
- [x] Density/zoom under More appearance in simple mode
- [x] Gates + UX closed

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History/Hosts empty + README sync
- [x] History/Inventory empty + handoff copy alignment
- [x] README Quick start / workspace table sync
- [x] Gates + UX closed

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Intel skip-and-scan + CONTRIBUTING
- [x] Rules daily skip-and-scan card
- [x] Optional packs behavior in simple mode
- [x] CONTRIBUTING map sync + gates

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Welcome compress + open-aware status
- [x] Shorter welcome + strong guided CTA
- [x] Simple post-scan status next-step messaging
- [x] Gates + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Case-context compact + log-footer quiet
- [x] Simple Current report strip (one primary next action)
- [x] Full mode keeps multi-export case context
- [x] Quiet footer log chevron in guided simple
- [x] Gates + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Home/F1 quieting
- [x] Simple Home posture/KPI/priority/empty de-noise
- [x] Compressed F1 guided map + smaller popup
- [x] Gates + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Nav primary path + History quieting
- [x] Simple sidebar primary 1/2/3/7 + More 4–6
- [x] History simple record/KPI/handoff quieting
- [x] Gates + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings queue tools + Inventory quieting
- [x] Simple Queue tools strip + folded advanced filters
- [x] Inventory 2-KPI simple posture + quieter find helpers
- [x] Gates + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan result calm + evidence fold
- [x] Simple Scan one-line summary + folded preview
- [x] Findings evidence timeline opt-in fold
- [x] Gates + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Settings Daily path first + welcome compress
- [x] Daily path card first with numbered recovery CTAs
- [x] Welcome primary CTA + quieter secondary
- [x] Gates + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — F1 Daily-path parity + Scan auth focus
- [x] F1 numbered map parity with Settings Daily path
- [x] Scan auth focus ring + one-shot keyboard focus
- [x] Status Open pill quieting
- [x] Gates + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings empty CTA + post-scan jump
- [x] Simple empty evidence Next card
- [x] post_scan_jump_findings pref (default on)
- [x] Mode-switch status tip
- [x] Gates + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings Open-default + jump toast
- [x] Seed Open filter on simple Findings entry / jump
- [x] Post-scan jump status toast
- [x] Once-per-session first tip
- [x] Gates + UX closed


### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Triage-complete export + clickable Open pill
- [x] Stronger export handoff card + triage-complete toast
- [x] Clickable status Open pill → Findings
- [x] Quieter pre-report sidebar tip
- [x] Gates + UX closed


### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Export success + post-export Scan CTA
- [x] Short export toast + last_export_path
- [x] Findings Export done card with Scan next
- [x] Gates + UX closed

### Phase E — optional after boundary freeze

- Design only: docs/PHASE-E-WORKSPACE.md (do not execute crate split by default)
- workspace crates (deferred): blacklink-core / blacklink-cli / blacklink-gui


---

## 6. 完成定义（v3 Definition of Done）

切片合并前应满足：

1. `cargo check` / 相关 lib 测试通过（离线优先）  
2. 不破坏 CLI 扫描与 case 命令行为  
3. GUI 仍可 `gui` 启动；快捷键 1–7 / F1 / L / 分诊键有效  
4. 文档：`REDESIGN-v3` + progress 条目更新  
5. 无新增 root 垃圾文件；遵守 `ENGINEERING-HYGIENE.md`  

---

## 7. 决策记录（摘要）

| 决策 | 选择 | 原因 |
|------|------|------|
| 主线 | 平台质量 > 新 peel | 边际收益与延迟/RSS |
| UI 框架 | 继续 egui | ADR-0003；现场单二进制 |
| 壳拆分 | pages/chrome 而非立刻 crate | 保持 private App 字段访问 |
| 检测扩展 | pack / 声明式优先 | Detection-as-Data |

---

## 8. 本轮交付清单

见 `docs/IMPLEMENTATION-v2-progress.md` 中 **v3 Phase A/B** 条目。

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Export path copy + failure retry
- [x] Findings Export done: **Copy path** clipboard CTA
- [x] Export failure → **Retry export SARIF** card (`last_export_error`)
- [x] README / CONTRIBUTING onboarding map sync (auto-jump, Open filter, export done, Daily path)
- [x] Offline gates (SkipMultiStack)

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History/context export handoff parity
- [x] History simple handoff: Copy path / Scan next / Retry export
- [x] Case-context Scan/Findings strip post-export CTAs
- [x] Offline gates (SkipMultiStack)

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — History modularize
- [x] `history_handoff.rs` + `history_tools.rs` extracted from `history.rs`
- [x] File-size HOT cleared for History page module
- [x] Offline gates (SkipMultiStack)

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — App modularize
- [x] `app_shell.rs` + `app_status.rs` extracted from `app.rs`
- [x] GUI HOT cleared (remaining WARN: scan / dashboard / findings_queue)
- [x] Offline gates (SkipMultiStack)

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan modularize
- [x] `scan_controls.rs` + `scan_nudge.rs` extracted from `scan.rs`
- [x] GUI WARN cleared for Scan page module
- [x] Offline gates (SkipMultiStack)

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Dashboard + Findings queue modularize
- [x] `dashboard_home.rs` extracted from `dashboard.rs`
- [x] `findings_evidence.rs` extracted from `findings_queue.rs`
- [x] GUI file-size WARN empty; offline gates (SkipMultiStack)

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Status-bar daily path steps
- [x] Guided simple status breadcrumb ① Scan → ② Findings → ③ Export
- [x] Clickable step navigation + export-done coloring
- [x] Offline gates (SkipMultiStack)

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — F1/Settings Daily-path parity with status ①②③
- [x] F1 simple map = Scan / Findings / Export
- [x] Settings Daily path buttons + export jump parity
- [x] Welcome lost tip + offline gates

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Home What-to-do now ①②③ parity
- [x] Home simple CTA card step-titled and export handoff parity
- [x] Open filter seed when jumping to Findings from Home
- [x] Offline gates (SkipMultiStack)

### Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Scan form + post-scan nudge ①②③ parity
- [x] Scan simple card labeled daily path ① with substeps 1–3
- [x] Post-scan nudge ②/③ CTAs + Open filter seed
- [x] Offline gates (SkipMultiStack)

### Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++ — Findings surface ①②③ parity
- [x] Findings header + empty + open=0 CTAs use ①②③ language
- [x] Offline gates (SkipMultiStack)
- [x] Scan Advanced CLI / Scan Tab / Intel overview folds · residual calm (v3 #250)
- [x] Findings filters / case context / Settings / timeline / export tips folds · residual calm (v3 #251)
- [x] History handoff / triage / Findings export / Inventory / Settings language folds · residual calm (v3 #252)
- [x] Scan depth/auth notes + Findings evidence tips + History monitor/compare folds · residual calm (v3 #253)
- [x] Monitor / History handoff / Intel cold / Inventory / Scan recovery tips folds · residual calm (v3 #254)
- [x] Home path / full-console unlock / Findings open=0 / Scan unlocked / Welcome detail folds · residual calm (v3 #255)
- [x] Settings shortcuts / case binding / Dashboard queue / F1 full-help / Findings empty how-to folds · residual calm (v3 #256)
- [x] History list / Settings density / Dashboard empty queue / Findings first tip / Scan expert notes folds · residual calm (v3 #257)
- [x] Settings safety/profile/API/monitor nested notes + Scan advanced topic map fold · residual calm (v3 #258)
- [x] Findings empty dead-code cleanup + Settings monitor help fold · residual calm (v3 #259)
- [x] Dashboard pack path fold + Settings Appearance indent polish · residual calm (v3 #260)
- [x] Settings More-settings map fold + Safety card indent polish · residual calm (v3 #261)
- [x] Cold-start helper folds + Settings profile/API/monitor primary-first · residual calm (v3 #262)
- [x] History handoff/compare primary-first + Intel pack notes fold · residual calm (v3 #263)
- [x] History import primary-first + Findings filter notes after controls · residual calm (v3 #264)
- [x] Case context export primary-first + Scan advanced notes after topics · residual calm (v3 #265)
- [x] History list / Intel overview / Dashboard queue / Inventory host notes after controls · residual calm (v3 #266)
- [x] Settings more-map after cards + Intel scenario notes after actions + Dashboard monitor notes after jobs · residual calm (v3 #267)
- [x] Findings export tip after ③ + Scan pack notes after fields + Inventory posture notes after toolbar + Timeline notes after steps · residual calm (v3 #268)
- [x] Scan step notes after controls + Findings filter notes after advanced + History monitor tip after row + Intel overview notes after panels · residual calm (v3 #269)
- [x] Home CTA before recipe + Dashboard monitor notes after primary + Case binding notes after export + empty_state CTA-first · residual calm (v3 #270)
- [x] Settings daily CTA first + Intel cold CTA first + Scan nudge CTA before status + Export success CTA first · residual calm (v3 #271)
- [x] Welcome CTA first + Findings clean CTA first + Home clean/export-fail CTA first + Scan failure Retry first · residual calm (v3 #272)
- [x] Findings/History export-fail Retry first + Home open CTA before posture + Inventory host actions before samples · residual calm (v3 #273)
- [x] Findings empty shorter + allowlist path fold + quieter monitor/export hovers + scenario tip shorter + evidence CLI under fold · residual calm (v3 #281)
- [x] Scan empty quieter + clean muted + Intel monitor fold closed CTA-first + History/Inventory empty shorter + case notes shorter · residual calm (v3 #280)
- [x] Home empty quieter + fill-posture fold + clean status fold + package Update-first + simple empty bodies shorter · residual calm (v3 #279)
- [x] Home state-aware header + Settings warm map fold + post-scan status fold + clean handoff fold + empty log quieter · residual calm (v3 #278)
- [x] Settings/Intel cold notes fold + empty_state multi-body fold + Scan case strip CTA first · residual calm (v3 #277)
- [x] Home recipe under fold + sidebar scan quiet + Findings density fold + Scan header quieter · residual calm (v3 #276)
- [x] Welcome recipe under fold + live scan metrics under fold + scenario chips first + simple recommendation muted · residual calm (v3 #275)
- [x] History handoff case-id after CTAs + Inventory metrics after actions + Home scanning muted + cold subtitles quieter · residual calm (v3 #274)

- Residual quieting #282: custom-rules path fold, handoff controls-first, shorter export/API notes.

- Residual quieting #283: Intel monitor path fold, live-scan tip fold, Findings empty merge.

- Residual quieting #284: full empty SOC maps shorter, quieter headers, Intel scenario CLI merge.

- Residual quieting #285: Home full empty shorter, offline CLI wall trimmed, quieter nudge/handoff.

- Residual quieting #286: Settings safety shorter, readiness/advanced pack tips quieter, compare notes merged.

- Residual quieting #287: F1 simple help shortened to daily path; handoff/import notes merged.
