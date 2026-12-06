//! Loopback API + continuous monitor helpers (Settings / CLI parity).
use eframe::egui;

use super::{App, Language, ScanUpdate};

impl App {

    pub(super) fn start_local_api_server(&mut self) {
        if self.api_server_running {
            return;
        }
        let bind = self.api_bind.trim().to_string();
        if bind.is_empty() {
            self.api_server_message = self
                .t("需要绑定地址状态", "Local API Bind Address Required Status")
                .to_string();
            return;
        }
        let token = {
            let t = self.api_token.trim();
            if t.is_empty() {
                crate::api::resolve_api_token(None)
            } else {
                Some(t.to_string())
            }
        };
        let cfg = crate::api::ApiServerConfig {
            bind: bind.clone(),
            token,
            allow_non_loopback: false,
            default_profile: self.profile.as_str().to_string(),
        };

        // Bind on the UI path so port-in-use / permission errors surface immediately,
        // while the accept loop never runs on the egui thread.
        match crate::api::bind_listener(&cfg) {
            Ok(listener) => {
                self.api_server_running = true;
                self.api_bar_ok = None;
                self.api_bar_label = "…".to_string();
                self.api_bar_detail = self
                    .t("…", "…")
                    .to_string();
                self.api_bar_refreshed_at = None;
                self.api_bar_probe_inflight = false;
                // v3 #406: API start message readable.
                self.api_server_message = format!(
                    "{} http://{}",
                    self.t("API 已启动状态", "Local API Server Started Status"),
                    bind
                );
                self.add_log(self.api_server_message.clone());
                let tx = self.tx.clone();
                // v3 #901: background stop Status residual parity (ZH/EN).
                let language = self.language;
                std::thread::spawn(move || {
                    if let Err(e) = crate::api::serve_listener(listener, cfg) {
                        tracing::error!("stop {e:#}");
                        let message = match language {
                            Language::Zh => format!("本机 API 停止失败状态：{e:#}"),
                            Language::En => format!("Local API Stop Failed Status: {e:#}"),
                        };
                        let _ = tx.send(ScanUpdate::ApiStatus {
                            running: Some(false),
                            message,
                        });
                    }
                });
            }
            Err(e) => {
                self.api_server_running = false;
                self.api_bar_ok = None;
                self.api_bar_label = String::new();
                self.api_bar_detail = String::new();
                self.api_bar_probe_inflight = false;
                // v3 #592: API start failure readable (not bare Failed).
                self.api_server_message = format!(
                    "{}: {e}",
                    self.t("API 启动未成功状态", "Local API Server Start Failed Status")
                );
                self.add_log(self.api_server_message.clone());
            }
        }
    }

    pub(super) fn probe_local_api_health(&mut self) {
        let bind = self.api_bind.trim().to_string();
        if bind.is_empty() {
            self.api_server_message = self
                .t("需要绑定地址状态", "Local API Bind Address Required Status")
                .to_string();
            return;
        }
        let base = if bind.starts_with("http://") || bind.starts_with("https://") {
            bind
        } else {
            format!("http://{bind}")
        };
        let token = {
            let t = self.api_token.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        };
        // Never block the egui UI thread on TCP connect (enterprise responsiveness).
        self.api_server_message = self
            .t("…", "…")
            .to_string();
        let tx = self.tx.clone();
        // v3 #901: health probe error Status residual parity (ZH/EN).
        let language = self.language;
        std::thread::spawn(move || {
            let msg = match crate::api::fetch_health(&base, token.as_deref()) {
                // v3 #592: health probe readable (not s/v/c/a cipher).
                Ok(h) => format!(
                    "OK schema={} version={} cases={} auth={}",
                    h.schema, h.tool_version, h.cases, h.auth_required
                ),
                Err(e) => match language {
                    Language::Zh => format!("本机 API HTTP 错误状态：{e}"),
                    Language::En => format!("Local API HTTP Error Status: {e}"),
                },
            };
            let _ = tx.send(ScanUpdate::ApiStatus {
                running: None,
                message: msg,
            });
        });
    }

    pub(super) fn refresh_monitor_jobs(&mut self) {
        match crate::monitor::MonitorStore::open_default() {
            Ok(store) => match store.list(20) {
                Ok(jobs) => {
                    if jobs.is_empty() {
                        self.monitor_status_text = self
                            .t(
                                "暂无监控任务状态",
                                "No Monitor Tasks Yet Status",
                            )
                            .to_string();
                    } else {
                        let lines: Vec<String> = jobs
                            .iter()
                            .map(|j| {
                                // v3 #544/#592: parity with dashboard monitor daily language.
                                let auth = if j.i_am_authorized {
                                    self.t("已授权状态", "Monitor Job Authorized Status")
                                } else {
                                    self.t("未授权任务状态", "Unauthorized Monitor Job Status")
                                };
                                let case_s = j
                                    .last_case_id
                                    .as_deref()
                                    .unwrap_or_else(|| self.t("无关联案件状态", "No Linked History Case Yet Status"));
                                let status_label = match j.status {
                                    crate::monitor::MonitorJobStatus::Active => {
                                        self.t("运行中状态", "Running Monitor Job Status")
                                    }
                                    crate::monitor::MonitorJobStatus::Paused => {
                                        self.t("已暂停状态", "Monitor Job Paused Status")
                                    }
                                    crate::monitor::MonitorJobStatus::Error => {
                                        self.t("任务异常状态", "Monitor Job Faulted Status")
                                    }
                                };
                                format!(
                                    "{} · {} · {} min · {} · {} · {}",
                                    j.id,
                                    status_label,
                                    j.interval_minutes,
                                    auth,
                                    j.next_run_at.format("%m-%d %H:%M"),
                                    case_s
                                )
                            })
                            .collect();
                        self.monitor_status_text = format!(
                            "{} ({}):\n{}",
                            self.t("监控任务", "Monitor Job List Panel"),
                            jobs.len(),
                            lines.join("\n")
                        );
                    }
                }
                Err(e) => {
                    // v3 #592: monitor list failure readable.
                    self.monitor_status_text =
                        format!("{}: {e}", self.t("监控列表未成功状态", "Monitor Job List Failed Status"));
                }
            },
            Err(e) => {
                // v3 #592: monitor open failure readable.
                self.monitor_status_text = format!(
                    "{}: {e}",
                    self.t("监控打开未成功状态", "Monitor Job Open Failed Status")
                );
            }
        }
        self.add_log(
            self.monitor_status_text
                .lines()
                .next()
                .unwrap_or("monitor")
                .to_string(),
        );
        self.refresh_monitor_bar_counters();
    }

    pub(super) fn add_monitor_job_from_ui(&mut self) {
        let target = if self.monitor_url.trim().is_empty() {
            self.url.trim().to_string()
        } else {
            self.monitor_url.trim().to_string()
        };
        if target.is_empty() {
            self.monitor_status_text = self
                .t("需要目标 URL 状态", "Monitor Target URL Required Status")
                .to_string();
            return;
        }
        if !self.authorization_acknowledged {
            self.monitor_status_text = self
                .t(
                    "需要先完成授权",
                    "Start ① Path · Authorize",
                )
                .to_string();
            return;
        }
        match crate::monitor::MonitorStore::open_default() {
            Ok(store) => {
                match store.add(
                    &target,
                    self.profile.as_str(),
                    self.monitor_interval_mins.max(1),
                    true,
                    Some("gui"),
                    false,
                ) {
                    Ok(job) => {
                        // v3 #592: interval unit readable (not bare m cipher).
                        self.monitor_status_text = format!(
                            "{} {} · {} min",
                            self.t("已添加监控任务状态", "Monitor Job Added Status"),
                            job.id,
                            job.interval_minutes
                        );
                        self.add_log(self.monitor_status_text.clone());
                        self.refresh_monitor_jobs();
                    }
                    Err(e) => {
                        // v3 #592: monitor add failure readable.
                        self.monitor_status_text =
                            format!("{}: {e}", self.t("监控添加未成功状态", "Monitor Job Add Failed Status"));
                    }
                }
            }
            Err(e) => {
                // v3 #592: monitor open failure readable.
                self.monitor_status_text = format!(
                    "{}: {e}",
                    self.t("监控打开未成功状态", "Monitor Job Open Failed Status")
                );
            }
        }
    }

    pub(super) fn run_monitor_tick_from_ui(&mut self) {
        // run_due may invoke full ScanService — never on the egui thread.
        self.monitor_status_text = self
            .t(
                "…",
                "…",
            )
            .to_string();
        let tx = self.tx.clone();
        // v3 #901: monitor tick error Status residual parity (ZH/EN).
        let language = self.language;
        std::thread::spawn(move || {
            let msg = match crate::monitor::MonitorStore::open_default() {
                Ok(store) => match crate::monitor::run_due(&store, 8) {
                    Ok(summary) => {
                        let mut s = format!(
                            "t{}r{}f{}",
                            summary.due_jobs, summary.ran, summary.failed
                        );
                        for res in summary.results.iter().take(5) {
                            if let Some(err) = &res.error {
                                s.push_str(&format!("\n! {} {}", res.job_id, err));
                            } else {
                                s.push_str(&format!(
                                    "\nok {}+{}-{} c{}",
                                    res.job_id,
                                    res.new_findings,
                                    res.removed_findings,
                                    res.case_id.as_deref().unwrap_or("-")
                                ));
                            }
                        }
                        s
                    }
                    Err(e) => match language {
                        Language::Zh => format!("监控请求失败状态：{e}"),
                        Language::En => format!("Monitor Request Failed Status: {e}"),
                    },
                },
                Err(e) => match language {
                    Language::Zh => format!("监控数据库错误状态：{e}"),
                    Language::En => format!("Monitor Database Error Status: {e}"),
                },
            };
            let _ = tx.send(ScanUpdate::MonitorStatus(msg));
        });
    }


    /// Schedule a non-blocking local API health probe for the chrome status bar (≤ every 5s).
    pub(super) fn ensure_api_bar_fresh(&mut self) {
        if !self.api_server_running {
            return;
        }
        if self.api_bar_probe_inflight {
            return;
        }
        let stale = match self.api_bar_refreshed_at {
            None => true,
            Some(t) => t.elapsed().as_secs() >= 5,
        };
        if !stale {
            return;
        }
        self.schedule_api_bar_probe();
    }

    fn schedule_api_bar_probe(&mut self) {
        let bind = self.api_bind.trim().to_string();
        if bind.is_empty() {
            // v3 #593: empty-bind API chip daily language (not bare err).
            self.api_bar_ok = Some(false);
            self.api_bar_label = self.t("API 异常状态", "Local API Server Unhealthy Status").to_string();
            self.api_bar_detail = self
                .t("需要绑定地址状态", "Local API Bind Address Required Status")
                .to_string();
            self.api_bar_refreshed_at = Some(std::time::Instant::now());
            return;
        }
        let base = if bind.starts_with("http://") || bind.starts_with("https://") {
            bind
        } else {
            format!("http://{bind}")
        };
        let token = {
            let t = self.api_token.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        };
        self.api_bar_probe_inflight = true;
        if self.api_bar_label.is_empty() {
            self.api_bar_label = "…".to_string();
        }
        let tx = self.tx.clone();
        // v3 #901: API bar probe error Status residual parity (ZH/EN).
        let language = self.language;
        std::thread::spawn(move || {
            let msg = match crate::api::fetch_health(&base, token.as_deref()) {
                // v3 #592: health probe readable (not s/v/c/a cipher).
                Ok(h) => format!(
                    "OK schema={} version={} cases={} auth={}",
                    h.schema, h.tool_version, h.cases, h.auth_required
                ),
                Err(e) => match language {
                    Language::Zh => format!("本机 API HTTP 错误状态：{e}"),
                    Language::En => format!("Local API HTTP Error Status: {e}"),
                },
            };
            let _ = tx.send(ScanUpdate::ApiStatus {
                running: None,
                message: msg,
            });
        });
    }

    /// Refresh lightweight monitor counters for the chrome status bar (≤ every 5s).
    pub(super) fn ensure_monitor_bar_fresh(&mut self) {
        let stale = match self.monitor_bar_refreshed_at {
            None => true,
            Some(t) => t.elapsed().as_secs() >= 5,
        };
        if !stale {
            return;
        }
        self.refresh_monitor_bar_counters();
    }

    pub(super) fn refresh_monitor_bar_counters(&mut self) {
        match crate::monitor::MonitorStore::open_default() {
            Ok(store) => match store.list(64) {
                Ok(jobs) => {
                    self.monitor_bar_total = jobs.len();
                    self.monitor_bar_active = jobs
                        .iter()
                        .filter(|j| matches!(j.status, crate::monitor::MonitorJobStatus::Active))
                        .count();
                    self.monitor_bar_unauth = jobs.iter().filter(|j| !j.i_am_authorized).count();
                }
                Err(_) => {
                    self.monitor_bar_total = 0;
                    self.monitor_bar_active = 0;
                    self.monitor_bar_unauth = 0;
                }
            },
            Err(_) => {
                self.monitor_bar_total = 0;
                self.monitor_bar_active = 0;
                self.monitor_bar_unauth = 0;
            }
        }
        self.monitor_bar_refreshed_at = Some(std::time::Instant::now());
    }

    pub(super) fn open_shortcuts_help(&mut self) {
        // v3 #2124: F1 path language; enterprise gates + residual-empty reaffirm.
        if self.ui_simple {
            self.help_title = self
                .t("日常路径 · F1", "Daily Path · F1 Panel")
                .to_string();
            self.help_body = match self.language {
                Language::Zh => "日常路径标签（状态栏 ①②③）
① 授权 → URL → 扫描
② 发现路径：待处置筛选面板 · F/B/S 发现分诊路径
③ 导出路径：SARIF 发现报告（Ctrl+Shift+E）

首开标签：状态栏/扫描页「先 ①」· 勾选「我已获得授权扫描」状态提示
扫后标签：① 完成 · ②（待处置 · F/B/S 发现分诊路径）· ③ SARIF 发现报告 · 回 ① 路径
次要在 ··· 标签 · L 关闭事件日志侧栏 · 设置 · 更多高级操作员设置面板 · Esc 关闭帮助面板
资源标签：日志上限 简约120/完整400 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · Findings 可释放证据内存（自动/手动） · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 紧凑布局降低绘制负荷".to_string(),
                Language::En => "Daily Path Label (Status ①②③)
① authorize → URL → Scan
② Findings Path: Open Items Filter Panel · F/B/S Finding Triage Path
③ Export Path: SARIF Findings Report (Ctrl+Shift+E)

First Open Label: Status/Scan Header Start ① · Check I Am Authorized to Scan Status
After Scan Label: ① Done · ② (Open Items · F/B/S Finding Triage Path) · ③ SARIF Findings Report · Back to ① Path
Secondary Under ··· Label · L Closes Event Log Side Panel · Settings · More Advanced Operator Settings Panel · Esc Closes Help Panel
Resources Label: Log Cap Simple120/Full400 · ~4FPS Scan · ~500ms Active · ~3s Idle · Free Evidence Memory on Findings (Auto/Manual) · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Compact Layout Lowers Draw Load".to_string(),
            };
        } else {
            self.help_title = self
                .t("全部功能 · 快捷键", "All Features · Shortcuts Panel")
                .to_string();
            self.help_body = match self.language {
                Language::Zh => "导航键标签: 1–7
全局键标签: F1 · Esc · L 关闭事件日志侧栏 · Ctrl+, 设置 · Ctrl+Shift+E 导出 SARIF 发现报告
日常路径标签: ① 授权 → URL → 扫描 · ② F/B/S 发现分诊路径 · ③ SARIF 发现报告
完整控制台标签: 配置档/管线/规则包可用；高级在折叠区面板
发现分诊键标签: F/B/S/O · N/J · P/K
CLI 操作员标签: scan --i-am-authorized · export findings report
资源标签: 扫描中约 4FPS 刷新 · 活动约 500ms · 空闲约 3s · 日志上限 简约120/完整400 · Findings 可释放证据内存（自动/手动） · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 紧凑布局降低绘制负荷".to_string(),
                Language::En => "Navigation Keys Label: 1–7
Global Keys Label: F1 · Esc · L Closes Event Log Side Panel · Ctrl+, Settings · Ctrl+Shift+E Export SARIF Findings Report
Daily Path Label: ① authorize → URL → Scan · ② F/B/S Finding Triage Path · ③ SARIF Findings Report
Full Console Label: Profiles/Pipeline/Packs Available; Advanced Under Folds Panel
Finding Triage Keys Label: F/B/S/O · N/J · P/K
CLI Operator Label: scan --i-am-authorized · export findings report
Resources Label: ~4FPS While Scanning · ~500ms Active Repaint · ~3s Idle Repaint · Log Cap Simple120/Full400 · Free Evidence Memory on Findings (Auto/Manual) · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Compact Layout Lowers Draw Load".to_string(),
            };
        }
        self.help_anchor_pos = Some(egui::pos2(24.0, 24.0));
        self.help_window_open = true;
    }

}
