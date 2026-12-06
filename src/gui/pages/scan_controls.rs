//! Scan secondary controls: readiness pills, packs, depth, advanced fold.
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::App;

impl App {
    /// Guided simple: keep optional knobs calm (profile already above).
    /// Depth only + optional IR pack; full console under nested expert fold.
    pub(in super::super) fn show_scan_secondary_controls_simple(&mut self, ui: &mut egui::Ui) {
        // v3 #555: readable depth chips (not cryptic 快/标/深 · Std).
        ui.horizontal_wrapped(|ui| {
            ui.label(self.t("扫描深度", "Scan Depth Setting Label"));
            let quick = self.t("快速扫描", "Quick Scan Depth Profile Option");
            let standard = self.t("标准扫描", "Standard Scan Depth Profile Option");
            let deep = self.t("深度扫描", "Deep Scan Depth Profile Option");
            let _ = ui
                .selectable_value(&mut self.depth, 2, quick)
                .on_hover_text(self.t("浅 · 更快提示", "Shallow Scan Depth · Faster Hint"));
            let _ = ui
                .selectable_value(&mut self.depth, 5, standard)
                .on_hover_text(self.t("默认日常", "Default Daily Scan Profile Option"));
            let _ = ui
                .selectable_value(&mut self.depth, 10, deep)
                .on_hover_text(self.t("更深 · 更慢提示", "Deeper Scan Depth · Slower Hint"));
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            // v3 #229: Load IR is the only pack action on simple more-options strip.
            if ui
                .button(
                    // v3 #513: shorter IR load residual.
                    egui::RichText::new(self.t("加载 IR 包", "Load IR Baseline Detection Pack Action")).strong(),
                )
                .on_hover_text(self.t(
                    "常用 IR 规则包提示",
                    "Common IR Detection Packs Hint",
                ))
                .clicked()
            {
                self.apply_pack_scenario(super::pack_catalog::PackScenario::IrBaseline);
            }
            let extract_on = !self.extract_pack_paths.trim().is_empty();
            let heur_on = !self.heuristic_pack_paths.trim().is_empty();
            if extract_on || heur_on {
                ui.label(
                    // v3 #603: packs loaded readable (not Packs on cipher).
                    egui::RichText::new(self.t("规则包已载状态", "Detection Packs Loaded Status"))
                        .small()
                        .color(colors::SUCCESS),
                );
            } else {
                ui.label(
                    egui::RichText::new(self.t("内置规则包状态", "Built-in Detection Packs Status"))
                        .small()
                        .color(colors::TEXT_MUTED),
                );
            }
        });
        // v3 #507: depth chips + Load IR are self-explanatory; no nested Scan tips.
        ui.add_space(6.0);
        // v3 #555: Expert options fold (not bare More; parity #549 labels).
        egui::CollapsingHeader::new(self.t(
            "专家选项",
            "Expert Options Panel",
        ))
        .default_open(false)
        .show(ui, |ui| {
            self.show_scan_secondary_controls(ui);
        });
    }

    pub(in super::super) fn show_scan_secondary_controls(&mut self, ui: &mut egui::Ui) {
            // Detection-as-Data readiness under Expert (not daily chrome).
            // v3 #556: always start closed (simple+full) — expand when needed; no incomplete wall.
            // v3 #513: quieter detection fold residual.
            egui::CollapsingHeader::new(self.t(
                "检测就绪状态",
                "Scan Detection Status",
            ))
            .default_open(false)
            .show(ui, |ui| {
                    let extract_on = !self.extract_pack_paths.trim().is_empty();
                    let heur_on = !self.heuristic_pack_paths.trim().is_empty();
                    let auth_on = self.authorization_acknowledged;
                    ui.horizontal_wrapped(|ui| {
                        widgets::status_pill(
                            ui,
                            if auth_on {
                                // v3 #589: auth chip full word (parity monitor #588).
                                self.t("已授权状态", "Scan Session Authorized Status")
                            } else {
                                // v3 #513: shorter residual pill.
                                self.t("未授权状态", "Scan Session Not Authorized Status")
                            },
                            if auth_on {
                                colors::SUCCESS
                            } else {
                                colors::WARNING
                            },
                        );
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
                        if let Some(sc) = self.active_pack_scenario() {
                            widgets::status_pill(
                                ui,
                                &format!(
                                    "{}: {}",
                                    self.t("场景包", "Active Detection Scenario Pack Option"),
                                    self.pack_scenario_label(sc)
                                ),
                                colors::ACCENT,
                            );
                        }
                    });
                    ui.add_space(4.0);
                    self.show_pack_catalog_picker(ui, true, false);
                    // v3 #529: pack_catalog ··· hover owns tip (no peer Tips fold).
            });

            ui.add_space(6.0);
            // v3 #558: secondary knobs own hover tips (no peer ! help wall).
            ui.horizontal(|ui| {
                ui.label(self.t("扫描深度:", "Scan Session Depth Setting Label:"))
                    .on_hover_text(self.t("深度越高越慢提示", "Higher Scan Depth Is Slower Hint"));
                let quick_label = self.t("快速扫描", "Quick Scan Depth Profile Option");
                let standard_label = self.t("标准扫描", "Standard Scan Depth Profile Option");
                let deep_label = self.t("深度扫描", "Deep Scan Depth Profile Option");
                let _ = ui
                    .selectable_value(&mut self.depth, 2, quick_label)
                    .on_hover_text(self.t("浅 · 更快提示", "Shallow Scan Depth · Faster Hint"));
                let _ = ui
                    .selectable_value(&mut self.depth, 5, standard_label)
                    .on_hover_text(self.t("默认日常", "Default Daily Scan Profile Option"));
                let _ = ui
                    .selectable_value(&mut self.depth, 10, deep_label)
                    .on_hover_text(self.t("更深 · 更慢提示", "Deeper Scan Depth · Slower Hint"));
                ui.separator();
                ui.label(self.t("去重窗口:", "URL Dedupe Window Label:"))
                    .on_hover_text(self.t(
                        "合并相似 URL 参数提示",
                        "Collapse Similar URL Queries Hint",
                    ));
                let smart_label = self.t("智能去重", "Smart URL Dedupe Mode Option");
                let path_label = self.t("路径去重", "Path URL Dedupe Mode Option");
                let full_label = self.t("完整路径", "Full URL Dedupe Mode Option");
                let _ = ui
                    .selectable_value(&mut self.query_policy, "smart".to_string(), smart_label)
                    .on_hover_text(self.t("智能合并查询参数", "Smart Query Collapse Mode Option"));
                let _ = ui
                    .selectable_value(&mut self.query_policy, "path".to_string(), path_label)
                    .on_hover_text(self.t("按路径去重", "Dedupe by Path Mode Option"));
                let _ = ui
                    .selectable_value(&mut self.query_policy, "full".to_string(), full_label)
                    .on_hover_text(self.t("完整 URL 不去重参数", "Full URL · No Query Collapse Dedupe Mode Option"));
                ui.separator();
                ui.label(self.t("最大页数:", "Max Scan Session Pages Label:"))
                    .on_hover_text(self.t("本次页面预算", "Page Budget for Scan Session Limit"));
                ui.add(egui::DragValue::new(&mut self.max_pages).range(100..=200000))
                    .on_hover_text(self.t("本次页面预算", "Page Budget for Scan Session Limit"));
            });
            ui.horizontal(|ui| {
                ui.label(self.t("并发线程:", "Scan Session Worker Threads Label:"))
                    .on_hover_text(self.t(
                        "更高并发 · 目标负荷增提示",
                        "More Scan Workers · Heavier Load Hint",
                    ));
                ui.add(egui::DragValue::new(&mut self.concurrency).range(1..=100))
                    .on_hover_text(self.t(
                        "更高并发 · 目标负荷增提示",
                        "More Scan Workers · Heavier Load Hint",
                    ));
                ui.label(self.t("请求超时(秒):", "Scan Request Timeout (s) Label:"))
                    .on_hover_text(self.t("请求超时秒数", "Scan Request Timeout Seconds Label"));
                ui.add(egui::DragValue::new(&mut self.timeout).range(1..=60))
                    .on_hover_text(self.t("请求超时秒数", "Scan Request Timeout Seconds Label"));
                ui.label(self.t("秒", "Timeout Seconds Unit Label"));
                ui.label(self.t("失败重试次数:", "Failed Scan Fetch Retry Count Label:"))
                    .on_hover_text(self.t("失败请求重试", "Retry Failed Scan Fetches Option"));
                ui.add(egui::DragValue::new(&mut self.retries).range(0..=10))
                    .on_hover_text(self.t("失败请求重试", "Retry Failed Scan Fetches Option"));
                ui.label(self.t("请求间隔(ms):", "Scan Request Delay Milliseconds Label:"))
                    .on_hover_text(self.t("请求间隔（ms）", "Delay Between Scan Requests (ms) Label"));
                ui.add(egui::DragValue::new(&mut self.request_delay_ms).range(0..=10000))
                    .on_hover_text(self.t("请求间隔（ms）", "Delay Between Scan Requests (ms) Label"));
                ui.label(self.t("ms", "Delay ms Unit Label"));
                let resume_label = self.t("继续爬取", "Resume Prior Scan Crawl Session Action");
                ui.checkbox(&mut self.resume_scan, resume_label)
                    .on_hover_text(self.t(
                        "从上次页面爬取继续",
                        "Resume Prior Page Crawl Session",
                    ));
                ui.separator();
                let advanced_label = if self.advanced_settings_expanded {
                    self.t("收起高级", "Collapse Advanced Scan Settings Panel")
                } else {
                    self.t("展开高级", "Expand Advanced Scan Settings Panel")
                };
                // v3 #231: advanced toggle is recovery chrome (small), not a peer primary.
                if ui
                    .small_button(advanced_label)
                    // v3 #526: advanced tip on hover (no Tips fold wall).
                    .on_hover_text(self.t(
                        "高级选项（可选）提示",
                        "Advanced Options (Optional) Hint",
                    ))
                    .clicked()
                {
                    self.advanced_settings_expanded = !self.advanced_settings_expanded;
                    self.help_window_open = false;
                }
                // v3 #526: Expand advanced hover owns tip (no Tips fold).
            });
            if self.advanced_settings_expanded {
                self.show_scan_advanced_settings(ui);
            }

    }
}
