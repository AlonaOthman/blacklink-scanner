//! Findings workspace surface: empty onboarding + case context + filters + queue/evidence.
use eframe::egui;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::model::FindingStatus;

impl App {
    pub(in super::super) fn show_findings_workspace(&mut self, ui: &mut egui::Ui) {
        let cold_empty = self.report.is_none()
            && self.ui_simple
            && !self.scanning
            && self.case_summaries.is_empty()
            && self.active_case_id.is_none();
        widgets::page_header(
            ui,
            // v3 #553: path title ② Findings Panel (simple+full; triage is the phase subtitle).
            self.t("② 发现", "② Findings Panel"),
            Some(if cold_empty {
                // v3 #184: empty Findings is not triage yet — point back to ①.
                self.t("① 扫描", "① Scan")
            } else {
                // v3 #541: header names phase — no report → Start ①; open → F/B/S; else ③.
                let open_work = self
                    .report
                    .as_ref()
                    .map(|r| r.open_finding_count() > 0)
                    .unwrap_or(false);
                if self.report.is_none() {
                    self.t("先 ①", "Start ①")
                } else if open_work {
                    self.t("② · F/B/S 发现分诊", "② · F/B/S Finding Triage Path")
                } else {
                    self.t("③ SARIF", "③ SARIF")
                }
            }),
        );
        let Some(report) = self.report.clone() else {
            ui.add_space(8.0);
            // v3 #401: empty Findings uses the same ① path recipe as Scan/Home.
            let go_scan = if self.ui_simple {
                widgets::empty_state(
                    ui,
                    // v3 #530: cold title calm; warm still points to ①.
                    if cold_empty {
                        self.t("暂无发现状态", "No Findings Items Yet Status · Start ① Path")
                    } else {
                        self.t("尚无发现状态 · 先 ①", "No Findings Items Yet Status · Start ① Path")
                    },
                    &[
                        if cold_empty {
                            self.t(
                                "① 授权 → URL → 扫描",
                                "① authorize → URL → Scan",
                            )
                        } else {
                            // v3 #535: warm empty body uses Start ① language.
                            self.t(
                                "先 ①，再回 ②",
                                "Start ① Path, Then ② Findings Path",
                            )
                        },
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            } else {
                // v3 #284/#380/#381: full empty — one short path line.
                widgets::empty_state(
                    ui,
                    self.t("尚无发现状态 · 先 ①", "No Findings Items Yet Status · Start ① Path"),
                    &[
                        self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ),
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            };
            if go_scan {
                self.page = WorkspacePage::Scan;
                // v3 #539: focus auth for simple + full when unauthorized.
                if !self.authorization_acknowledged {
                    self.scan_focus_auth = true;
                }
            }

            // v3 #184: hide secondary History/Intel on pure cold empty (only ① CTA).
            // v3 #203: guided simple folds History under More (not a peer of ①).
            let show_secondary = !self.ui_simple
                || !self.case_summaries.is_empty()
                || self.active_case_id.is_some();
            if show_secondary {
                ui.add_space(8.0);
                if self.ui_simple {
                    if !self.case_summaries.is_empty() {
                        // v3 #203/#221: History via ··· (① empty CTA remains primary).
                        ui.horizontal(|ui| {
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text(self.t("历史案件", "History Cases Path"));
                        });
                    }
                } else {
                    // v3 #228: empty Findings keeps ① primary; History/Intel/monitor under ···.
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if !self.case_summaries.is_empty()
                                && ui.button(self.t("历史案件", "History Cases")).clicked()
                            {
                                self.refresh_case_summaries();
                                self.page = WorkspacePage::History;
                                ui.close_menu();
                            }
                            if ui.button(self.t("威胁情报", "Threat Intelligence")).clicked() {
                                self.page = WorkspacePage::Intel;
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("监控设置", "Monitor Job Settings Panel"))
                                .on_hover_text(self.t(
                                    "设置 · 添加监控任务",
                                    "Settings · Add Monitor Job Action",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Settings;
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #568: content-specific ··· hover.
                            .on_hover_text(self.t("历史 · 情报 · 监控", "History · Threat Intelligence · Monitor Menu"));
                    });
                }
            }
            return;
        };
        // v3 #541: default Open queue on first entry (simple + full) when open work remains.
        if self.finding_status_filter.is_none() && report.open_finding_count() > 0 {
            self.finding_status_filter = Some(FindingStatus::Open);
        }
        self.ensure_findings_selection();
        self.show_active_case_context_bar(ui, super::case_context::CaseContextSurface::Findings);
        let open_n = report.open_finding_count();
        // v3 #178: clean scan (report present, zero findings) — not the same as "—".
        if self.ui_simple && report.suspicious_domains.is_empty() {
            let exported = self.post_export_handoff && self.last_export_path.is_some();
            let export_failed = !exported && self.last_export_error.is_some();
            widgets::section_card(
                ui,
                if exported {
                    self.t("① 无待处置", "① No Open Items Yet Status")
                } else if export_failed {
                    self.t("① 导出失败", "① Export Failed · Retry Path Export Status")
                } else {
                    self.t("① 无待处置", "① No Open Items Yet Status")
                },
                |ui| {
                    // v3 #209/#272: primary actions first; clean summary muted after.
                    if exported {
                        // v3 #195: shared calm success row (primary ① + Open folder).
                        if let Some(path) = self.last_export_path.clone() {
                            self.show_simple_export_success_actions(ui, &path);
                        }
                    } else if export_failed {
                        // v3 #209: only ③ retry is primary; ① under More.
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("③ 重试导出", "③ Retry Export Path"),
                                    )
                                    .strong()
                                    .size(15.0),
                                )
                                .clicked()
                            {
                                if let Some(id) = self.active_case_id.clone() {
                                    self.export_case_sarif(&id);
                                } else {
                                    self.export_sarif();
                                }
                            }
                        });
                        // v3 #209/#220: recovery via ··· (not full-width More).
                        ui.horizontal(|ui| {
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                                    self.page = WorkspacePage::Scan;
                                    ui.close_menu();
                                }
                                if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            // v3 #568: content-specific ··· hover.
                            .on_hover_text(self.t("历史", "History Cases Path"));
                        });
                    } else {
                        // v3 #209: only ③ export is primary; ① + History under More.
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("③ SARIF", "③ SARIF"),
                                    )
                                    .strong()
                                    .size(15.0),
                                )
                                // v3 #524: next-step on hover (no peer helper wall).
                                .on_hover_text(self.t(
                                    "0 待处置 · 下一步 ③ SARIF 路径",
                                    "Open 0 · Next ③ Export SARIF Path",
                                ))
                                .clicked()
                            {
                                if let Some(id) = self.active_case_id.clone() {
                                    self.export_case_sarif(&id);
                                } else {
                                    self.export_sarif();
                                }
                            }
                        });
                        // v3 #209/#220: recovery via ···.
                        ui.horizontal(|ui| {
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                                    self.page = WorkspacePage::Scan;
                                    ui.close_menu();
                                }
                                if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            // v3 #568: content-specific ··· hover.
                            .on_hover_text(self.t("历史", "History Cases Path"));
                        });
                    }
                },
            );
            return;
        }
        if self.ui_simple && !report.suspicious_domains.is_empty() {
            if open_n == 0 {
                // Done state: primary next step is export / new scan, not more chrome.
                let exported = self.post_export_handoff && self.last_export_path.is_some();
                let export_failed = !exported && self.last_export_error.is_some();
                widgets::section_card(
                    ui,
                    if exported {
                        self.t("③ 完成", "③ Export Done Path")
                    } else if export_failed {
                        // v3 #589: export-failed step readable (not ③ Failed cipher).
                        self.t("③ 导出失败", "③ Export Failed · Retry Export Status")
                    } else {
                        self.t("② 完成 · ③", "② Done · ③ Export Path")
                    },
                    |ui| {
                        if exported {
                            // v3 #195: one primary next step; path/copy/re-export under More.
                            if let Some(path) = self.last_export_path.clone() {
                                self.show_simple_export_success_actions(ui, &path);
                            }
                        } else if export_failed {
                            // v3 #209/#273: only ③ retry primary first; error detail muted after.
                            ui.horizontal_wrapped(|ui| {
                                let retry = ui
                                    .button(
                                        egui::RichText::new(self.t("③ 重试导出", "③ Retry Export Path"))
                                            .strong()
                                            .size(15.0),
                                    )
                                    // v3 #524: recovery tip on hover (no Tips fold).
                                    .on_hover_text(self.t(
                                        "reports/ 可写状态?",
                                        "Reports Writable Status?",
                                    ));
                                if retry.clicked() {
                                    if let Some(id) = self.active_case_id.clone() {
                                        self.export_case_sarif(&id);
                                    } else {
                                        self.export_sarif();
                                    }
                                }
                            });
                            if let Some(err) = self.last_export_error.clone() {
                                let short = if err.chars().count() > 120 {
                                    format!("{}…", err.chars().take(120).collect::<String>())
                                } else {
                                    err
                                };
                                ui.add_space(6.0);
                                ui.label(
                                    egui::RichText::new(short)
                                        .small()
                                        .color(super::super::super::theme::colors::ERROR),
                                );
                            }
                            // v3 #209/#220: recovery via ···.
                            ui.horizontal(|ui| {
                                ui.menu_button("···", |ui| {
                                    if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                                        self.page = WorkspacePage::Scan;
                                        ui.close_menu();
                                    }
                                    if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                        self.refresh_case_summaries();
                                        self.page = WorkspacePage::History;
                                        ui.close_menu();
                                    }
                                })
                                .response
                                // v3 #568: content-specific ··· hover.
                            .on_hover_text(self.t("历史", "History Cases Path"));
                            });
                        } else {
                            // v3 #209/#268: only ③ export primary after triage clear; tip after CTA.
                            ui.horizontal_wrapped(|ui| {
                                let export = ui
                                    .button(
                                        egui::RichText::new(self.t("③ SARIF", "③ SARIF"))
                                            .strong()
                                            .size(15.0),
                                    )
                                    // v3 #524: next-step tip on hover (③ is sole strong).
                                    .on_hover_text(self.t(
                                        "③ 后 · ① 扫描；路径 ···",
                                        "③ Export · Then ① Scan; Path Under ···",
                                    ));
                                if export.clicked() {
                                    if let Some(id) = self.active_case_id.clone() {
                                        self.export_case_sarif(&id);
                                    } else {
                                        self.export_sarif();
                                    }
                                }
                            });
                            // v3 #209/#220: recovery via ···.
                            ui.horizontal(|ui| {
                                ui.menu_button("···", |ui| {
                                    if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                                        self.page = WorkspacePage::Scan;
                                        ui.close_menu();
                                    }
                                    if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                        self.refresh_case_summaries();
                                        self.page = WorkspacePage::History;
                                        ui.close_menu();
                                    }
                                })
                                .response
                                // v3 #568: content-specific ··· hover.
                            .on_hover_text(self.t("历史", "History Cases Path"));
                            });
                        }
                    },
                );
                ui.add_space(6.0);
                // v3 #308: quieter review fold (③ handoff stays primary above).
                // v3 #513: quieter post-triage review fold residual.
                egui::CollapsingHeader::new(self.t(
                    "审阅详情",
                    "Review Details Panel",
                ))
                .default_open(false)
                .show(ui, |ui| {
                    self.show_findings_filters(ui, &report);
                    self.show_findings_queue_and_evidence(ui, &report);
                });
                return;
            } else if !self.findings_first_tip_shown {
                // v3 #529: F/B/S CTA hover owns triage map (no first-entry Tips fold).
                self.findings_first_tip_shown = true;
            }

            // v3 #174/#509: short triage progress residual (count + bar; no label wall).
            let total_n = report.suspicious_domains.len();
            if open_n > 0 && total_n > 0 {
                let done = total_n.saturating_sub(open_n);
                let frac = (done as f32 / total_n as f32).clamp(0.0, 1.0);
                ui.horizontal(|ui| {
                    ui.label(
                        // v3 #602: progress Open capital (not bare open cipher).
                        egui::RichText::new(format!(
                            "{}/{} · {} {}",
                            done,
                            total_n,
                            open_n,
                            self.t("待处置", "Open Items Count"),
                        ))
                        .small()
                        .color(super::super::super::theme::colors::TEXT_MUTED),
                    )
                    .on_hover_text(self.t("分诊进度状态", "Finding Triage Progress Status"));
                    ui.add(
                        egui::ProgressBar::new(frac)
                            .desired_width(if self.ui_simple { 120.0 } else { 160.0 })
                            .show_percentage(),
                    );
                });
                ui.add_space(4.0);
            }
        }
        // v3 #544: full console ③ primary when triage done (parity simple handoff).
        if !self.ui_simple && !report.suspicious_domains.is_empty() && open_n == 0 {
            let exported = self.post_export_handoff && self.last_export_path.is_some();
            let export_failed = !exported && self.last_export_error.is_some();
            if exported {
                if let Some(path) = self.last_export_path.clone() {
                    self.show_simple_export_success_actions(ui, &path);
                    ui.add_space(6.0);
                }
            } else if export_failed {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("③ 重试导出", "③ Retry Export Path"))
                                .strong()
                                .size(15.0),
                        )
                        .on_hover_text(self.t(
                            "检查 reports/ 可写 · 重试 ③ 提示",
                            "Reports Writable · Retry ③ Export Hint",
                        ))
                        .clicked()
                    {
                        if let Some(id) = self.active_case_id.clone() {
                            self.export_case_sarif(&id);
                        } else {
                            self.export_sarif();
                        }
                    }
                });
                ui.add_space(6.0);
            } else {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("③ SARIF", "③ SARIF"))
                                .strong()
                                .size(15.0),
                        )
                        .on_hover_text(self.t(
                            "0 待处置 · 下一步 ③ SARIF 路径",
                            "Open 0 · Next ③ Export SARIF Path",
                        ))
                        .clicked()
                    {
                        if let Some(id) = self.active_case_id.clone() {
                            self.export_case_sarif(&id);
                        } else {
                            self.export_sarif();
                        }
                    }
                });
                ui.add_space(6.0);
            }
        }

        self.show_findings_filters(ui, &report);
        self.show_findings_queue_and_evidence(ui, &report);
    }
}
