//! History page: case list, open, and handoff surface.
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::case_store::CaseStore;

impl App {
    pub(in super::super) fn show_history_page(&mut self, ui: &mut egui::Ui) {
        // v3 #186: cold History (no cases / no unlock work) is not a library yet.
        let cold_empty = self.ui_simple
            && self.case_summaries.is_empty()
            && self.active_case_id.is_none()
            && self.report.is_none()
            && !self.scanning;
        widgets::page_header(
            ui,
            if self.ui_simple {
                self.t("历史案件", "History Cases Panel")
            } else {
                self.t("历史案件", "History Cases Panel")
            },
            // v3 #405: History subtitle names daily path (not bare →②③).
            Some(if cold_empty {
                // v3 #538: cold History subtitle matches Start ① chrome (recipe on empty body).
                self.t("先 ①", "Start ①")
            } else if self.ui_simple {
                // v3 #542: warm History names handoff path (not a library wall).
                self.t(
                    "② · ③ 交接",
                    "② Findings · ③ Export Handoff Path",
                )
            } else {
                self.t(
                    "② · ③ 交接",
                    "② Findings · ③ Export Handoff Path",
                )
            }),
        );

        if self.ui_simple {
            // Thin toolbar — hide count/refresh chrome on pure cold empty (#186).
            if !cold_empty {
                // v3 #207: count/active stay visible; Refresh is recovery chrome under More.
                ui.horizontal_wrapped(|ui| {
                    // v3 #505: warm simple residual — count only (list title lives on the fold).
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {}",
                            self.case_summaries.len(),
                            self.t("历史案件", "History Cases Panel"),
                        ))
                        .small()
                        .color(colors::TEXT_MUTED),
                    )
                    .on_hover_text(self.t("案件列表", "History Case List Panel"));
                    if let Some(active) = self.active_case_id.as_ref() {
                        ui.separator();
                        widgets::status_pill(
                            ui,
                            &format!(
                                "{} {}",
                                self.t("当前案件", "Active Case Label"),
                                widgets::truncate_middle(active, 16)
                            ),
                            colors::ACCENT,
                        );
                    }
                    // v3 #207/#219: refresh is recovery chrome — compact menu, not a fold under the count.
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("刷新案件", "Refresh History Cases Action")).clicked() {
                            self.refresh_case_summaries();
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: history toolbar secondary.
                    .on_hover_text(self.t("刷新案件", "Refresh History Cases Action"));
                });
            }
        } else {
            // v3 #542: warm full History — count + active; path/CLI under one ···.
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} {}",
                        self.case_summaries.len(),
                        self.t("历史案件", "History Cases Panel"),
                    ))
                    .small()
                    .color(colors::TEXT_MUTED),
                );
                if let Some(active) = self.active_case_id.as_ref() {
                    ui.separator();
                    widgets::status_pill(
                        ui,
                        &format!(
                            "{} {}",
                            self.t("当前案件", "Active Case Label"),
                            widgets::truncate_middle(active, 20)
                        ),
                        colors::ACCENT,
                    );
                }
                ui.menu_button("···", |ui| {
                    if ui.button(self.t("刷新案件", "Refresh History Cases Action")).clicked() {
                        self.refresh_case_summaries();
                        ui.close_menu();
                    }
                    if let Ok(store) = CaseStore::open_default() {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {}",
                                self.t("案件库路径", "History Case Store File Path Label"),
                                store.path().display()
                            ))
                            .small()
                            .monospace()
                            .color(colors::TEXT_MUTED),
                        );
                    }
                    ui.separator();
                    // v3 #584: History CLI map readable (not bare EN pipe wall).
                    ui.label(
                        egui::RichText::new(self.t(
                            "案件列表 · 导出 · 对比",
                            "Case List · Export · Compare",
                        ))
                            .small()
                            .color(colors::TEXT_MUTED),
                    );
                })
                .response
                .on_hover_text(self.t(
                    "刷新 · 路径 · CLI 提示",
                    "Refresh · Path · CLI Hint",
                ));
            });
        }

        ui.add_space(8.0);

        if self.case_summaries.is_empty() {
            let go = if self.ui_simple {
                widgets::empty_state(
                    ui,
                    // v3 #405: empty History uses readable first-open path.
                    if cold_empty {
                        self.t("尚无案件状态", "No History Cases Yet Status · Start ① Path")
                    } else {
                        self.t("无匹配 · 清筛选", "No Matching History Cases · Clear Filters Action")
                    },
                    &[
                        if cold_empty {
                            self.t(
                                "① 授权 → URL → 扫描",
                                "① authorize → URL → Scan",
                            )
                        } else {
                            self.t(
                                "先 ①，或导入 .blcase",
                                "Start ① Path or Import History .blcase",
                            )
                        },
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            } else {
                // v3 #538: full empty uses authorize recipe (import stays under ···).
                widgets::empty_state(
                    ui,
                    self.t("尚无案件状态 · 先 ①", "No History Cases Yet Status · Start ① Path"),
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
                // v3 #538: focus auth for simple + full when not yet authorized.
                if !self.authorization_acknowledged {
                    self.scan_focus_auth = true;
                }
            }
            // v3 #186: pure cold empty — no import/monitor chrome competing with ①.
            if !cold_empty {
                ui.add_space(6.0);
                if !self.ui_simple {
                    ui.horizontal(|ui| {
                        if ui
                            .button(self.t(
                                "监控设置",
                            "Monitor Job Settings Panel",
                            ))
                            .on_hover_text(self.t(
                                "设置 · 监控（先 ①）",
                                "Settings · Monitor Jobs Path (Start ① First)",
                            ))
                            .clicked()
                        {
                            self.page = WorkspacePage::Settings;
                        }
                    });
                }
                ui.add_space(8.0);
                // v3 #168/#225: import secondary via ··· on cold empty (keeps ① primary).
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        self.show_history_import_card(ui);
                    })
                    .response
                    .on_hover_text(self.t("导入案件", "Import History Case Action"));
                });
            }
            return;
        }

        let (mut open_id, delete_id, edit_note_id, mon_nav) = self.show_history_kpi_and_list(ui);
        if mon_nav {
            return;
        }

        if let Some(id) = edit_note_id {
            self.active_case_id = Some(id.clone());
            if let Some(summary) = self.case_summaries.iter().find(|s| s.id == id) {
                self.case_note_draft = summary.note.clone().unwrap_or_default();
            }
        }

        if let Some(id) = self.show_history_active_or_import(ui) {
            open_id = Some(id);
        }

        if let Some(id) = open_id {
            self.open_case_by_id(&id);
        }
        if let Some(id) = delete_id {
            if let Ok(store) = CaseStore::open_default() {
                match store.delete(&id) {
                    Ok(true) => {
                        if self.active_case_id.as_deref() == Some(id.as_str()) {
                            self.active_case_id = None;
                            self.case_note_draft.clear();
                        }
                        self.refresh_case_summaries();
                        // v3 #598: delete case log readable.
                        self.add_log(format!(
                            "{} {}",
                            self.t("已删除案件状态", "Deleted History Case Status"),
                            id
                        ));
                    }
                    Ok(false) => {
                        self.add_log(self.t("案件不存在状态", "History Case Not Found Status").to_string())
                    }
                    Err(e) => // v3 #580: delete log readable.
                    self.add_log(format!("{}: {e}", self.t("删除失败状态", "Delete History Case Failed Status"))),
                }
            }
        }

        ui.add_space(8.0);
        // v3 #224/#233: case compare under ··· for simple+full (list stays primary).
        ui.horizontal(|ui| {
            ui.menu_button(self.t("对比案件…", "Compare History Cases Menu…"), |ui| {
                self.show_history_compare_body(ui);
            })
            .response
            .on_hover_text(self.t("对比案件", "Compare History Cases Action"));
        });
    }
}
