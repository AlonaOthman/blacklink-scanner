//! Settings page for analyst workspace defaults (section cards + a11y helpers).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, Language, WorkspacePage};

impl App {
    pub(in super::super) fn show_settings_page(&mut self, ui: &mut egui::Ui) {
        let cold_simple = self.ui_simple
            && !self.guided_path_unlocked()
            && !self.scanning;
        let open_n_hdr = self
            .report
            .as_ref()
            .map(|r| r.open_finding_count())
            .unwrap_or(0);
        widgets::page_header(
            ui,
            self.t("设置", "Settings Panel"),
            // v3 #553: phase-short subtitle (not ①②③ / UI · ①②③ walls).
            Some(if cold_simple {
                self.t("先 ①", "Start ①")
            } else if self.scanning {
                self.t("① 扫描会话状态中…", "① Scanning Session Status…")
            } else if open_n_hdr > 0 {
                self.t("② · 选项", "② Findings · Options Panel")
            } else if self.report.is_some() {
                self.t("③ · 选项", "③ Export · Options Panel")
            } else {
                self.t("日常 · 选项", "Daily Path · Operator Options Panel")
            }),
        );

        // Tab / focus order: Daily path (simple) → Language → Appearance → More settings.
        if !self.ui_simple {
            // v3 #553: keys fold; L closes language (parity chrome).
            egui::CollapsingHeader::new(self.t(
                "快捷键",
                "Keyboard Shortcuts Panel",
            ))
            .default_open(false)
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(self.t(
                        "1–7 · F1 · L 关闭提示",
                        "1–7 · F1 · L Closes Event Log Hint",
                    ))
                    .small()
                    .color(colors::TEXT_MUTED),
                );
            });
            ui.add_space(6.0);
        }

        // Daily path recovery for both modes (#169 full-console calm).
        // v3 #185: cold simple shows only ① primary (②③ appear after first work).
        {
            let daily_title = if cold_simple {
                self.t("① 扫描", "① Scan")
            } else {
                self.t("日常", "Daily Path Panel")
            };
            widgets::section_card(ui, daily_title, |ui| {
                // v3 #207/#271/#277: one strong daily-path CTA first; cold recipe fully under notes fold.
                ui.horizontal_wrapped(|ui| {
                    if cold_simple {
                        if ui
                            .button(
                                egui::RichText::new(self.t("① 扫描", "① Scan"))
                                    .strong()
                                    .size(15.0),
                            )
                            // v3 #524: cold Settings path tip on hover (no Tips fold wall).
                            .on_hover_text(self.t(
                                "① 授权 → URL → 扫描",
                                "① authorize → URL → Scan",
                            ))
                            .clicked()
                        {
                            self.page = WorkspacePage::Scan;
                            if !self.authorization_acknowledged {
                                self.scan_focus_auth = true;
                            }
                        }
                    } else {
                        let open_n = self
                            .report
                            .as_ref()
                            .map(|r| r.open_finding_count())
                            .unwrap_or(0);
                        let has_report = self.report.is_some();
                        if open_n > 0 {
                            if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("② 发现", "② Findings"),
                                    )
                                    .strong()
                                    .size(15.0),
                                )
                                .clicked()
                            {
                                self.finding_status_filter =
                                    Some(crate::model::FindingStatus::Open);
                                self.page = WorkspacePage::Findings;
                            }
                        } else if has_report {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("③ 导出", "③ Export"))
                                        .strong()
                                        .size(15.0),
                                )
                                .on_hover_text(self.t(
                                    "③ 导出 SARIF",
                                    "③ Export SARIF",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Findings;
                            }
                        } else {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("① 扫描", "① Scan"))
                                        .strong()
                                        .size(15.0),
                                )
                                // v3 #534: warm ① CTA hover owns authorize recipe.
                                .on_hover_text(self.t(
                                    "① 授权 → URL → 扫描",
                                    "① authorize → URL → Scan",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Scan;
                                if !self.authorization_acknowledged {
                                    self.scan_focus_auth = true;
                                }
                            }
                        }
                    }
                });
                // v3 #529: daily CTA hover owns path map (cold path tip already on ①;
                // warm/full no longer need a peer Tips fold wall).

                if !cold_simple {
                    // v3 #197/#218: recovery links via ··· (no dual More wall).
                    ui.add_space(4.0);
                    let open_n = self
                        .report
                        .as_ref()
                        .map(|r| r.open_finding_count())
                        .unwrap_or(0);
                    let has_report = self.report.is_some();
                    // v3 #553: rescan recovery for simple+full when work exists.
                    let offer_rescan = open_n > 0 || has_report;
                    let more_links = self.t("恢复 · 总览", "Recovery · Operator Overview Panel");
                    // v3 #218/#223/#553: recovery links via ··· (daily path primary stays strong).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if offer_rescan
                                && ui.button(self.t("① 扫描", "① Scan")).clicked()
                            {
                                self.page = WorkspacePage::Scan;
                                if !self.authorization_acknowledged {
                                    self.scan_focus_auth = true;
                                }
                                ui.close_menu();
                            }
                            if ui.button(self.t("总览", "Dashboard")).clicked() {
                                self.page = WorkspacePage::Dashboard;
                                ui.close_menu();
                            }
                            if ui.button(self.t("F1 帮助", "F1 Path Help Panel")).clicked() {
                                self.open_shortcuts_help();
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("显示欢迎", "Show Welcome Wizard Panel Option"))
                                .on_hover_text(self.t(
                                    "再显示欢迎",
                                    "Show Welcome Wizard Again Action",
                                ))
                                .clicked()
                            {
                                self.reopen_welcome_wizard();
                                ui.close_menu();
                            }
                        })
                        .response
                        .on_hover_text(more_links);
                    });
                }
            });
            ui.add_space(8.0);
        }

        // v3 #240: language is secondary to Daily path / Appearance (collapsed by default).
        egui::CollapsingHeader::new(self.t("界面语言", "Interface Language Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(matches!(self.language, Language::Zh), "中文")
                        .clicked()
                    {
                        self.language = Language::Zh;
                        self.persist_gui_prefs();
                    }
                    if ui
                        .selectable_label(matches!(self.language, Language::En), "English")
                        .clicked()
                    {
                        self.language = Language::En;
                        self.persist_gui_prefs();
                    }
                });
                // v3 #529: language selectables own language education (no Tips fold).
            });

        ui.add_space(8.0);
        widgets::section_card(
            ui,
            if self.ui_simple {
                self.t("外观", "UI Appearance Settings Panel")
            } else {
                self.t("外观", "UI Appearance Settings Panel")
            },
            |ui| {

            let simple_label = self.t(
                "简约引导",
                "Guided Simple Operator Mode Option",
            );
            let was_simple = self.ui_simple;
            if ui.checkbox(&mut self.ui_simple, simple_label).changed() {
                self.persist_gui_prefs();
                if was_simple && !self.ui_simple {
                    self.set_status(
                        super::super::super::theme::StatusLevel::Info,
                        self.t(
                            "已切换为完整模式",
                            "Switched to Full Operator Console Mode",
                        )
                        .to_string(),
                    );
                } else if !was_simple && self.ui_simple {
                    self.set_status(
                        super::super::super::theme::StatusLevel::Info,
                        self.t(
                            "已切回简约模式",
                            "Switched to Guided Simple Operator Mode",
                        )
                        .to_string(),
                    );
                }
            }
            // Full console keeps log toggle inline; guided simple folds it under More (#188/#218).
            // v3 #294: one optional notes fold after full-mode controls (mode + log).
            if !self.ui_simple {
                ui.add_space(4.0);
                let log_label = self.t("日志侧栏", "Event Log Side Panel Option");
                if ui
                    .checkbox(&mut self.show_log_panel, log_label)
                    // v3 #546: log tip matches chrome L closes (no mode-map wall).
                    .on_hover_text(self.t(
                        "日志侧栏 · L 关闭 · 日志上限 简约120/完整400 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · Findings 可释放证据内存 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 紧凑布局降低绘制负荷",
                        "Event Log Panel · L Closes · Log Cap Simple120/Full400 · ~4FPS Scan · ~500ms Active · ~3s Idle · Free Evidence Memory on Findings · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Compact Layout Lowers Draw Load",
                    ))
                    .changed()
                {
                    self.persist_gui_prefs();
                }
            }

            if self.ui_simple {
                // v3 #505: cold simple shows only Guided simple checkbox (no jump/log/density More).
                if !cold_simple {
                ui.add_space(4.0);
                // v3 #546: Options fold (not dual bare More vs More settings).
                let more_app = self.t(
                    "选项",
                    "Operator Options Heading",
                );
                egui::CollapsingHeader::new(more_app)
                .default_open(false)
                .show(ui, |ui| {
                    let jump_label = self.t(
                        "扫完跳转 ②",
                        "Jump to ② Findings After Scan Option",
                    );
                    if ui
                        .checkbox(&mut self.post_scan_jump_findings, jump_label)
                        .on_hover_text(self.t(
                            "仍有待处置时跳到 ② 发现提示",
                            "Jump to ② Findings When Open Items Remain Hint",
                        ))
                        .changed()
                    {
                        self.persist_gui_prefs();
                    }
                    ui.add_space(4.0);
                    let log_label = self.t("日志侧栏", "Event Log Side Panel Option");
                    if ui
                        .checkbox(&mut self.show_log_panel, log_label)
                        // v3 #528: log tip on checkbox hover (no Tips fold wall).
                        .on_hover_text(self.t(
                            "日志侧栏 · L 关闭 · 日志上限 简约120/完整400 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · Findings 可释放证据内存 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 紧凑布局降低绘制负荷",
                            "Event Log Panel · L Closes · Log Cap Simple120/Full400 · ~4FPS Scan · ~500ms Active · ~3s Idle · Free Evidence Memory on Findings · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Compact Layout Lowers Draw Load",
                        ))
                        .changed()
                    {
                        self.persist_gui_prefs();
                    }
                    ui.add_space(4.0);
                    let compact_label = self.t(
                        "紧凑布局",
                        "Compact Operator UI Layout Option",
                    );
                    ui.checkbox(&mut self.ui_compact, compact_label)
                        .on_hover_text(self.t(
                            "紧凑布局降低绘制负荷 · 日志上限 简约120/完整400 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · Findings 可释放证据内存 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 可选",
                            "Compact Layout Lowers Draw Load · Log Cap Simple120/Full400 · ~4FPS Scan · ~500ms Active · ~3s Idle · Free Evidence Memory on Findings · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Optional",
                        ));
                    ui.add_space(4.0);
                    let zoom_label = self.t(
                        "大窗缩放",
                        "Scale Large Operator UI Windows Option",
                    );
                    ui.checkbox(&mut self.design_zoom_enabled, zoom_label);
                    // v3 #528: Log checkbox hover owns appearance education (no Tips fold).
                });
                }
            } else {
                // v3 #546: Layout fold (density/zoom) — distinct from More settings.
                ui.add_space(4.0);
                egui::CollapsingHeader::new(self.t(
                    "界面布局",
                    "UI Layout Settings Panel",
                ))
                .default_open(false)
                .show(ui, |ui| {
                    let compact_label = self.t(
                        "紧凑布局",
                        "Compact Operator UI Layout Option",
                    );
                    ui.checkbox(&mut self.ui_compact, compact_label)
                        // v3 #528: density tip on checkbox hover (no Tips fold wall).
                        .on_hover_text(self.t(
                            "紧凑布局降低绘制负荷 · 日志上限 简约120/完整400 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s 刷新 · Findings 可释放证据内存 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 可选",
                            "Compact Layout Lowers Draw Load · Log Cap Simple120/Full400 · ~4FPS Scan · ~500ms Active · ~3s Idle Repaint · Free Evidence Memory on Findings · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · Optional",
                        ));
                    ui.add_space(4.0);
                    let zoom_label = self.t(
                        "大窗缩放",
                        "Scale Large Operator UI Windows Option",
                    );
                    ui.checkbox(&mut self.design_zoom_enabled, zoom_label);
                    // v3 #528: compact hover owns density education (no Tips fold).
                });
            }

            if !self.ui_simple {
                // v3 #231: F1/welcome recovery under ··· (Appearance card stays about mode toggles).
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui
                            .button(self.t("F1 帮助", "F1 Path Help Panel"))
                            .clicked()
                        {
                            self.open_shortcuts_help();
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("显示欢迎", "Show Welcome Wizard Panel Option"))
                            .on_hover_text(self.t(
                                "再显示欢迎",
                                "Show Welcome Wizard Again Action",
                            ))
                            .clicked()
                        {
                            self.reopen_welcome_wizard();
                            ui.close_menu();
                        }
                        ui.separator();
                        // v3 #584: Settings CLI hint readable (not CLI: gui cipher).
                        ui.label(
                            egui::RichText::new(self.t(
                                "命令行 · GUI",
                                "CLI · GUI Label",
                            ))
                            .small()
                            .color(colors::TEXT_MUTED),
                        );
                    })
                    .response
                    .on_hover_text(self.t("快捷键", "Keyboard Shortcut Help Map Panel"));
                });
            }
            });

            // v3 #505: cold simple Settings is only daily path + language + appearance
            // (Safety/profile/API/monitor appear after first work unlocks the path).
            if !cold_simple {
            ui.add_space(8.0);
            // v3 #546: More settings (Safety/API/monitor) — distinct from Layout/Options.
            let more_label = self.t("更多设置", "More Advanced Operator Settings Panel");
            egui::CollapsingHeader::new(more_label)
                .default_open(false)
                .show(ui, |ui| {
                    // v3 #261/#267: Safety/profile/API/monitor cards first; section map after.
                    self.show_settings_safety_card(ui);
                    ui.add_space(8.0);
                    self.show_settings_profile_card(ui);
                    ui.add_space(8.0);
                    self.show_settings_local_api_card(ui);
                    ui.add_space(8.0);
                    self.show_settings_monitor_card(ui);
                    // v3 #528: card titles own More map (no trailing Tips fold).
                });
            }
        }
}
