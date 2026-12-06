//! History active-case handoff panel (③ export path; file-size hygiene).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::{App, WorkspacePage};
use crate::case_store::CaseStore;

impl App {
    /// Active case ③ handoff / notes, or import card when none active.
    /// May set `open_id` via returned Option when user chooses Open Findings.
    pub(in super::super) fn show_history_active_or_import(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Option<String> {
        let mut open_id: Option<String> = None;
        if let Some(case_id) = self.active_case_id.clone() {
            ui.add_space(8.0);
            // v3 #237: handoff stays primary when a case is active (default open).
            // v3 #405: handoff fold names ③ export purpose.
            // v3 #513: quieter handoff fold title residual.
            let handoff_title = if self.ui_simple {
                self.t("③ 交接", "③ Export Handoff Path")
            } else {
                self.t("③ 交接", "③ Export Handoff Path")
            };
            egui::CollapsingHeader::new(handoff_title)
                .default_open(true)
                .show(ui, |ui| {
                    // v3 #237/#274: handoff actions first; case id muted after (less wall before ③).
                    if self.ui_simple {
                        let exported = self.post_export_handoff && self.last_export_path.is_some();
                        let export_failed = !exported && self.last_export_error.is_some();
                        if exported {
                            // v3 #195/#198/#215: shared calm ③ success; ② under More.
                            if let Some(path) = self.last_export_path.clone() {
                                self.show_simple_export_success_actions(ui, &path);
                            }
                            // v3 #215/#219: ② recovery beside success — ··· not a second full-width More.
                            ui.horizontal(|ui| {
                                ui.menu_button("···", |ui| {
                                    if ui
                                        .button(self.t("② 发现", "② Findings"))
                                        .clicked()
                                    {
                                        open_id = Some(case_id.clone());
                                        ui.close_menu();
                                    }
                                })
                                .response
                                // v3 #568: simple handoff recovery.
                                .on_hover_text(self.t("② 发现", "② Findings Path"));
                            });
                        } else if export_failed {
                            // v3 #209/#273: only ③ retry primary first; error detail muted after.
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .button(
                                        egui::RichText::new(
                                            self.t("③ 重试导出", "③ Retry Export Path"),
                                        )
                                        .strong()
                                        .size(15.0),
                                    )
                                    // v3 #525: recovery tip on hover (no helper wall).
                                    .on_hover_text(self.t(
                                        "检查 reports/ 可写 · 重试 ③ 提示",
                                        "Reports Writable · Retry ③ Export Hint",
                                    ))
                                    .clicked()
                                {
                                    self.export_case_sarif(&case_id);
                                }
                            });
                            if let Some(err) = self.last_export_error.clone() {
                                let short = if err.chars().count() > 120 {
                                    format!("{}…", err.chars().take(120).collect::<String>())
                                } else {
                                    err
                                };
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(short)
                                        .small()
                                        .color(colors::ERROR),
                                );
                            }
                            // v3 #209/#221: recovery via ···.
                            ui.horizontal(|ui| {
                                ui.menu_button("···", |ui| {
                                    if ui.button(self.t("② 发现", "② Findings")).clicked() {
                                        open_id = Some(case_id.clone());
                                        ui.close_menu();
                                    }
                                    if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                                        self.page = WorkspacePage::Scan;
                                        ui.close_menu();
                                    }
                                })
                                .response
                                // v3 #568: handoff recovery after export fail.
                                .on_hover_text(self.t("① 扫描 · ② 发现", "① Scan · ② Findings Path"));
                            });
                        } else {
                            // v3 #198: relevance-gated next step (like Settings #197).
                            let open_n = self
                                .report
                                .as_ref()
                                .map(|r| r.open_finding_count())
                                .or_else(|| {
                                    self.case_summaries
                                        .iter()
                                        .find(|s| s.id == case_id)
                                        .map(|s| s.open_findings)
                                })
                                .unwrap_or(0);
                            // v3 #209: one strong handoff CTA; alternate under More.
                            ui.horizontal_wrapped(|ui| {
                                if open_n > 0 {
                                    if ui
                                        .button(
                                            egui::RichText::new(
                                                self.t("② 发现", "② Findings"),
                                            )
                                            .strong()
                                            .size(15.0),
                                        )
                                        // v3 #525: next-step tip on hover (no Tips fold wall).
                                        .on_hover_text(self.t(
                                            "待处置 · F/B/S 发现分诊",
                                            "Open Items · F/B/S Finding Triage Path",
                                        ))
                                        .clicked()
                                    {
                                        open_id = Some(case_id.clone());
                                    }
                                } else if ui
                                    .button(
                                        egui::RichText::new(
                                            self.t("③ SARIF", "③ SARIF"),
                                        )
                                        .strong()
                                        .size(15.0),
                                    )
                                    // v3 #525: next-step tip on hover (no Tips fold wall).
                                    .on_hover_text(self.t(
                                        "0 待处置状态 · 可 ③ 路径",
                                        "0 Open Findings · Ready for ③ Export Status",
                                    ))
                                    .clicked()
                                {
                                    self.export_case_sarif(&case_id);
                                }
                            });
                            // v3 #209/#221: alternate handoff via ···.
                            ui.horizontal(|ui| {
                                ui.menu_button("···", |ui| {
                                    if open_n > 0 {
                                        if ui.button(self.t("③ 导出", "③ Export")).clicked() {
                                            self.export_case_sarif(&case_id);
                                            ui.close_menu();
                                        }
                                    } else if ui.button(self.t("② 发现", "② Findings")).clicked()
                                    {
                                        open_id = Some(case_id.clone());
                                        ui.close_menu();
                                    }
                                })
                                .response
                                // v3 #568: full handoff recovery.
                                .on_hover_text(self.t("② 发现", "② Findings Path"));
                            });
                            // v3 #525: CTA hover owns next-step education (no Tips fold).
                        }
                        ui.add_space(4.0);
                        // v3 #411: case note fold title readable.
                        egui::CollapsingHeader::new(self.t(
                            "案件备注",
                            "Active History Case Notes Panel",
                        ))
                        .default_open(false)
                        .show(ui, |ui| {
                            // v3 #307: compact note editor (primary handoff CTAs stay above).
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(self.t("备注内容", "History Case Note Content Label"))
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                );
                            });
                            ui.add(
                                egui::TextEdit::multiline(&mut self.case_note_draft)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY),
                            );
                            if ui.button(self.t("保存备注", "Save History Case Note Action")).clicked() {
                                if let Ok(store) = CaseStore::open_default() {
                                    match store.set_note(&case_id, self.case_note_draft.trim()) {
                                        Ok(()) => {
                                            self.refresh_case_summaries();
                                            // v3 #599: note saved daily language.
                                            self.add_log(format!(
                                                "{} · {}",
                                                self.t("案件备注已保存状态", "History Case Note Saved Status"),
                                                case_id
                                            ));
                                        }
                                        Err(e) => {
                                            self.add_log(format!("{}: {e}", self.t("案件备注失败状态", "History Case Note Save Failed Status")))
                                        }
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            self.show_history_handoff_exports(ui, &case_id);
                        });
                    } else {
                        // v3 #228: full console — open findings primary when work remains; note/save under fold.
                        let open_n = self
                            .report
                            .as_ref()
                            .map(|r| r.open_finding_count())
                            .or_else(|| {
                                self.case_summaries
                                    .iter()
                                    .find(|s| s.id == case_id)
                                    .map(|s| s.open_findings)
                            })
                            .unwrap_or(0);
                        ui.horizontal_wrapped(|ui| {
                            if open_n > 0 {
                                if ui
                                    .button(
                                        egui::RichText::new(
                                            self.t("② 发现", "② Findings"),
                                        )
                                        .strong(),
                                    )
                                    .clicked()
                                {
                                    open_id = Some(case_id.clone());
                                }
                            } else if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("导出 SARIF", "Export SARIF Findings Report Action"),
                                    )
                                    .strong(),
                                )
                                .clicked()
                            {
                                self.export_case_sarif(&case_id);
                            }
                        });
                        // v3 #411: case note fold title readable.
                        egui::CollapsingHeader::new(self.t(
                            "案件备注",
                            "Active History Case Notes Panel",
                        ))
                        .default_open(false)
                        .show(ui, |ui| {
                            // v3 #307: compact note editor (primary handoff CTAs stay above).
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(self.t("备注内容", "History Case Note Content Label"))
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                );
                            });
                            ui.add(
                                egui::TextEdit::multiline(&mut self.case_note_draft)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY),
                            );
                            if ui.button(self.t("保存备注", "Save History Case Note Action")).clicked() {
                                if let Ok(store) = CaseStore::open_default() {
                                    match store.set_note(&case_id, self.case_note_draft.trim()) {
                                        Ok(()) => {
                                            self.refresh_case_summaries();
                                            // v3 #599: note saved daily language.
                                            self.add_log(format!(
                                                "{} · {}",
                                                self.t("案件备注已保存状态", "History Case Note Saved Status"),
                                                case_id
                                            ));
                                        }
                                        Err(e) => {
                                            self.add_log(format!("{}: {e}", self.t("案件备注失败状态", "History Case Note Save Failed Status")))
                                        }
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            self.show_history_handoff_exports(ui, &case_id);
                        });
                    }
                    ui.add_space(4.0);
                    // v3 #274: case id after primary handoff CTAs (muted identity chrome).
                    ui.label(
                        egui::RichText::new(&case_id)
                            .small()
                            .monospace()
                            .color(colors::TEXT_MUTED),
                    );
                },
            );
        } else {
            ui.add_space(8.0);
            self.show_history_import_card(ui);
        }

        open_id
    }
}
