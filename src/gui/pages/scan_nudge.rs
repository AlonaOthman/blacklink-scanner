//! Post-scan next-step banner (guided simple progressive disclosure).
//! v3 #239: banner is foldable so Scan page can calm after the primary CTA is clear.
use eframe::egui;

use super::super::{App, Language, WorkspacePage};

impl App {
    pub(in super::super) fn show_post_scan_nudge(
        &mut self,
        ui: &mut egui::Ui,
        report: &crate::model::ScanReport,
    ) {
        let open_n = report.open_finding_count();
        let total_n = report.suspicious_domains.len();
        let clean = total_n == 0;

        let title = if self.ui_simple {
            // v3 #536: post-scan title is readable (· not arrow wall).
            if clean {
                self.t("① 完成 · ② 路径", "① Done · ② Findings Path")
            } else if open_n > 0 {
                self.t("① 完成 · ② 路径", "① Done · ② Findings Path")
            } else {
                self.t("① 完成 · ③ 路径", "① Done · ③ Export Path")
            }
        } else {
            // v3 #538: full post-scan title matches simple next-step language.
            if clean || open_n == 0 {
                self.t("① 完成 · ③ 路径", "① Done · ③ Export Path")
            } else {
                self.t("① 完成 · ② 路径", "① Done · ② Findings Path")
            }
        };
        // v3 #239: keep default open for the next-step CTA; allow fold when reviewing inputs.
        egui::CollapsingHeader::new(title)
            .default_open(true)
            .show(ui, |ui| {
            // v3 #201/#212/#271: one strong primary CTA first; status copy after.
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if self.ui_simple {
                    // v3 #536: one strong primary CTA; hover owns next-step map.
                    if clean {
                        if ui
                            .button(
                                egui::RichText::new(
                                    self.t("② 发现", "② Findings"),
                                )
                                .strong()
                                .size(15.0),
                            )
                            .on_hover_text(self.t(
                                "查看结果 · 然后 ③",
                                "Review · Then ③",
                            ))
                            .clicked()
                        {
                            self.post_scan_nudge = false;
                            self.page = WorkspacePage::Findings;
                        }
                    } else if open_n > 0 {
                        if ui
                            .button(
                                egui::RichText::new(
                                    self.t("② 发现", "② Findings"),
                                )
                                .strong()
                                .size(15.0),
                            )
                            .on_hover_text(self.t(
                                "待处置筛选 · F/B/S 发现分诊",
                                "Open Items Filter · F/B/S Finding Triage Path",
                            ))
                            .clicked()
                        {
                            self.post_scan_nudge = false;
                            self.finding_status_filter =
                                Some(crate::model::FindingStatus::Open);
                            self.page = WorkspacePage::Findings;
                        }
                    } else {
                        if ui
                            .button(
                                egui::RichText::new(
                                    self.t("③ SARIF", "③ SARIF"),
                                )
                                .strong()
                                .size(15.0),
                            )
                            .on_hover_text(self.t(
                                "导出 SARIF · 然后 ①",
                                "Export SARIF · Then ①",
                            ))
                            .clicked()
                        {
                            if let Some(id) = self.active_case_id.clone() {
                                self.export_case_sarif(&id);
                            } else {
                                self.export_sarif();
                            }
                        }
                    }
                    // v3 #212/#220: secondary + dismiss via ··· (not full-width More).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if clean || open_n > 0 {
                                if ui.button(self.t("③ SARIF", "③ SARIF")).clicked() {
                                    if let Some(id) = self.active_case_id.clone() {
                                        self.export_case_sarif(&id);
                                    } else {
                                        self.export_sarif();
                                    }
                                    ui.close_menu();
                                }
                            } else if ui
                                .button(self.t("② 发现", "② Findings"))
                                .clicked()
                            {
                                self.post_scan_nudge = false;
                                self.page = WorkspacePage::Findings;
                                ui.close_menu();
                            }
                            if ui.button(self.t("关闭提示", "Dismiss Post-Scan Nudge Panel")).clicked() {
                                self.post_scan_nudge = false;
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #568: post-scan secondary map.
                        .on_hover_text(self.t("③ · 关闭提示", "③ Export · Dismiss Post-Scan Nudge Action"));
                    });
                } else {
                    // v3 #536: full console one strong next step; hover owns map.
                    if !clean && open_n > 0 {
                        if ui
                            .button(
                                egui::RichText::new(
                                    self.t("② 发现", "② Findings"),
                                )
                                .strong(),
                            )
                            .on_hover_text(self.t(
                                "待处置筛选 · F/B/S 发现分诊",
                                "Open Items Filter · F/B/S Finding Triage Path",
                            ))
                            .clicked()
                        {
                            self.post_scan_nudge = false;
                            self.finding_status_filter =
                                Some(crate::model::FindingStatus::Open);
                            self.page = WorkspacePage::Findings;
                        }
                    } else if ui
                        .button(
                            egui::RichText::new(self.t("导出 SARIF", "Export SARIF Findings Report Action")).strong(),
                        )
                        .on_hover_text(self.t(
                            "导出 SARIF · 然后 ①",
                            "Export SARIF · Then ①",
                        ))
                        .clicked()
                    {
                        if let Some(id) = self.active_case_id.clone() {
                            self.export_case_sarif(&id);
                        } else {
                            self.export_sarif();
                        }
                    }
                    ui.menu_button("···", |ui| {
                        if !clean && open_n > 0 {
                            if ui.button(self.t("导出 SARIF", "Export SARIF Findings Report Action")).clicked() {
                                if let Some(id) = self.active_case_id.clone() {
                                    self.export_case_sarif(&id);
                                } else {
                                    self.export_sarif();
                                }
                                ui.close_menu();
                            }
                        } else if !clean {
                            if ui.button(self.t("② 发现", "② Findings")).clicked() {
                                self.post_scan_nudge = false;
                                self.page = WorkspacePage::Findings;
                                ui.close_menu();
                            }
                        }
                        if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                            if let Some(id) = self.active_case_id.clone() {
                                self.export_case_html(&id);
                            } else {
                                self.export_html();
                            }
                            ui.close_menu();
                        }
                        if ui.button(self.t("关闭提示", "Dismiss Post-Scan Nudge Panel")).clicked() {
                            self.post_scan_nudge = false;
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: full post-scan secondary map.
                    .on_hover_text(self.t("② · 关闭提示", "② Findings · Dismiss Post-Scan Nudge Action"));
                }
            });

            // v3 #271/#278/#379/#381: open chrome primary; quieter status line.
            ui.add_space(4.0);
            // v3 #402: status under CTA stays short but readable (counts + next step).
            let status_line = if clean {
                self.t("干净 · 可导出状态", "Clean Findings · Ready for ③ Export Status").to_string()
            } else {
                match self.language {
                    Language::Zh => {
                        if self.ui_simple {
                            if open_n > 0 {
                                format!("发现 {} · 待分诊 {} · 下一步 ② 发现路径", total_n, open_n)
                            } else {
                                format!("发现 {} · 分诊完成 · 下一步 ③ 导出路径", total_n)
                            }
                        } else {
                            format!("发现 {} / 待处置 {} · ② 发现 · ③ 导出路径", total_n, open_n)
                        }
                    }
                    // v3 #600: post-scan status Open capital (not bare open cipher).
                    Language::En => {
                        if self.ui_simple {
                            if open_n > 0 {
                                format!("Findings Items {} · Open Items {} · Next ② Findings Path", total_n, open_n)
                            } else {
                                format!("Findings Items {} · Finding Triage Complete Status · Next ③ Export Path", total_n)
                            }
                        } else {
                            format!("Findings Items {} / Open Items {} · ② Findings · ③ Export Path", total_n, open_n)
                        }
                    }
                }
            };
                        // v3 #304: short next-step tip after primary CTA (no nested fold).
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(status_line)
                    .small()
                    .color(super::super::super::theme::colors::TEXT_MUTED),
            );
            // v3 #503: simple post-scan keeps one CTA + status line (no nested tip fold).
        });
        ui.add_space(6.0);
    }
}
