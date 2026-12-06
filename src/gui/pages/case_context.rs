//! Shared active-case context strip for Scan / Findings / Inventory (CLI/API parity).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};

#[derive(Clone, Copy)]
pub(in super::super) enum CaseContextSurface {
    Scan,
    Findings,
    Inventory,
}

impl App {
    /// Active case / monitor provenance strip shared by Scan, Findings, and Inventory.
    pub(in super::super) fn show_active_case_context_bar(
        &mut self,
        ui: &mut egui::Ui,
        surface: CaseContextSurface,
    ) {
        let case_id = self.active_case_id.clone();
        let note = self.case_note_draft.trim().to_string();
        let note_opt = if note.is_empty() {
            None
        } else {
            Some(note.as_str())
        };
        let mon_origin = crate::case_store::is_monitor_case_note(note_opt);
        let mon_job = crate::case_store::monitor_job_id_from_note(note_opt);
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

        if self.ui_simple {
            self.show_active_case_context_bar_simple(
                ui,
                surface,
                case_id.as_deref(),
                &note,
                mon_origin,
                mon_job.as_deref(),
                open_n,
                total_n,
            );
            return;
        }

        // v3 #541: full case bar closed while open_n>0 so F/B/S stay primary (parity simple).
        // Expand when open_n==0 for ③ export handoff, or when case id exists with no open work.
        let case_open = open_n == 0 && case_id.is_some();
        // v3 #511: shorter case bar title residual (simple + full).
        let case_title = if self.ui_simple {
            format!(
                "{} · {}/{}",
                self.t("当前案件", "Active Case Label"),
                open_n,
                total_n
            )
        } else {
            format!(
                "{} · {} {}/{}",
                self.t("当前案件", "Active Case Label"),
                self.t("待处置", "Open Items Count"),
                open_n,
                total_n
            )
        };
        egui::CollapsingHeader::new(case_title)
        .default_open(case_open)
        .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(id) = case_id.as_ref() {
                        widgets::status_pill(ui, self.t("案件 ID", "Active History Case ID Label"), colors::ACCENT);
                        ui.label(
                            egui::RichText::new(widgets::truncate_middle(id, 28))
                                .monospace()
                                .strong()
                                .color(colors::TEXT),
                        );
                    } else {
                        widgets::status_pill(
                            ui,
                            self.t("未存档状态", "History Case Not Saved Status"),
                            colors::TEXT_MUTED,
                        );
                    }

                    if mon_origin {
                        let tip = mon_job
                            .map(|j| {
                                format!(
                                    "{}: {}",
                                    self.t("监控任务状态", "Linked Monitor Job Status"),
                                    j
                                )
                            })
                            .unwrap_or_else(|| {
                                self.t("监控任务状态", "Linked Monitor Job Status").to_string()
                            });
                        widgets::status_pill_with_hover(
                            ui,
                            self.t("监控任务状态", "Linked Monitor Job Status"),
                            colors::INFO,
                            Some(tip.as_str()),
                        );
                    }

                    widgets::status_pill(
                        ui,
                        // v3 #585: case open/total readable (not Open n/total cipher).
                        &format!(
                            "{} {} · {} {}",
                            self.t("待处置", "Open Items Count"),
                            open_n,
                            self.t("发现总数", "Total Case Findings Count"),
                            total_n
                        ),
                        if open_n > 0 {
                            colors::SEV_HIGH
                        } else {
                            colors::SUCCESS
                        },
                    );
                });

                if !note.is_empty() {
                    ui.label(
                        egui::RichText::new(format!(
                            "{}: {}",
                            self.t("案件备注", "Active History Case Notes Panel"),
                            widgets::truncate_middle(&note, 96)
                        ))
                        .small()
                        .color(colors::TEXT_MUTED),
                    );
                }

                // v3 #280: shorter case notes (still under optional fold after export CTA).
                let helper = match surface {
                    CaseContextSurface::Scan => self.t(
                        "③ SARIF · 或回 ②",
                        "③ SARIF · Or Back to ② Findings Path",
                    ),
                    CaseContextSurface::Findings => self.t(
                        "分诊后 · ③ SARIF",
                        "After Finding Triage · ③ SARIF Path",
                    ),
                    CaseContextSurface::Inventory => self.t(
                        "审阅/加白 · 回 ②",
                        "Review / Allowlist · Back to ② Findings Path",
                    ),
                };

                // v3 #226/#265: one strong export primary first; case notes after controls.
                ui.horizontal_wrapped(|ui| {
                    match surface {
                        CaseContextSurface::Scan => {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("③ SARIF", "③ SARIF"))
                                        .strong(),
                                )
                                // v3 #526: case helper on ③ hover (no Tips fold wall).
                                .on_hover_text(helper)
                                .clicked()
                            {
                                if let Some(id) = case_id.as_ref() {
                                    self.export_case_sarif(id);
                                } else {
                                    self.export_sarif();
                                }
                            }
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                                    if let Some(id) = case_id.as_ref() {
                                        self.export_case_html(id);
                                    } else {
                                        self.export_html();
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(self.t("导出 JSON", "Export JSON Findings Report Action")).clicked() {
                                    if let Some(id) = case_id.as_ref() {
                                        self.export_case_json(id);
                                    } else {
                                        self.export_json();
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(self.t("案件笔记", "Active History Case Notes Panel")).clicked() {
                                    if let Some(id) = case_id.as_ref() {
                                        self.export_case_incident_markdown(id);
                                    } else {
                                        self.export_incident_markdown();
                                    }
                                    ui.close_menu();
                                }
                                if ui
                                    .button(self.t("历史案件", "History Cases"))
                                    .on_hover_text(self.t(
                                        "历史交接 · ③",
                                        "History Handoff · ③ Export",
                                    ))
                                    .clicked()
                                {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text(self.t("格式 · 历史", "Export Formats · History Cases Menu"));
                        }
                        CaseContextSurface::Findings => {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("③ SARIF", "③ SARIF"))
                                        .strong(),
                                )
                                // v3 #526: case helper on ③ hover (no Tips fold wall).
                                .on_hover_text(helper)
                                .clicked()
                            {
                                if let Some(id) = case_id.as_ref() {
                                    self.export_case_sarif(id);
                                } else {
                                    self.export_sarif();
                                }
                            }
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                                    if let Some(id) = case_id.as_ref() {
                                        self.export_case_html(id);
                                    } else {
                                        self.export_html();
                                    }
                                    ui.close_menu();
                                }
                                if ui
                                    .button(self.t("历史案件", "History Cases"))
                                    .on_hover_text(self.t(
                                        "历史交接 · ③",
                                        "History Handoff · ③ Export",
                                    ))
                                    .clicked()
                                {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text(self.t("格式 · 历史", "Export Formats · History Cases Menu"));
                        }
                        CaseContextSurface::Inventory => {
                            if ui
                                .button(
                                    egui::RichText::new(self.t(
                                        "JSON 报告",
                                        "JSON",
                                    ))
                                    .strong(),
                                )
                                // v3 #526: case helper on JSON hover (no Tips fold wall).
                                .on_hover_text(helper)
                                .clicked()
                            {
                                self.export_inventory_json();
                            }
                            ui.menu_button("···", |ui| {
                                if ui
                                    .button(self.t("导出 CSV", "Export CSV Findings Report Action"))
                                    .clicked()
                                {
                                    self.export_inventory_csv();
                                    ui.close_menu();
                                }
                                if ui
                                    .button(self.t("导出 SARIF", "Export SARIF Findings Report Action"))
                                    .clicked()
                                {
                                    if let Some(id) = case_id.as_ref() {
                                        self.export_case_sarif(id);
                                    }
                                    ui.close_menu();
                                }
                                if ui
                                    .button(self.t("历史案件", "History Cases"))
                                    .on_hover_text(self.t(
                                        "历史交接 · ③",
                                        "History Handoff · ③ Export",
                                    ))
                                    .clicked()
                                {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            // v3 #567: inventory secondary is export + history (not formats).
                            .on_hover_text(self.t(
                                "CSV · SARIF · 历史",
                                "CSV · SARIF · History",
                            ));
                        }
                    }
                });
                // v3 #526: primary CTA hover owns case helper (no Tips fold wall).
                // Unsaved note remains visible as status pill above.
            });
        ui.add_space(6.0);
    }

    /// Guided-simple compact strip: pills + one primary action (less chrome).
    fn show_active_case_context_bar_simple(
        &mut self,
        ui: &mut egui::Ui,
        surface: CaseContextSurface,
        case_id: Option<&str>,
        note: &str,
        mon_origin: bool,
        mon_job: Option<&str>,
        open_n: usize,
        total_n: usize,
    ) {
        // Findings owns ② triage + ③ export CTAs (#148/#153). Inventory owns ②/③
        // under its own toolbar/More fold. Keep this strip provenance-only there
        // so operators are not double-prompted (v3 #196 Hosts).
        if matches!(
            surface,
            CaseContextSurface::Findings | CaseContextSurface::Inventory
        ) {
            let has_prov = case_id.is_some() || mon_origin;
            if !has_prov {
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if let Some(id) = case_id {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {}",
                            self.t("案件 ID", "Active History Case ID Label"),
                            widgets::truncate_middle(id, 18)
                        ))
                        .small()
                        .monospace()
                        .color(colors::TEXT_MUTED),
                    );
                }
                if mon_origin {
                    let tip = mon_job
                        .map(|j| {
                            format!(
                                "{}: {}",
                                self.t("监控任务状态", "Linked Monitor Job Status"),
                                j
                            )
                        })
                        .unwrap_or_else(|| {
                            self.t("监控任务状态", "Linked Monitor Job Status").to_string()
                        });
                    let _ = ui
                        .label(
                            egui::RichText::new(self.t("监控任务状态", "Linked Monitor Job Status"))
                                .small()
                                .color(colors::INFO),
                        )
                        .on_hover_text(tip);
                }
            });
            ui.add_space(2.0);
            return;
        }

        widgets::section_card(
            ui,
            self.t("下一步", "Next Operator Path Step Panel"),
            |ui| {
                // v3 #199/#277: primary next action first; provenance pills muted after.
                let scan_exported = open_n == 0
                    && total_n > 0
                    && self.post_export_handoff
                    && self.last_export_path.is_some();
                if scan_exported {
                    if let Some(path) = self.last_export_path.clone() {
                        self.show_simple_export_success_actions(ui, &path);
                    }
                } else {
                    // v3 #211: one strong Scan-strip CTA; History under More (not peer row).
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
                                .on_hover_text(self.t(
                                    "② 发现 · F/B/S 发现分诊",
                                    "② Findings · F/B/S Finding Triage Path",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Findings;
                            }
                        } else if total_n > 0 {
                            let export_failed = self.last_export_error.is_some();
                            if export_failed {
                                if ui
                                    .button(
                                        egui::RichText::new(self.t(
                                            "③ 重试导出",
                                            "③ Retry",
                                        ))
                                        .strong()
                                        .size(15.0),
                                    )
                                    .clicked()
                                {
                                    if let Some(id) = case_id {
                                        self.export_case_sarif(id);
                                    } else {
                                        self.export_sarif();
                                    }
                                }
                            } else if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("③ SARIF", "③ SARIF"),
                                    )
                                    .strong()
                                    .size(15.0),
                                )
                                .clicked()
                            {
                                if let Some(id) = case_id {
                                    self.export_case_sarif(id);
                                } else {
                                    self.export_sarif();
                                }
                            }
                        } else {
                            // v3 #199/#211: clean scan — primary is ① rescan; ③ under More.
                            if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("① 扫描", "① Scan"),
                                    )
                                    .strong()
                                    .size(15.0),
                                )
                                .clicked()
                            {
                                self.page = WorkspacePage::Scan;
                                self.scan_focus_url = true;
                            }
                        }
                    });
                    // History / optional ③ stay recovery — ··· menu (#211/#220).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if open_n == 0 && total_n == 0 {
                                if ui
                                    .button(self.t("③ SARIF", "③ SARIF"))
                                    .clicked()
                                {
                                    if let Some(id) = case_id {
                                        self.export_case_sarif(id);
                                    } else {
                                        self.export_sarif();
                                    }
                                    ui.close_menu();
                                }
                            }
                            if ui
                                .button(self.t("历史案件", "History Cases"))
                                .on_hover_text(self.t(
                                    "历史交接 · ③",
                                    "History Handoff · ③ Export",
                                ))
                                .clicked()
                            {
                                self.refresh_case_summaries();
                                self.page = WorkspacePage::History;
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #567: recovery ··· names content (not formats).
                        .on_hover_text(self.t(
                            "③ · 历史",
                            "③ · History",
                        ));
                    });
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if let Some(id) = case_id {
                        widgets::status_pill(ui, self.t("案件 ID", "Active History Case ID Label"), colors::ACCENT);
                        ui.label(
                            egui::RichText::new(widgets::truncate_middle(id, 20))
                                .monospace()
                                .small()
                                .color(colors::TEXT_MUTED),
                        );
                    } else {
                        widgets::status_pill(
                            ui,
                            self.t("未存档状态", "History Case Not Saved Status"),
                            colors::TEXT_MUTED,
                        );
                    }

                    if mon_origin {
                        let tip = mon_job
                            .map(|j| {
                                format!(
                                    "{}: {}",
                                    self.t("监控任务状态", "Linked Monitor Job Status"),
                                    j
                                )
                            })
                            .unwrap_or_else(|| {
                                self.t("监控任务状态", "Linked Monitor Job Status").to_string()
                            });
                        widgets::status_pill_with_hover(
                            ui,
                            self.t("监控任务状态", "Linked Monitor Job Status"),
                            colors::INFO,
                            Some(tip.as_str()),
                        );
                    }

                    // Scan still shows open count; Findings filter strip owns it.
                    widgets::status_pill(
                        ui,
                        &format!("{} {}", open_n, self.t("待处置", "Open Items Count")),
                        if open_n > 0 {
                            colors::SEV_HIGH
                        } else {
                            colors::SUCCESS
                        },
                    );
                    if total_n > 0 {
                        // v3 #585: total count readable (not /n cipher).
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {}",
                                self.t("发现总数", "Total Case Findings Count"),
                                total_n
                            ))
                                .small()
                                .color(colors::TEXT_MUTED),
                        );
                    }
                });

                if !note.is_empty() && mon_origin {
                    ui.label(
                        egui::RichText::new(format!(
                            "{}: {}",
                            self.t("案件备注", "Active History Case Notes Panel"),
                            widgets::truncate_middle(note, 64)
                        ))
                        .small()
                        .color(colors::TEXT_MUTED),
                    );
                }
            },
        );
        ui.add_space(4.0);
    }
}
