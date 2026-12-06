//! History page helper panels (file-size hygiene; progressive disclosure).
use eframe::egui;

use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::case_store::CaseStore;

impl App {
    /// Returns true if a latest monitor case was opened (caller may return).
    pub(in super::super) fn show_history_monitor_filters(&mut self, ui: &mut egui::Ui, mon_sum: usize) -> bool {
        // v3 #411: monitor filter labels readable.
        // v3 #510: shorter monitor filter residual labels.
        let mon_only_label = self.t("仅监控", "Monitor History Cases Only Filter Option").to_string();
        let mon_only_tip = self
            .t(
                "只显示监控案件",
                "Show Monitor History Cases Only Filter Option",
            )
            .to_string();
        let open_latest_label = self
            .t("最近监控", "Latest Monitor History Case Action")
            .to_string();
        let open_latest_tip = self
            .t(
                "最近监控 · ②",
                "Latest Monitor History Case · Open ② Findings Action",
            )
            .to_string();
        let empty_mon_tip = self
            .t(
                "尚无监控状态 · 去设置添加",
                "No Monitor History Cases Yet Status · Add in Settings",
            )
            .to_string();
        let mut open_latest = false;
        ui.horizontal_wrapped(|ui| {
            let mon_hover = if mon_sum == 0 {
                empty_mon_tip.as_str()
            } else {
                mon_only_tip.as_str()
            };
            ui.checkbox(&mut self.history_monitor_origin_only, mon_only_label)
                .on_hover_text(mon_hover);
            if mon_sum > 0
                && ui
                    .button(open_latest_label)
                    .on_hover_text(open_latest_tip)
                    .clicked()
            {
                open_latest = true;
            }
            // v3 #530: empty monitor filter offers Settings recovery CTA (not a muted wall).
            if self.history_monitor_origin_only && mon_sum == 0 {
                if ui
                    .small_button(self.t("监控设置", "Monitor Job Settings Panel"))
                    .on_hover_text(&empty_mon_tip)
                    .clicked()
                {
                    self.page = WorkspacePage::Settings;
                }
            }
        });
        if open_latest {
            if let Some(id) = self.latest_monitor_case_id() {
                self.open_case_by_id(&id);
                return true;
            }
        }
        false
    }

    pub(in super::super) fn show_history_compare_body(&mut self, ui: &mut egui::Ui) {
        // v3 #263: compare form primary first; notes nested optional (parity Settings #262).
        ui.horizontal(|ui| {
            // v3 #411: compare form labels readable.
            ui.label(self.t("左侧案件", "Left History Case ID Label"));
            ui.text_edit_singleline(&mut self.compare_left_id);
            ui.label(self.t("右侧案件", "Right History Case ID Label"));
            ui.text_edit_singleline(&mut self.compare_right_id);
        });
        ui.horizontal(|ui| {
                // v3 #233: Compare is the sole strong action in the compare form.
                if ui
                    .button(egui::RichText::new(self.t("对比案件", "Compare History Cases Now Action")).strong())
                    // v3 #525: compare tip on hover (simple skips Tips fold).
                    .on_hover_text(if self.ui_simple {
                        self.t(
                            "填左右 ID 后对比",
                            "Set Left/Right History Case, Then Compare Action",
                        )
                    } else {
                        self.t(
                            "对比两案发现差异",
                            "Compare Finding Diffs Action",
                        )
                    })
                    .clicked()
                {
                    let left = self.compare_left_id.trim().to_string();
                    let right = self.compare_right_id.trim().to_string();
                    if left.is_empty() || right.is_empty() {
                        self.compare_result_text = self
                            .t("填写左右 ID", "Enter Left/Right History Case IDs Action")
                            .to_string();
                    } else if let Ok(store) = CaseStore::open_default() {
                        match store.compare(&left, &right) {
                            Ok(diff) => {
                                let mut out = String::new();
                                out.push_str(&format!(
                                    "{} -> {}\n",
                                    diff.left_id, diff.right_id
                                ));
                                out.push_str(&format!(
                                    "{}: {} | {}: {}\n",
                                    self.t("左案目标", "Left History Case Target URL Label"),
                                    diff.left_target,
                                    self.t("右案目标", "Right History Case Target URL Label"),
                                    diff.right_target
                                ));
                                out.push_str(&format!(
                                    "{} {} · {} {} · {} {} · {} {}\n",
                                    self.t("新增", "Compare Added Findings Count"),
                                    diff.added.len(),
                                    self.t("消失", "Compare Removed Findings Count"),
                                    diff.removed.len(),
                                    self.t("变更", "Compare Changed Findings Count"),
                                    diff.changed.len(),
                                    self.t("未变", "Compare Unchanged Findings Count"),
                                    diff.unchanged_count
                                ));
                                if !diff.added.is_empty() {
                                    out.push_str(&format!(
                                        "\n[{}]\n",
                                        self.t("新增发现", "Compare Added Findings Count")
                                    ));
                                    for f in diff.added.iter().take(30) {
                                        out.push_str(&format!(
                                            "  + {} | {} | {:?}\n",
                                            f.domain, f.severity, f.status
                                        ));
                                    }
                                }
                                if !diff.removed.is_empty() {
                                    out.push_str(&format!(
                                        "\n[{}]\n",
                                        self.t("消失发现", "Compare Removed Findings Count")
                                    ));
                                    for f in diff.removed.iter().take(30) {
                                        out.push_str(&format!(
                                            "  - {} | {} | {:?}\n",
                                            f.domain, f.severity, f.status
                                        ));
                                    }
                                }
                                if !diff.changed.is_empty() {
                                    out.push_str(&format!(
                                        "\n[{}]\n",
                                        self.t("变更发现", "Compare Changed Findings Count")
                                    ));
                                    for f in diff.changed.iter().take(30) {
                                        out.push_str(&format!(
                                            "  ~ {} | {}:{:?} -> {}:{:?}\n",
                                            f.domain,
                                            f.left_severity,
                                            f.left_status,
                                            f.right_severity,
                                            f.right_status
                                        ));
                                    }
                                }
                                self.compare_result_text = out;
                            }
                            Err(e) => {
                                self.compare_result_text = format!("{}: {e}", self.t("对比失败状态", "History Case Compare Failed Status"))
                            }
                        }
                    }
                }
                if ui
                    .button(self.t("设为左案", "Set Left History Case Compare Action"))
                    .clicked()
                {
                    if let Some(id) = &self.active_case_id {
                        self.compare_left_id = id.clone();
                    }
                }
                if ui
                    .button(self.t("设为右案", "Set Right History Case Compare Action"))
                    .clicked()
                {
                    if let Some(id) = &self.active_case_id {
                        self.compare_right_id = id.clone();
                    }
                }
                if ui
                    .small_button(self.t("清空对比结果", "Clear History Case Compare Result Action"))
                    .clicked()
                {
                    self.compare_result_text.clear();
                }
            });
        if !self.compare_result_text.is_empty() {
            ui.add_space(6.0);
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    ui.monospace(&self.compare_result_text);
                });
        }
        // v3 #529: Compare hover owns tip for simple + full (no Tips fold).
    }

    pub(in super::super) fn show_history_import_card(&mut self, ui: &mut egui::Ui) {
        // v3 #237/#264: import secondary recovery; path + Import lead, notes nested optional.
        // v3 #310: shorter import recovery title.
        egui::CollapsingHeader::new(self.t("导入案件", "Import History Case Action"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.case_pack_path)
                            .desired_width(420.0)
                            .hint_text("path/to/case.blcase"),
                    );
                    if ui
                        .button(self.t("导入案件", "Import History Case Action"))
                        // v3 #525: import tip on hover (simple skips Tips fold).
                        .on_hover_text(if self.ui_simple {
                            self.t(
                                "从 .blcase 恢复案件",
                                "Restore From .blcase Action",
                            )
                        } else {
                            self.t(
                                "从 .blcase 导入包",
                                "Import From .blcase Action",
                            )
                        })
                        .clicked()
                    {
                        self.import_blcase_from_path_field();
                    }
                });
                // v3 #529: Import hover owns tip for simple + full (no Tips fold).
            });
    }

    pub(in super::super) fn import_blcase_from_path_field(&mut self) {
        let raw = self.case_pack_path.trim().to_string();
        if raw.is_empty() {
            self.add_log(
                self.t("先填案件包路径", "Enter History Case Pack Path First Action")
                    .to_string(),
            );
            return;
        }
        let path = std::path::PathBuf::from(&raw);
        if let Ok(store) = CaseStore::open_default() {
            match store.import_blcase(&path) {
                Ok(summary) => {
                    self.refresh_case_summaries();
                    self.active_case_id = Some(summary.id.clone());
                    self.case_note_draft = summary.note.clone().unwrap_or_default();
                    // v3 #596: case import log readable (not id/total/open cipher).
                    self.add_log(format!(
                        "{} {} · {} {} · {} {}",
                        self.t("已导入案件状态", "Imported History Case Status"),
                        summary.id,
                        self.t("待处置", "Open Items Count"),
                        summary.open_findings,
                        self.t("发现总数", "Total Compare Findings Count"),
                        summary.total_findings
                    ));
                }
                Err(e) => self.add_log(format!(
                    "{}: {e}",
                    self.t("案件导入未成功状态", "History Case Import Failed Status")
                )),
            }
        }
    }
}
