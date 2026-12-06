//! Dashboard overview for IR analyst workspace (v3 one-screen decision).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::detector::blacklist::BlacklistStore;
use crate::model::{FindingStatus, Severity};
use crate::profile::ProfileKind;

impl App {
    pub(in super::super) fn show_dashboard_page(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            if self.ui_simple {
                self.t("日常首页", "Daily Home Overview Panel")
            } else {
                self.t("概览", "Operator Overview Panel")
            },
            // v3 #551: simple + full Overview subtitle is phase-short (not Posture wall).
            Some(if self.report.is_none()
                && !self.scanning
                && self.case_summaries.is_empty()
            {
                self.t("先 ①", "Start ①")
            } else if self.scanning {
                self.t("① 扫描会话状态中…", "① Scanning Session Status…")
            } else if self
                .report
                .as_ref()
                .map(|r| r.open_finding_count())
                .unwrap_or(0)
                > 0
            {
                self.t("② 发现", "② Findings")
            } else if self.report.is_some() {
                self.t("③ 导出", "③ Export")
            } else {
                self.t("① 扫描", "① Scan")
            }),
        );

        // --- Risk posture strip ---
        let open_n = self
            .report
            .as_ref()
            .map(|r| r.open_finding_count())
            .unwrap_or(0);
        let total_n = self
            .report
            .as_ref()
            .map(|r| r.suspicious_domains.len())
            .unwrap_or(0);
        let crit = self.count_open_by_severity(Severity::Critical);
        let high = self.count_open_by_severity(Severity::High);
        let med = self.count_open_by_severity(Severity::Medium);
        let low = self.count_open_by_severity(Severity::Low);
        let hid = self.count_open_with(|f| f.has_hidden_occurrence());
        let inj = self.count_open_with(|f| f.has_injection_occurrence());
        let pkg = BlacklistStore::load_local().unwrap_or_default().status();

        let (posture_label, posture_color) = if self.scanning {
            (self.t("扫描会话状态中…", "Scanning Session Status…"), colors::BUSY)
        } else if open_n == 0 && self.report.is_none() {
            (self.t("先 ①", "Start ①"), colors::INFO)
        } else if crit > 0 {
            (self.t("危急", "Critical"), colors::SEV_CRITICAL)
        } else if high > 0 {
            (self.t("高危", "High"), colors::SEV_HIGH)
        } else if open_n > 0 {
            (self.t("有待处置状态", "Open Items Status"), colors::SEV_MEDIUM)
        } else if total_n > 0 {
            (self.t("已分诊完成状态", "Finding Triage Complete Status"), colors::SUCCESS)
        } else {
            (self.t("无威胁命中状态", "No Threat Finding Hits Yet Status"), colors::SUCCESS)
        };

        // Simple Home: "What to do now" owns state — skip redundant posture chrome (#155).
        if !self.ui_simple {
            egui::Frame::group(ui.style())
                .fill(colors::BG_ELEVATED)
                .stroke(egui::Stroke::new(1.0_f32, posture_color))
                .rounding(egui::Rounding::same(6.0_f32))
                .inner_margin(egui::Margin::symmetric(12.0_f32, 8.0_f32))
                .show(ui, |ui| {
                    // v3 #551: posture pill sole live signal; stage only while scanning (parity #547).
                    ui.horizontal(|ui| {
                        widgets::status_pill(ui, posture_label, posture_color);
                        if self.scanning {
                            // v3 #576: full Home stage i18n (parity chrome #575 / chips #574).
                            ui.add(egui::Spinner::new().size(12.0));
                            // v3 #582: shared stage label helper (display.rs).
                            let stage_label = self.pipeline_stage_label();
                            ui.label(
                                egui::RichText::new(stage_label)
                                    .small()
                                    .color(colors::TEXT_MUTED),
                            )
                            .on_hover_text(self.t("扫描阶段状态", "Scan Pipeline Stage Status"));
                        }
                        if let Some(case_id) = self.active_case_id.as_ref() {
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}: {}",
                                    self.t("当前案件", "Active Case Label"),
                                    widgets::truncate_middle(case_id, 28)
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                    });
                });
            ui.add_space(10.0);
        }

        if self.ui_simple {
            self.show_dashboard_simple_home(
                ui,
                open_n,
                total_n,
                crit,
                high,
                posture_label,
                posture_color,
            );
            return;
        }

        // --- KPI row (v3 #169: full-console calm — decision-relevant only) ---
        ui.horizontal_wrapped(|ui| {
            // v3 #551: Open KPI only while open work remains (no Open 0 noise).
            if open_n > 0 {
                widgets::kpi_tile(
                    ui,
                    self.t("待处置", "Open Items Count"),
                    &open_n.to_string(),
                    colors::SEV_HIGH,
                );
            }
            if crit > 0 || high > 0 {
                // v3 #580: High+ value readable Crit/High (not crit/high bare slash).
                widgets::kpi_tile(
                    ui,
                    self.t("高危+", "High+ Severity Count"),
                    &format!(
                        "{} {} · {} {}",
                        self.t("严重", "Critical"),
                        crit,
                        self.t("高危", "High"),
                        high
                    ),
                    if crit > 0 {
                        colors::SEV_CRITICAL
                    } else {
                        colors::SEV_HIGH
                    },
                );
            }
            if hid + inj > 0 {
                // v3 #579: Hidden KPI value readable (not hid/inj cipher; parity #572).
                widgets::kpi_tile(
                    ui,
                    self.t("隐蔽信号", "Hidden Signal Finding Hits Count"),
                    &format!(
                        "{} · {} {}",
                        hid,
                        inj,
                        self.t("注入命中", "Injection Evidence Finding Hits Count")
                    ),
                    colors::WARNING,
                );
            }
            if !self.case_summaries.is_empty() {
                // v3 #511: shorter Cases residual.
                widgets::kpi_tile(
                    ui,
                    self.t("历史案件", "History Cases Count"),
                    &self.case_summaries.len().to_string(),
                    colors::ACCENT,
                );
            }
            if pkg.is_stale || pkg.age_hours >= 72 {
                // v3 #580: intel age KPI readable (not Age h cipher).
                widgets::kpi_tile(
                    ui,
                    self.t("情报包龄(h)", "Threat Intel Package Age (h) Label"),
                    &pkg.age_hours.to_string(),
                    colors::WARNING,
                );
            } else if pkg.total_entries > 0 && self.report.is_none() && open_n == 0 {
                // idle home: one intel posture chip only when DB loaded
                widgets::kpi_tile(
                    ui,
                    self.t("情报条目", "Threat Intel Package Entries Count"),
                    &pkg.total_entries.to_string(),
                    colors::INFO,
                );
            }
        });

        ui.add_space(8.0);

        // Monitor is secondary on daily path — collapsed unless jobs exist (#169).
        let mon_jobs = crate::monitor::MonitorStore::open_default()
            .ok()
            .and_then(|store| store.list(1).ok())
            .map(|j| j.len())
            .unwrap_or(0);
        // v3 #232/#311: monitor posture always collapsed; quieter optional title.
        // v3 #511: quieter monitor fold title residual.
        let mon_label = if mon_jobs > 0 {
            format!(
                "{} · {}",
                self.t("监控态势状态", "Monitor Job Posture Status"),
                mon_jobs
            )
        } else {
            self.t("监控态势状态", "Monitor Job Posture Status").to_string()
        };
        egui::CollapsingHeader::new(mon_label)
            .default_open(false)
            .show(ui, |ui| {
                self.show_dashboard_monitor_posture(ui);
            });

        // --- Two-column: priority queue + next actions ---
        ui.columns(2, |cols| {
            // Left: priority open findings (clickable → Findings)
            cols[0].push_id("dash_priority", |ui| {
                // v3 #312: quieter open-queue title + shorter empty tips.
                egui::CollapsingHeader::new(format!(
                    "{} ({})",
                    self.t("待处置队列", "Open Items Queue Panel"),
                    open_n
                ))
                .default_open(open_n > 0)
                .show(ui, |ui| {
                    let top = self.priority_open_findings(8);
                    if top.is_empty() {
                        // v3 #530: empty queue is actionable (not a muted wall).
                        if self.report.is_none() {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("① 扫描", "① Scan")).strong(),
                                )
                                .on_hover_text(self.t(
                                    "尚无发现 · 先 ①",
                                    "No Findings · Start ① Path",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Scan;
                            }
                        } else if ui
                            .button(
                                egui::RichText::new(self.t("③ SARIF", "③ SARIF")).strong(),
                            )
                            .on_hover_text(self.t(
                                "无待处置状态 · 可 ③ 路径",
                                "No Open Items Yet Status · Ready for ③ Export",
                            ))
                            .clicked()
                        {
                            self.export_sarif();
                        }
                    } else {
                        // v3 #256/#266: priority rows first; click tip after queue controls.
                        for item in top {
                            let sev_color = widgets::severity_color(&item.severity);
                            let badges = format!(
                                "{}{}",
                                if item.hidden {
                                    self.t("隐蔽信号", "Hidden Signal Finding Hits Count")
                                } else {
                                    "-"
                                },
                                if item.injection {
                                    self.t("注入命中", "Injection Evidence Finding Hits Count")
                                } else {
                                    "-"
                                }
                            );
                            let label = format!(
                                "[{badges}] {} · {}",
                                widgets::truncate_middle(&item.domain, 36),
                                item.severity
                            );
                            let response = ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(label)
                                            .monospace()
                                            .color(sev_color),
                                    )
                                    .fill(colors::BG_PANEL)
                                    .stroke(egui::Stroke::new(1.0_f32, colors::BORDER)),
                                )
                                // v3 #554: readable Open hover (not cryptic O).
                                .on_hover_text(self.t(
                                    "打开 · ②",
                                    "Open · ② Findings",
                                ));
                            if response.clicked() {
                                self.finding_status_filter = Some(FindingStatus::Open);
                                self.finding_min_severity = match item.severity {
                                    Severity::Critical | Severity::High => {
                                        Some(item.severity.clone())
                                    }
                                    _ => None,
                                };
                                self.selected_result = Some(item.index);
                                self.findings_timeline_expanded = false;
                                self.page = WorkspacePage::Findings;
                            }
                        }
                        ui.add_space(4.0);
                        // v3 #554: Open sole small primary; High+ + CLI under one ···.
                        ui.horizontal(|ui| {
                            if ui
                                .small_button(self.t("待处置项", "Open Items"))
                                .on_hover_text(self.t(
                                    "点待处置 · ②",
                                    "Open Items · ② Finding Triage Path",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Findings;
                            }
                            ui.menu_button("···", |ui| {
                                if crit + high > 0 {
                                    if ui
                                        .button(self.t("高危+ 待处置", "High+ Open Items Filter Action"))
                                        .clicked()
                                    {
                                        self.finding_status_filter = Some(FindingStatus::Open);
                                        self.finding_min_severity = Some(Severity::High);
                                        self.page = WorkspacePage::Findings;
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                }
                                ui.label(
                                    egui::RichText::new(self.t("命令行示例", "CLI Operator Path Examples Panel"))
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                );
                                ui.monospace("case findings <ID> --min-severity high");
                                ui.monospace("case iocs <ID> --hidden-only --format csv");
                            })
                            .response
                            .on_hover_text(self.t("高危筛选 · 命令行示例", "High+ Filter · CLI Operator Path Examples Panel"));
                        });
                    }
                });
            });

            // Right: next actions + severity breakdown + pipeline
            cols[1].push_id("dash_actions", |ui| {
                widgets::section_card(ui, self.t("下一步", "Next Operator Step Panel"), |ui| {
                    // v3 #551: one strong primary by phase; recovery under ···.
                    ui.horizontal_wrapped(|ui| {
                        if open_n > 0 {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("② 发现", "② Findings")).strong(),
                                )
                                .on_hover_text(self.t("② · F/B/S 发现分诊", "② · F/B/S Finding Triage Path"))
                                .clicked()
                            {
                                self.finding_status_filter =
                                    Some(crate::model::FindingStatus::Open);
                                self.page = WorkspacePage::Findings;
                            }
                        } else if self.report.is_some() {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("③ 导出", "③ Export")).strong(),
                                )
                                .on_hover_text(self.t("③ SARIF", "③ SARIF Path"))
                                .clicked()
                            {
                                self.page = WorkspacePage::Findings;
                            }
                        } else {
                            // Cold / no report: ① Scan (Quick profile applied).
                            if ui
                                .button(
                                    egui::RichText::new(self.t("① 扫描", "① Scan")).strong(),
                                )
                                .on_hover_text(self.t(
                                    "① 授权 → URL → 扫描",
                                    "① authorize → URL → Scan",
                                ))
                                .clicked()
                            {
                                self.profile = ProfileKind::Quick;
                                let cfg = ProfileKind::Quick.build_config();
                                self.depth = cfg.crawler.max_depth;
                                self.max_pages = cfg.crawler.max_pages;
                                self.concurrency = cfg.crawler.concurrency;
                                self.timeout = cfg.crawler.timeout;
                                self.page = WorkspacePage::Scan;
                                if !self.authorization_acknowledged {
                                    self.scan_focus_auth = true;
                                }
                            }
                        }
                        // v3 #555: Scenarios under ··· (① sole peer primary when cold).
                        ui.menu_button("···", |ui| {
                            if self.report.is_none() {
                                ui.label(
                                    egui::RichText::new(self.t("场景包", "Detection Scenario Packs List Panel"))
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                );
                                if ui
                                    .button(self.t("IR 基线", "IR Baseline Detection Pack Option"))
                                    .on_hover_text(self.t(
                                        "IR 包 · ①",
                                        "IR Packs · Start ① Path",
                                    ))
                                    .clicked()
                                {
                                    self.launch_scan_with_scenario(
                                        super::pack_catalog::PackScenario::IrBaseline,
                                    );
                                    ui.close_menu();
                                }
                                self.show_scenario_launch_chips(ui);
                                ui.separator();
                            }
                            // Rescan only when primary is not already ①.
                            if self.report.is_some() {
                                if ui
                                    .button(self.t("① 扫描", "① Scan"))
                                    .on_hover_text(self.t(
                                        "① 授权 → URL → 扫描",
                                        "① authorize → URL → Scan",
                                    ))
                                    .clicked()
                                {
                                    self.profile = ProfileKind::Quick;
                                    let cfg = ProfileKind::Quick.build_config();
                                    self.depth = cfg.crawler.max_depth;
                                    self.max_pages = cfg.crawler.max_pages;
                                    self.concurrency = cfg.crawler.concurrency;
                                    self.timeout = cfg.crawler.timeout;
                                    self.page = WorkspacePage::Scan;
                                    if !self.authorization_acknowledged {
                                        self.scan_focus_auth = true;
                                    }
                                    ui.close_menu();
                                }
                            }
                            if open_n == 0 {
                                if ui.button(self.t("② 发现", "② Findings")).clicked() {
                                    self.page = WorkspacePage::Findings;
                                    ui.close_menu();
                                }
                            }
                            if ui.button(self.t("主机清单", "Host Inventory")).clicked() {
                                self.page = WorkspacePage::Inventory;
                                ui.close_menu();
                            }
                            if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                self.refresh_case_summaries();
                                self.page = WorkspacePage::History;
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("监控设置", "Monitor Job Settings Panel"))
                                .on_hover_text(self.t(
                                    "① 授权",
                                    "Start ① Path · Authorize First",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Settings;
                                ui.close_menu();
                            }
                            if ui.button(self.t("情报包", "Threat Intel Package Panel")).clicked() {
                                self.package_window_open = true;
                                ui.close_menu();
                            }
                            if ui.button(self.t("快捷键帮助", "Keyboard Shortcut Help Map Panel")).clicked() {
                                self.open_shortcuts_help();
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #568: content-specific ··· hover with/without report.
                        .on_hover_text(if self.report.is_none() {
                            self.t("场景 · 更多", "Detection Scenarios · More Actions Menu")
                        } else {
                            self.t("情报包 · 快捷键", "Threat Intel Package · Shortcuts Panel")
                        });
                    });

                    // v3 #306: ③ export chrome open when report exists (no extra handoff fold).
                    if self.report.is_some() {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("③ SARIF", "③ SARIF"))
                                        .strong(),
                                )
                                // v3 #526: next-step tip on ③ hover (no Tips fold wall).
                                .on_hover_text(self.t(
                                    "③ SARIF · 然后 ①",
                                    "③ SARIF · Then ①",
                                ))
                                .clicked()
                            {
                                self.export_sarif();
                            }
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                                    self.export_html();
                                    ui.close_menu();
                                }
                                if ui.button(self.t("导出 JSON", "Export JSON Findings Report Action")).clicked() {
                                    self.export_json();
                                    ui.close_menu();
                                }
                                if ui.button(self.t("事件备注报告", "Incident Notes Report Export Action")).clicked() {
                                    self.export_incident_markdown();
                                    ui.close_menu();
                                }
                            })
                            .response
                                                        // v3 #568: content-specific ··· hover.
                            .on_hover_text(self.t("导出格式", "Export Report Formats Menu"));
                        });
                        // v3 #526: export tip on SARIF hover when button exists above;
                        // keep full-only optional Tips only if no hover was set — drop fold.
                    } else {
                        ui.add_space(6.0);
                        // v3 #530: empty handoff is one strong ① CTA (no muted wall).
                        if ui
                            .button(
                                egui::RichText::new(self.t("① 扫描", "① Scan"))
                                    .strong()
                                    .size(15.0),
                            )
                            .on_hover_text(self.t(
                                "尚无报告 · 先 ①",
                                "No Report · Start ① Path",
                            ))
                            .clicked()
                        {
                            self.page = WorkspacePage::Scan;
                        }
                    }

                    if open_n > 0 || total_n > 0 {
                        ui.add_space(6.0);
                        egui::CollapsingHeader::new(format!(
                            "{} · C{crit}/H{high}/M{med}/L{low}",
                            self.t("严重度分布", "Finding Severity Breakdown Panel"),
                        ))
                        .default_open(false)
                        .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            widgets::status_pill(
                                ui,
                                &format!("{} {crit}", self.t("严重", "Critical")),
                                colors::SEV_CRITICAL,
                            );
                            widgets::status_pill(
                                ui,
                                &format!("{} {high}", self.t("高危", "High")),
                                colors::SEV_HIGH,
                            );
                            widgets::status_pill(
                                ui,
                                &format!("{} {med}", self.t("中危", "Medium")),
                                colors::SEV_MEDIUM,
                            );
                            widgets::status_pill(
                                ui,
                                &format!("{} {low}", self.t("低危", "Low")),
                                colors::SEV_LOW,
                            );
                        });
                        });
                    }
                });

                ui.add_space(8.0);
                // v3 #551: Packs · progress fold (not bare More; parity #549 labels).
                egui::CollapsingHeader::new(self.t(
                    "规则包 · 进度",
                    "Detection Packs · Progress Panel",
                ))
                .default_open(false)
                .show(ui, |ui| {
                    let extract_on = !self.extract_pack_paths.trim().is_empty();
                    let heur_on = !self.heuristic_pack_paths.trim().is_empty();
                    ui.horizontal(|ui| {
                        widgets::status_pill(
                            ui,
                            if extract_on {
                                // v3 #590: pack pills enabled/disabled (not on/off cipher).
                                // v3 #590: pack pills enabled/disabled (not on/off cipher).
                            self.t("提取包 · 开状态", "Extract Detection Pack · Enabled Status")
                            } else {
                                self.t("提取包 · 关状态", "Extract Detection Pack · Disabled Status")
                            },
                            if extract_on {
                                colors::SUCCESS
                            } else {
                                colors::TEXT_MUTED
                            },
                        );
                        widgets::status_pill(
                            ui,
                            if heur_on {
                                self.t("启发包 · 开状态", "Heuristic Detection Pack · Enabled Status")
                            } else {
                                self.t("启发包 · 关状态", "Heuristic Detection Pack · Disabled Status")
                            },
                            if heur_on {
                                colors::SUCCESS
                            } else {
                                colors::TEXT_MUTED
                            },
                        );
                    });
                    ui.add_space(4.0);
                    self.show_pack_catalog_picker(ui, true, true);
                    // v3 #527: pack_catalog picker owns tip (no peer Tips fold).
                    if extract_on || heur_on {
                        // v3 #306: short path readout after pills.
                        if extract_on {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Extract Pack: {}",
                                    widgets::truncate_middle(
                                        self.extract_pack_paths.trim(),
                                        56
                                    )
                                ))
                                .small()
                                .monospace()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                        if heur_on {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Heuristic Pack: {}",
                                    widgets::truncate_middle(
                                        self.heuristic_pack_paths.trim(),
                                        56
                                    )
                                ))
                                .small()
                                .monospace()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                    }
                    // v3 #554: pack CLI under ··· (not a peer labeled CLI button).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            ui.label(
                                egui::RichText::new(self.t("命令行示例", "CLI Operator Path Examples Panel"))
                                    .small()
                                    .color(colors::TEXT_MUTED),
                            );
                            ui.monospace(
                                "scan --extract-pack … --heuristic-pack … --i-am-authorized <URL>",
                            );
                        })
                        .response
                        .on_hover_text(self.t("命令行示例 · 可选", "CLI Operator Path Examples · Optional Panel"));
                    });

                    ui.add_space(8.0);
                    // v3 #307: pipeline stays optional inside More (not a second nested topic wall).
                    egui::CollapsingHeader::new(self.t("扫描进度面板", "Live Scan Progress Panel"))
                        .default_open(false)
                        .show(ui, |ui| {
                            self.show_pipeline(ui);
                        });
                }); // end More packs/pipeline fold
            });
        });

        // Empty / onboarding
        if self.report.is_none() && self.case_summaries.is_empty() {
            ui.add_space(12.0);
            // v3 #279: empty Home CTA first; simple body one short line.
            // v3 #403: first-open empty uses readable path (not bare ① / ①→②→③).
            let go = if self.ui_simple {
                widgets::empty_state(
                    ui,
                    self.t("先 ①", "Start ①"),
                    &[
                        self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ),
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            } else {
                // v3 #533: full empty also uses authorize recipe (CTA is ① Scan).
                widgets::empty_state(
                    ui,
                    self.t("先 ①", "Start ①"),
                    &[
                        self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ),
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            };
            if go {
                self.page = WorkspacePage::Scan;
            }
        } else if self.report.is_none() {
            // v3 #527: empty_state / History recovery owns next step (no Tips fold wall).
            ui.add_space(8.0);
        }

        // v3 #511: drop empty full-console CLI tip fold (no useful content).
    }
}
