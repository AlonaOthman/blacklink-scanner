//! Workspace chrome: navigation, status strip, log panel, global shortcuts (v3).
//! Nested under `app` so methods can access private App fields.
use eframe::egui;

use super::super::super::widgets;
use super::super::{App, Language, WorkspacePage};

impl App {
    pub(in super::super) fn draw_workspace_chrome(&mut self, ctx: &egui::Context) {
        // Fixed layout + uniform scale-up when window > design canvas (no reflow).
        if self.design_zoom_enabled {
            widgets::apply_design_zoom(ctx);
        } else if (ctx.zoom_factor() - 1.0).abs() > 0.01 {
            ctx.set_zoom_factor(1.0);
        }

        // Fixed shell geometry: nav / center / optional log — widths constant (#169 UX).
        // User may hide the log panel via explicit toggle only; never by window resize.
        // Window min size == design canvas so full chrome remains visible without reflow/wrap.
        let nav_w = widgets::nav_width(self.ui_compact);
        egui::SidePanel::left("workspace_nav")
            .resizable(false)
            .exact_width(nav_w)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.heading("BlackLink");
                    // v3 #531/#586: F1 help control (readable vs bare ? cipher).
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(self.t("F1 帮助", "F1 Path Help Panel"))
                            .on_hover_text(self.t(
                                "日常路径 / F1",
                                "Daily Path / F1 Help Panel",
                            ))
                            .clicked()
                        {
                            self.open_shortcuts_help();
                        }
                    });
                });
                ui.label(
                    egui::RichText::new(if self.ui_simple {
                        if self.guided_path_unlocked() || self.scanning {
                            // v3 #403: unlocked chrome names daily loop (still short).
                            self.t("①②③ 日常", "①②③ Daily Path")
                        } else {
                            // v3 #531: cold open — one next action (path details on ① hover / F1).
                            self.t("先 ①", "Start ①")
                        }
                    } else {
                        self.t("总览", "Dashboard")
                    })
                    .small()
                    .color(super::super::super::theme::colors::TEXT_MUTED),
                );
                ui.separator();
                // Daily path primary (simple): Home / ① Scan / ② Findings.
                // Settings + Hosts/Rules/History fold under More (keys 4–7 still work).
                // v3 #183: cold open collapses secondary nav so only ① is obvious.
                let unlocked = if self.ui_simple {
                    self.guided_path_unlocked()
                } else {
                    true
                };
                let cold_simple = self.ui_simple && !unlocked && !self.scanning;
                if !cold_simple {
                    self.nav_button(
                        ui,
                        WorkspacePage::Dashboard,
                        self.t("总览", "Dashboard"),
                        Some("1"),
                    );
                }
                if cold_simple {
                    // v3 #531: cold ① nav owns path tip (matches empty-state recipe).
                    let selected = self.page == WorkspacePage::Scan;
                    let label = self.t("① 扫描", "① Scan");
                    let response = widgets::nav_item(
                        ui,
                        selected,
                        label,
                        Some("2"),
                        Some(self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        )),
                    );
                    if response.clicked() {
                        self.page = WorkspacePage::Scan;
                        if !self.authorization_acknowledged {
                            self.scan_focus_auth = true;
                        }
                    }
                } else {
                    self.nav_button(
                        ui,
                        WorkspacePage::Scan,
                        if self.ui_simple {
                            self.t("① 扫描", "① Scan")
                        } else {
                            self.t("① 扫描", "① Scan")
                        },
                        Some("2"),
                    );
                }
                if !cold_simple {
                    self.nav_button(
                        ui,
                        WorkspacePage::Findings,
                        if self.ui_simple {
                            self.t("② 发现", "② Findings")
                        } else {
                            self.t("② 发现", "② Findings")
                        },
                        Some("3"),
                    );
                } else {
                    // v3 #531: cold next-step map (not a nav control); hover restates path.
                    ui.label(
                        egui::RichText::new(self.t(
                            "扫后 ②③",
                            "②③ Later",
                        ))
                        .small()
                        .color(super::super::super::theme::colors::TEXT_FAINT),
                    )
                    .on_hover_text(self.t(
                        "① 授权 → URL → 扫描",
                        "① authorize → URL → Scan",
                    ));
                }
                if self.ui_simple {
                    // v3 #502: cold open = direct Settings (no fold/unlock noise).
                    // v3 #549: after unlock More panels holds Hosts/Rules/History/Settings.
                    if cold_simple {
                        // v3 #531: Settings available on cold open (mode/language); tip keeps ① primary.
                        let selected = self.page == WorkspacePage::Settings;
                        let label = self.t("设置", "Settings");
                        let response = widgets::nav_item(
                            ui,
                            selected,
                            label,
                            Some("7"),
                            Some(self.t(
                                "可选 · 日常先 ①",
                                "Optional · Daily Starts at ① Path",
                            )),
                        );
                        if response.clicked() {
                            self.page = WorkspacePage::Settings;
                        }
                    } else {
                        let secondary_open = matches!(
                            self.page,
                            WorkspacePage::Inventory
                                | WorkspacePage::Intel
                                | WorkspacePage::History
                                | WorkspacePage::Settings
                        );
                        egui::CollapsingHeader::new(self.t("更多工作区", "More Workspace Pages Menu Panel"))
                            .default_open(secondary_open)
                            .show(ui, |ui| {
                                if unlocked {
                                    self.nav_button(
                                        ui,
                                        WorkspacePage::Inventory,
                                        self.t("主机清单", "Host Inventory"),
                                        Some("4"),
                                    );
                                    self.nav_button(
                                        ui,
                                        WorkspacePage::Intel,
                                        self.t("规则包", "Detection Rule Packs Menu"),
                                        Some("5"),
                                    );
                                    self.nav_button(
                                        ui,
                                        WorkspacePage::History,
                                        self.t("历史案件", "History Cases"),
                                        Some("6"),
                                    );
                                }
                                self.nav_button(
                                    ui,
                                    WorkspacePage::Settings,
                                    self.t("设置", "Settings"),
                                    Some("7"),
                                );
                            });
                    }
                } else {
                    self.nav_button(
                        ui,
                        WorkspacePage::Inventory,
                        self.t("主机清单", "Host Inventory"),
                        Some("4"),
                    );
                    self.nav_button(
                        ui,
                        WorkspacePage::Intel,
                        self.t("威胁情报", "Threat Intelligence"),
                        Some("5"),
                    );
                    self.nav_button(
                        ui,
                        WorkspacePage::History,
                        self.t("历史案件", "History Cases"),
                        Some("6"),
                    );
                    self.nav_button(
                        ui,
                        WorkspacePage::Settings,
                        self.t("设置", "Settings"),
                        Some("7"),
                    );
                }
                ui.separator();
                if !self.ui_simple {
                    // v3 #547: language/log via ···; log hover L closes (parity #545/#546).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if ui
                                .button(self.t("English", "中文"))
                                .on_hover_text(self.t("界面语言", "Interface Language Settings Panel"))
                                .clicked()
                            {
                                self.language = match self.language {
                                    Language::Zh => Language::En,
                                    Language::En => Language::Zh,
                                };
                                self.persist_gui_prefs();
                                ui.close_menu();
                            }
                            let log_label = if self.show_log_panel {
                                self.t("日志已打开状态", "Event Log Side Panel Open Status")
                            } else {
                                self.t("日志已关闭状态", "Event Log Side Panel Closed Status")
                            };
                            if ui
                                .button(log_label)
                                .on_hover_text(self.t(
                                    "L 关闭事件日志侧栏",
                                    "L Closes Event Log Side Panel Action",
                                ))
                                .clicked()
                            {
                                self.show_log_panel = !self.show_log_panel;
                                self.persist_gui_prefs();
                                ui.close_menu();
                            }
                        })
                        .response
                        .on_hover_text(self.t("语言 · 日志", "Language · Event Log Side Panel Menu"));
                    });
                }
                ui.add_space(6.0);
                // v3 #547: no idle Stage wall; stage lives on Scanning… hover (simple+full).
                if self.scanning {
                    // v3 #276/#547: spinner + short label; stage/metrics on hover only.
                    // v3 #575: stage i18n + readable pages/queue (not p/q cipher).
                    ui.horizontal(|ui| {
                        ui.spinner();
                        // v3 #582: shared stage label helper (display.rs).
                        let stage_label = self.pipeline_stage_label();
                        let _ = ui
                            .small(self.t("① 扫描会话状态中…", "① Scanning Session Status…"))
                            .on_hover_text(format!(
                                "{} · {} {} · {} {}",
                                stage_label,
                                self.t("已扫页", "Pages Scanned Count"),
                                self.pages_scanned,
                                self.t("队列", "Queue Length Count"),
                                self.last_scan_queue_len
                            ));
                    });
                }
                ui.add_space(4.0);
                // v3 #546: full-console legend readable (not bare F1); hover owns keys map.
                if !self.ui_simple {
                    ui.label(
                        egui::RichText::new(self.t(
                            "F1 帮助标签",
                            "F1 Path Help Label",
                        ))
                        .small()
                        .color(super::super::super::theme::colors::TEXT_FAINT),
                    )
                    .on_hover_text(self.t(
                        "F1 帮助 · L 关闭事件日志侧栏 · Ctrl+Shift+E ③",
                        "F1 Path Help Panel · L Closes Event Log Side Panel · Ctrl+Shift+E ③ Export Path",
                    ));
                }
            });

        if matches!(self.page, WorkspacePage::Scan) {
            self.show_scan_input_panel(ctx);
        }

        egui::TopBottomPanel::bottom("status_panel")
            .exact_height(widgets::status_height(self.ui_compact))
            .show(ctx, |ui| {
                // Single-row strip: no wrap; design min-width guarantees full visibility.
                ui.horizontal_centered(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    let level_label = match self.language {
                        Language::Zh => self.status_level.label_zh(),
                        Language::En => self.status_level.label_en(),
                    };
                    // v3 #532: cold short status ("Start ①"); recipe on status hover + ① path step.
                    let status_resp = widgets::status_message_row(
                        ui,
                        self.status_level,
                        &self.status_message,
                        level_label,
                        self.scanning || self.updating_rules,
                    );
                    let cold_status = self.ui_simple
                        && !self.guided_path_unlocked()
                        && !self.scanning;
                    if cold_status {
                        status_resp.on_hover_text(self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ));
                    }
                    if self.ui_simple {
                        ui.separator();
                        self.show_simple_path_steps(ui);
                    }
                    // v3 #241: full Pages/Links only during/after work (no idle 0/0 chrome).
                    if !self.ui_simple && (self.scanning || self.report.is_some() || self.pages_scanned > 0) {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {}",
                                self.t("已扫页", "Pages Scanned Count"),
                                self.pages_scanned
                            ))
                            .small(),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {}",
                                self.t("链接数", "Links Discovered Count"),
                                self.links_found
                            ))
                            .small(),
                        );
                        ui.separator();
                    }
                    let open_n = self
                        .report
                        .as_ref()
                        .map(|r| r.open_finding_count())
                        .unwrap_or(self.suspicious_count);
                    // v3 #548: both modes — Open pill only while open work remains (no Suspicious:0 /
                    // green-zero noise while scanning; path language Open · ② F/B/S).
                    // open=0 pre-export: path steps already emphasize ③ — no competing pill.
                    let show_open_pill = open_n > 0;
                    if show_open_pill {
                        let color = super::super::super::theme::colors::ERROR;
                        let pill_text =
                            format!("{} {}", self.t("待处置", "Open Items Count"), open_n);
                        let tip = self.t("② · F/B/S 发现分诊", "② · F/B/S Finding Triage Path");
                        let resp = widgets::status_pill_with_hover(
                            ui,
                            &pill_text,
                            color,
                            Some(tip),
                        );
                        // Clickable: open ② queue (simple + full).
                        if resp.interact(egui::Sense::click()).clicked()
                            && self.report.is_some()
                        {
                            self.finding_status_filter =
                                Some(crate::model::FindingStatus::Open);
                            self.page = WorkspacePage::Findings;
                        }
                    }
                    // Local API + Mon micro-posture (simple + full: only when relevant)
                    self.ensure_api_bar_fresh();
                    self.ensure_monitor_bar_fresh();
                    // v3 #241: both modes hide idle API:-- / Mon:0/0 placeholders.
                    let show_api_chip = self.api_server_running;
                    let show_mon_chip =
                        self.monitor_bar_total > 0 || self.monitor_bar_unauth > 0;
                    if show_api_chip {
                        ui.separator();
                        let (api_label, api_color, api_tip) = if !self.api_server_running {
                            // v3 #581: API off chip readable (not :-- cipher).
                            (
                                format!(
                                    "{} · {}",
                                    self.t("本机 API 状态", "Local API Server Status"),
                                    self.t("已关闭状态", "Local API Server Offline Status")
                                ),
                                super::super::super::theme::colors::TEXT_MUTED,
                                self.t(
                                    "本机 API 已关闭状态",
                                    "Local API Server Offline Status",
                                )
                                .to_string(),
                            )
                        } else {
                            let state = if self.api_bar_label.is_empty() {
                                "…"
                            } else {
                                self.api_bar_label.as_str()
                            };
                            let color = match self.api_bar_ok {
                                Some(true) => super::super::super::theme::colors::SUCCESS,
                                Some(false) => super::super::super::theme::colors::ERROR,
                                None => super::super::super::theme::colors::INFO,
                            };
                            // v3 #546: chip tip points to Settings (optional, not daily ①).
                            let tip = if self.api_bar_detail.is_empty() {
                                self.t(
                                    "设置 · API（可选）",
                                    "Settings · API (Optional) Panel",
                                )
                                .to_string()
                            } else {
                                format!(
                                    "{} · {}",
                                    self.t(
                                        "设置 · API",
                                        "Settings · API Panel",
                                    ),
                                    self.api_bar_detail
                                )
                            };
                            (format!("{} · {}", self.t("本机 API 状态", "Local API Server Status"), state), color, tip)
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(api_label).small().color(api_color),
                                )
                                .frame(false),
                            )
                            .on_hover_text(api_tip)
                            .clicked()
                        {
                            self.page = WorkspacePage::Settings;
                        }
                    }
                    if show_mon_chip {
                        ui.separator();
                        let mon_color = if self.monitor_bar_unauth > 0 {
                            super::super::super::theme::colors::WARNING
                        } else if self.monitor_bar_active > 0 {
                            super::super::super::theme::colors::SUCCESS
                        } else if self.monitor_bar_total > 0 {
                            super::super::super::theme::colors::INFO
                        } else {
                            super::super::super::theme::colors::TEXT_MUTED
                        };
                        // v3 #583/#605: monitor chip Active/Tasks capital (not bare active/tasks).
                        let mon_label = format!(
                            "{} · {} {} / {} {}",
                            self.t("监控任务", "Monitor Jobs Count"),
                            self.monitor_bar_active,
                            self.t("运行中", "Running Jobs Count"),
                            self.monitor_bar_total,
                            self.t("任务总数", "Total Monitor Jobs Count")
                        );
                        // v3 #406: monitor chip hover readable.
                        let mon_tip = if self.monitor_bar_total == 0 {
                            self.t(
                                "暂无任务状态",
                                "No Monitor Jobs Yet Status",
                            )
                        } else if self.monitor_bar_unauth > 0 {
                            self.t(
                                "有任务未授权状态 · 先 ①",
                                "Monitor Jobs Need Authorization Status · Start ① Path",
                            )
                        } else {
                            self.t(
                                "持续监控状态",
                                "Monitoring Status",
                            )
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(mon_label)
                                        .small()
                                        .color(mon_color),
                                )
                                .frame(false),
                            )
                            .on_hover_text(mon_tip)
                            .clicked()
                        {
                            self.page = WorkspacePage::Settings;
                        }
                    }
                    // Guided simple: hide footer log chevron unless the panel is already open
                    // (open/close via Settings · L / Ctrl+L). Full mode keeps the chrome toggle.
                    if !self.ui_simple || self.show_log_panel {
                        // v3 #586: log toggle readable + hover matches open/closed state.
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let log_btn = if self.show_log_panel {
                                self.t("收起日志 «", "Hide Event Log Side Panel Action «")
                            } else {
                                self.t("展开日志 »", "Show Event Log Side Panel Action »")
                            };
                            let log_tip = if self.show_log_panel {
                                self.t("L 关闭事件日志侧栏", "L Closes Event Log Side Panel Action")
                            } else {
                                self.t("L 打开事件日志侧栏", "L Opens Event Log Side Panel Action")
                            };
                            if ui
                                .small_button(log_btn)
                                .on_hover_text(log_tip)
                                .clicked()
                            {
                                self.show_log_panel = !self.show_log_panel;
                                self.persist_gui_prefs();
                            }
                        });
                    }
                });
            });

        if self.show_log_panel {
            // v3 #181: guided simple log panel is quieter (short title, copy, tight cap).
            let log_cap = if self.ui_simple {
                crate::resource::MAX_GUI_LOG_LINES_SIMPLE
            } else {
                crate::resource::MAX_GUI_LOG_LINES
            };
            egui::SidePanel::right("log_panel")
                .resizable(false)
                .exact_width(widgets::log_width(self.ui_compact))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        // v3 #545: one Event log title (simple+full); tools under ···.
                        ui.heading(self.t("事件日志标题", "Event Log Side Panel Heading"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.menu_button("···", |ui| {
                                let copy_n = if self.ui_simple { 40 } else { 80 };
                                if ui
                                    .button(self.t("复制日志", "Copy Event Log Side Panel Lines Action"))
                                    .on_hover_text(self.t(
                                        "复制最近日志行",
                                        "Copy Recent Log Lines Action",
                                    ))
                                    .clicked()
                                {
                                    self.copy_recent_logs(ui, copy_n);
                                    ui.close_menu();
                                }
                                if ui
                                    .button(self.t("清空日志", "Clear Event Log Side Panel Lines Action"))
                                    .on_hover_text(self.t(
                                        "清空事件日志",
                                        "Clear Event Log Side Panel Action",
                                    ))
                                    .clicked()
                                {
                                    self.logs.clear();
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text(self.t("复制日志 · 清空日志", "Copy · Clear Event Log Side Panel Lines Menu"));
                            // v3 #674: log capacity + repaint policy hover (resource discoverability).
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} / {} {}",
                                    self.logs.len(),
                                    log_cap,
                                    self.t("日志上限状态", "Event Log Side Panel Line Capacity Status")
                                ))
                                .small()
                                .color(super::super::super::theme::colors::TEXT_FAINT),
                            )
                            .on_hover_text(self.t(
                                "日志环形缓冲 · 日志上限 简约120/完整400 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · Findings 可释放证据内存 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 紧凑布局降低绘制负荷",
                                "Log Ring Buffer · Log Cap Simple120/Full400 · ~4FPS Scan · ~500ms Active · ~3s Idle · Free Evidence Memory on Findings · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Compact Layout Lowers Draw Load",
                            ));
                        });
                    });
                    // v3 #545: readable L-closes helper (no cryptic H / bare L).
                    ui.label(
                        egui::RichText::new(if self.ui_simple {
                            // v3 #605: L helper names log panel (not bare L closes).
                            self.t(
                                "L 关闭事件日志侧栏",
                                "L Closes Event Log Side Panel Label",
                            )
                        } else {
                            self.t(
                                "L 关闭事件日志侧栏 · 可选",
                                "L Closes Event Log Side Panel · Optional Label",
                            )
                        })
                        .small()
                        .color(super::super::super::theme::colors::TEXT_FAINT),
                    );
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.logs.is_empty() {
                                // v3 #545: quiet empty (points to Scan without recipe wall).
                                ui.label(
                                    egui::RichText::new(self.t(
                                        "扫描后出现状态",
                                        "Empty Until Scan Status",
                                    ))
                                    .small()
                                    .color(super::super::super::theme::colors::TEXT_FAINT),
                                );
                            } else {
                                for log in &self.logs {
                                    ui.label(
                                        egui::RichText::new(log)
                                            .small()
                                            .color(super::super::super::theme::colors::TEXT_MUTED),
                                    );
                                }
                            }
                        });
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Fixed page chrome; data tables/lists scroll internally. No layout reflow.
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            match self.page {
                WorkspacePage::Dashboard => self.show_dashboard_page(ui),
                WorkspacePage::Findings => self.show_findings_workspace(ui),
                WorkspacePage::Inventory => self.show_inventory_page(ui),
                WorkspacePage::Intel => self.show_intel_page(ui),
                WorkspacePage::History => self.show_history_page(ui),
                WorkspacePage::Settings => self.show_settings_page(ui),
                WorkspacePage::Scan => self.show_scan_page(ui),
            }
        });
    }
}
