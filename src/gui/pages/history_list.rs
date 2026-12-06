//! History case library: KPI strip + case list rows (file-size hygiene).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::App;

impl App {
    /// KPI + monitor filters + case list. Returns (open_id, delete_id, edit_note_id).
    /// If monitor filters short-circuit navigation, returns early with all None after side effects.
    pub(in super::super) fn show_history_kpi_and_list(
        &mut self,
        ui: &mut egui::Ui,
    ) -> (Option<String>, Option<String>, Option<String>, bool) {
        let open_sum: usize = self.case_summaries.iter().map(|s| s.open_findings).sum();
        let total_sum: usize = self.case_summaries.iter().map(|s| s.total_findings).sum();
        let mon_sum: usize = self
            .case_summaries
            .iter()
            .filter(|s| crate::case_store::is_monitor_case_note(s.note.as_deref()))
            .count();
        ui.horizontal(|ui| {
            widgets::kpi_tile(
                ui,
                self.t("案件总数", "Total History Cases Count"),
                &self.case_summaries.len().to_string(),
                colors::INFO,
            );
            // Simple: hide zero Open total (noise before triage work).
            if !self.ui_simple || open_sum > 0 {
                widgets::kpi_tile(
                    ui,
                    self.t("待处置", "Open Items Count"),
                    &open_sum.to_string(),
                    if open_sum > 0 {
                        colors::SEV_HIGH
                    } else {
                        colors::SUCCESS
                    },
                );
            }
            if !self.ui_simple {
                widgets::kpi_tile(
                    ui,
                    self.t("监控任务", "Monitor Jobs Count"),
                    &mon_sum.to_string(),
                    if mon_sum > 0 {
                        colors::INFO
                    } else {
                        colors::TEXT_MUTED
                    },
                );
                widgets::kpi_tile(
                    ui,
                    self.t("发现总数", "Total History Findings Count"),
                    &total_sum.to_string(),
                    colors::TEXT_MUTED,
                );
            }
        });
        ui.add_space(4.0);
        if self.ui_simple {
            // Header already maps Open → ②; only show monitor fold when relevant.
            if mon_sum > 0 {
                // v3 #222: monitor filter via ··· (not a full-width fold above the list).
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        let _ = self.show_history_monitor_filters(ui, mon_sum);
                    })
                    .response
                    .on_hover_text(self.t("案件筛选", "Case Monitor Filter Panel"));
                });
            }
        } else if self.show_history_monitor_filters(ui, mon_sum) {
            return (None, None, None, true);
        }
        ui.add_space(8.0);

        let mut open_id: Option<String> = None;
        let mut delete_id: Option<String> = None;
        let mut edit_note_id: Option<String> = None;
        // Clone list so fold / button handlers can mutably use self (borrow checker).
        let case_summaries: Vec<_> = if self.history_monitor_origin_only {
            self.case_summaries
                .iter()
                .filter(|s| crate::case_store::is_monitor_case_note(s.note.as_deref()))
                .cloned()
                .collect()
        } else {
            self.case_summaries.clone()
        };

        // v3 #237: case list is the primary History surface (default open).
        // v3 #513: shorter case list title residual (count carries meaning).
        let list_title = if self.ui_simple {
            format!(
                "{} ({})",
                self.t("案件列表", "History Case List Panel"),
                case_summaries.len()
            )
        } else {
            format!(
                "{} ({})",
                self.t("案件列表", "History Case List Panel"),
                case_summaries.len()
            )
        };
        egui::CollapsingHeader::new(list_title)
            .default_open(true)
            .show(ui, |ui| {
                // v3 #257/#266: Open rows first; list education after scroll (full console).
                egui::ScrollArea::vertical()
                    .max_height(280.0)
                    .show(ui, |ui| {
                        for summary in &case_summaries {
                            let active =
                                self.active_case_id.as_deref() == Some(summary.id.as_str());
                            let stroke = if active {
                                egui::Stroke::new(1.5_f32, colors::ACCENT)
                            } else {
                                egui::Stroke::new(1.0_f32, colors::BORDER)
                            };
                            egui::Frame::group(ui.style())
                                .fill(if active {
                                    colors::BG_HOVER
                                } else {
                                    colors::BG_ELEVATED
                                })
                                .stroke(stroke)
                                .rounding(egui::Rounding::same(4.0_f32))
                                .inner_margin(egui::Margin::symmetric(8.0_f32, 6.0_f32))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        // v3 #555: human severity label (not raw enum Debug).
                                        widgets::status_pill(
                                            ui,
                                            self.severity_display_name(&summary.overall_severity),
                                            widgets::severity_color(&summary.overall_severity),
                                        );
                                        ui.label(
                                            egui::RichText::new(&summary.id)
                                                .strong()
                                                .color(colors::TEXT),
                                        );
                                        if active {
                                            widgets::status_pill(
                                                ui,
                                                self.t("当前案件", "Active Case Label"),
                                                colors::ACCENT,
                                            );
                                        }
                                        if !self.ui_simple && summary.open_findings > 0 {
                                            widgets::status_pill(
                                                ui,
                                                &format!(
                                                    "{} {}",
                                                    summary.open_findings,
                                                    self.t("待处置", "Open Items Count")
                                                ),
                                                colors::SEV_HIGH,
                                            );
                                        }
                                        if crate::case_store::is_monitor_case_note(
                                            summary.note.as_deref(),
                                        ) {
                                            let mon_id = crate::case_store::monitor_job_id_from_note(
                                                summary.note.as_deref(),
                                            )
                                            .unwrap_or("monitor");
                                            let tip = format!(
                                                "{}: {}",
                                                self.t("监控任务状态", "Monitor Job Link Status"),
                                                mon_id
                                            );
                                            widgets::status_pill_with_hover(
                                                ui,
                                                self.t("监控任务状态", "Monitor Job Link Status"),
                                                colors::INFO,
                                                Some(tip.as_str()),
                                            );
                                        }
                                    });
                                    ui.label(
                                        egui::RichText::new(widgets::truncate_middle(
                                            &summary.target,
                                            64,
                                        ))
                                        .color(colors::TEXT_MUTED),
                                    );
                                    if self.ui_simple {
                                        // v3 #198: only show open meta when work remains.
                                        if summary.open_findings > 0 {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} {}/{} · {:.0}s",
                                                    self.t("待处置", "Open Items Count"),
                                                    summary.open_findings,
                                                    summary.total_findings,
                                                    summary.duration_secs
                                                ))
                                                .small()
                                                .color(colors::TEXT_FAINT),
                                            );
                                        } else {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} · {:.0}s",
                                                    self.t("待处置 0 状态", "No Open Findings Items Yet Status"),
                                                    summary.duration_secs
                                                ))
                                                .small()
                                                .color(colors::TEXT_FAINT),
                                            );
                                        }
                                    } else {
                                        // v3 #576: full History row readable (not o/p cipher).
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {}/{} · {:.1}s · {} {}",
                                                self.t("待处置", "Open Items Count"),
                                                summary.open_findings,
                                                summary.total_findings,
                                                summary.duration_secs,
                                                // v3 #592: missing profile daily language (not bare -).
                                                self.t("扫描配置", "Case Scan Profile Settings Panel"),
                                                summary.profile.as_deref().unwrap_or_else(|| self.t("无", "N/A Status"))
                                            ))
                                            .small()
                                            .color(colors::TEXT_FAINT),
                                        );
                                    }
                                    if !self.ui_simple {
                                        if let Some(note) = &summary.note {
                                            if !note.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}: {}",
                                                        self.t("案件备注", "Active History Case Notes Panel"),
                                                        note
                                                    ))
                                                    .small()
                                                    .color(colors::TEXT_MUTED),
                                                );
                                            }
                                        }
                                    }
                                    ui.horizontal(|ui| {
                                        // v3 #543: row Open names phase (② triage vs ③ export).
                                        let open_label = if summary.open_findings > 0 {
                                            self.t("② 打开", "② Open Findings Path")
                                        } else {
                                            self.t("③ 打开案件", "③ Open Case Export Path")
                                        };
                                        if ui
                                            .button(
                                                if summary.open_findings > 0 {
                                                    egui::RichText::new(open_label)
                                                        .strong()
                                                        .size(15.0)
                                                } else {
                                                    egui::RichText::new(open_label)
                                                },
                                            )
                                            .on_hover_text(if summary.open_findings > 0 {
                                                self.t(
                                                    "打开 · F/B/S 发现分诊",
                                                    "Open Items · F/B/S Finding Triage Path",
                                                )
                                            } else {
                                                self.t(
                                                    "打开 · ③ SARIF",
                                                    "Open · ③ Export SARIF",
                                                )
                                            })
                                            .clicked()
                                        {
                                            open_id = Some(summary.id.clone());
                                        }
                                        // v3 #232: Open stays sole row primary; note/compare/delete under ··· (simple+full).
                                        ui.menu_button("···", |ui| {
                                            if !self.ui_simple {
                                                if ui
                                                    .button(self.t("编辑备注", "Edit History Case Notes Action"))
                                                    .clicked()
                                                {
                                                    edit_note_id = Some(summary.id.clone());
                                                    ui.close_menu();
                                                }
                                                if ui
                                                    .button(self.t("设为左案", "Set Left History Case Compare Action"))
                                                    .clicked()
                                                {
                                                    self.compare_left_id = summary.id.clone();
                                                    ui.close_menu();
                                                }
                                                if ui
                                                    .button(self.t("设为右案", "Set Right History Case Compare Action"))
                                                    .clicked()
                                                {
                                                    self.compare_right_id = summary.id.clone();
                                                    ui.close_menu();
                                                }
                                                ui.separator();
                                            }
                                            if ui.button(self.t("删除案件", "Delete History Case Action")).clicked() {
                                                delete_id = Some(summary.id.clone());
                                                ui.close_menu();
                                            }
                                        })
                                        .response
                                        // v3 #568: case-row secondary.
                                        .on_hover_text(self.t("备注 · 删除案件", "Note · Delete History Case Menu"));
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
                // v3 #529: Open hover owns list education (no Tips fold).
            });

        (open_id, delete_id, edit_note_id, false)
    }
}
