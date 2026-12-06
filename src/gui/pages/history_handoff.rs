//! History handoff export controls (case pack / SARIF pipeline).
use eframe::egui;

use super::super::super::widgets;
use super::super::App;
use crate::case_store::CaseStore;

impl App {
    pub(in super::super) fn show_history_handoff_exports(&mut self, ui: &mut egui::Ui, case_id: &str) {
        // v3 #263: ③ SARIF primary first; handoff notes after controls (parity Settings #262).
        if self.ui_simple {
            // v3 #198/#508: one primary ③ SARIF; formats + package under one ··· (no peer Package row).
            if ui
                .button(
                    egui::RichText::new(self.t("③ SARIF", "③ SARIF")).strong(),
                )
                .on_hover_text(self.t(
                    "③ SARIF · 然后 ①",
                    "③ SARIF · Then ①",
                ))
                .clicked()
            {
                self.export_case_sarif(case_id);
            }
            ui.horizontal(|ui| {
                ui.menu_button("···", |ui| {
                    if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                        self.export_case_html(case_id);
                        ui.close_menu();
                    }
                    if ui.button(self.t("导出 JSON", "Export JSON Findings Report Action")).clicked() {
                        self.export_case_json(case_id);
                        ui.close_menu();
                    }
                    if ui.button(self.t("事件备注报告", "Incident Notes Report Export Action")).clicked() {
                        self.export_case_incident_markdown(case_id);
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new(self.t("案件包", "History Case Package Panel"))
                            .small()
                            .color(super::super::super::theme::colors::TEXT_MUTED),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.case_pack_path)
                                .desired_width(200.0)
                                .hint_text("cases/export.blcase"),
                        );
                    });
                    if ui.button(self.t("导出案件包", "Export History Case Package Action")).clicked() {
                        self.export_blcase_for_case(case_id);
                        ui.close_menu();
                    }
                    if ui.button(self.t("导入案件包", "Import History Case Package Action")).clicked() {
                        self.import_blcase_from_path_field();
                        ui.close_menu();
                    }
                })
                .response
                // v3 #568: simple handoff secondary = formats + package.
                .on_hover_text(self.t("格式 · 案件包", "Formats · History Case Package Menu"));
            });
            // v3 #508: no Handoff help fold — hover on ③ owns next-step tip.
        } else {
            // v3 #246: ③ SARIF sole open strong; formats under ···; case pack collapsed.
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(
                        egui::RichText::new(self.t("③ SARIF", "③ SARIF")).strong(),
                    )
                    // v3 #525: next-step tip on hover (no post-package Tips fold).
                    .on_hover_text(self.t(
                        "③ 后 · ① 扫描；路径在 ···",
                        "③ Export · Then ① Scan; Path Under ···",
                    ))
                    .clicked()
                {
                    self.export_case_sarif(case_id);
                }
                ui.menu_button("···", |ui| {
                    if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                        self.export_case_html(case_id);
                        ui.close_menu();
                    }
                    if ui.button(self.t("导出 JSON", "Export JSON Findings Report Action")).clicked() {
                        self.export_case_json(case_id);
                        ui.close_menu();
                    }
                    if ui.button(self.t("事件备注报告", "Incident Notes Report Export Action")).clicked() {
                        self.export_case_incident_markdown(case_id);
                        ui.close_menu();
                    }
                })
                .response
                // v3 #568: full formats secondary under ③.
                .on_hover_text(self.t("导出格式", "Export Report Formats Menu"));
            });
            ui.add_space(6.0);
            egui::CollapsingHeader::new(self.t(
                "案件包",
                "History Case Package Panel",
            ))
            .default_open(false)
            .show(ui, |ui| {
                // v3 #282: path + Export primary first; schema/CLI education after controls.
                ui.horizontal(|ui| {
                    ui.label(self.t("案件包路径", "History Case Package Path"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.case_pack_path)
                            .desired_width(420.0)
                            .hint_text("cases/export.blcase"),
                    );
                });
                // v3 #243: Export sole strong; Import secondary under ···.
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("导出案件包", "Export History Case Package Action")).strong(),
                        )
                        .on_hover_text(self.t(
                            "导出 .blcase 案件包",
                            "Export .blcase Package Action",
                        ))
                        .clicked()
                    {
                        self.export_blcase_for_case(case_id);
                    }
                    ui.menu_button("···", |ui| {
                        if ui
                            .button(self.t("导入案件包", "Import History Case Package Action"))
                            .on_hover_text(self.t(
                                "从 .blcase 导入",
                                "Import From .blcase Action",
                            ))
                            .clicked()
                        {
                            self.import_blcase_from_path_field();
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: package import secondary.
                    .on_hover_text(self.t("导入案件包", "Import History Case Package Action"));
                });
            });
            // v3 #525: ③ hover owns next-step education (no Tips fold wall).
        }
    }


    fn export_blcase_for_case(&mut self, case_id: &str) {
        let mut out = self.case_pack_path.trim().to_string();
        if out.is_empty() {
            out = format!(
                "case_{}.blcase",
                chrono::Local::now().format("%Y%m%d_%H%M%S")
            );
            self.case_pack_path = out.clone();
        }
        if let Ok(store) = CaseStore::open_default() {
            let path = std::path::PathBuf::from(&out);
            let path = if path.is_absolute() {
                path
            } else {
                crate::report::default_export_dir("cases").join(path)
            };
            match store.export_blcase(case_id, &path) {
                Ok(()) => {
                    self.case_pack_path = path.display().to_string();
                    // v3 #600: case pack export log readable (not id→path cipher).
                    self.add_log(format!(
                        "{} {} · {}",
                        self.t("已导出案件包状态", "Exported History Case Pack Status"),
                        case_id,
                        path.display()
                    ));
                }
                Err(e) => self.add_log(format!(
                    "{}: {e}",
                    self.t("案件包导出失败状态", "History Case Pack Export Failed Status")
                )),
            }
        }
    }
}
