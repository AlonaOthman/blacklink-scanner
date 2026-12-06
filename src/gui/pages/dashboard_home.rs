//! Guided simple home + dashboard KPI helpers (file-size hygiene).
use eframe::egui;
use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::model::{FindingStatus, Severity};

impl App {
    pub(in super::super) fn show_dashboard_simple_home(
        &mut self,
        ui: &mut egui::Ui,
        open_n: usize,
        total_n: usize,
        crit: usize,
        high: usize,
        posture_label: &str,
        _posture_color: egui::Color32,
    ) {
        // Only non-zero / useful chips — avoid Open 0 / High+ 0/0 noise (#155).
        let high_plus = crit + high;
        let show_open = self.report.is_some() && open_n > 0;
        let show_high = self.report.is_some() && high_plus > 0;
        let show_hist = !self.case_summaries.is_empty();
        if show_open || show_high || show_hist {
            ui.horizontal(|ui| {
                if show_open {
                    widgets::kpi_tile(
                        ui,
                        self.t("待处置", "Open Items Count"),
                        &open_n.to_string(),
                        colors::SEV_HIGH,
                    );
                }
                if show_high {
                    // v3 #580: High+ value readable Crit/High (parity full Home).
                    widgets::kpi_tile(
                        ui,
                        self.t("高危+", "High+ Severity Count"),
                        // v3 #605: High+ Crit full word (not Crit cipher).
                        &format!(
                            "{} {} · {} {}",
                            self.t("严重", "Critical"),
                            crit,
                            self.t("高危", "High"),
                            high
                        ),
                        if crit > 0 {
                            colors::SEV_CRITICAL
                        } else {
                            colors::SEV_HIGH
                        },
                    );
                }
                if show_hist {
                    // v3 #207: KPI is informational only; open History via path-card More.
                    // v3 #506: shorter residual label (count carries meaning).
                    widgets::kpi_tile(
                        ui,
                        self.t("历史案件", "History Cases Count"),
                        &self.case_summaries.len().to_string(),
                        colors::ACCENT,
                    );
                }
            });
            ui.add_space(8.0);
        }

        // Primary path card — same ①②③ language as status bar / Settings Daily path.
        let exported = self.post_export_handoff && self.last_export_path.is_some();
        let export_failed = !exported && self.last_export_error.is_some();
        let step_title = if self.scanning {
            self.t("① 扫描会话状态中…", "① Scanning Session Status…")
        } else if self.report.is_none() {
            self.t("① 扫描", "① Scan")
        } else if open_n > 0 {
            self.t("② 发现", "② Findings")
        } else if exported {
            self.t("③ 导出", "③ Export")
        } else if export_failed {
            // v3 #589: export-failed step readable (not ③ Failed cipher).
            self.t("③ 导出失败", "③ Export Failed · Retry Export Status")
        } else if total_n == 0 {
            // v3 #179
            self.t("① 无待处置", "① No Open Items Yet Status")
        } else {
            self.t("③ 导出", "③ Export")
        };
        widgets::section_card(ui, step_title, |ui| {
            if self.scanning {
                // v3 #274: live scan status is muted chrome (spinner carries attention).
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label(
                        egui::RichText::new(self.t(
                            "① 扫描会话状态中…",
                            "① Scanning Session Status…",
                        ))
                        .small()
                        .color(colors::TEXT_MUTED),
                    );
                });
            } else if self.report.is_none() {
                // v3 #184/#270/#276: cold Home — ① CTA first; recipe/path fully under optional fold.
                let pure_cold = self.case_summaries.is_empty() && !self.scanning;
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("① 扫描", "① Scan"))
                                .strong()
                                .size(15.0),
                        )
                        // v3 #533: ① Scan CTA hover owns authorize recipe (not ①②③ wall).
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

                    // v3 #200/#220: F1/History recovery via ··· (① stays sole primary).
                    if !pure_cold {
                        ui.menu_button("···", |ui| {
                            if ui
                                .button(self.t("F1", "F1 Path Help Panel"))
                                .on_hover_text(self.t(
                                    "日常路径",
                                    "Daily Path Panel",
                                ))
                                .clicked()
                            {
                                self.open_shortcuts_help();
                                ui.close_menu();
                            }
                            if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                self.refresh_case_summaries();
                                self.page = WorkspacePage::History;
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #568: content-specific ··· hover (not bare More actions).
                        .on_hover_text(self.t("F1 · 历史", "F1 · History Cases Path Help Panel"));
                    }
                });
                // v3 #527: ① hover owns path map (pure cold + warm empty; no Tips fold).
            } else if open_n > 0 {
                // v3 #210/#270/#273: only ② is primary while open work remains — CTA before posture/list.
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("② 发现", "② Findings"))
                                .strong()
                                .size(15.0),
                        )
                        // v3 #523: F/B/S map on hover (Priority fold stays optional list).
                        .on_hover_text(self.t(
                            "② · F/B/S 发现分诊待处置",
                            "② · F/B/S Finding Triage Open Items Path",
                        ))
                        .clicked()
                    {
                        self.finding_status_filter = Some(crate::model::FindingStatus::Open);
                        self.page = WorkspacePage::Findings;
                    }
                });
                // v3 #506: short open residual (posture detail on hover / Findings).
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{} {} · {} {}",
                        open_n,
                        self.t("待处置", "Open Items Count"),
                        self.t("高危+", "High+ Severity Count"),
                        crit + high,
                    ))
                    .small()
                    .color(colors::TEXT_MUTED),
                )
                .on_hover_text(posture_label);
                // v3 #210/#220: ① rescan recovery via ···.
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                            self.page = WorkspacePage::Scan;
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: open-work recovery is rescan.
                    .on_hover_text(self.t("① 扫描", "① Scan Path"));
                });
                // v3 #506: priority list + path tip under one default-closed fold
                // so ② Findings CTA stays the only strong control.
                ui.add_space(4.0);
                let top = self.priority_open_findings(3);
                if !top.is_empty() {
                    egui::CollapsingHeader::new(self.t("优先待处置", "Priority Open Items Panel"))
                        .default_open(false)
                        .show(ui, |ui| {
                            for item in top {
                                let row = format!(
                                    "[{}] {}",
                                    self.severity_display_name(&item.severity),
                                    item.domain
                                );
                                if ui.selectable_label(false, row).clicked() {
                                    if let Some(report) = self.report.as_ref() {
                                        if let Some(idx) = report
                                            .suspicious_domains
                                            .iter()
                                            .position(|r| r.domain == item.domain)
                                        {
                                            self.selected_result = Some(idx);
                                        }
                                    }
                                    self.finding_status_filter =
                                        Some(crate::model::FindingStatus::Open);
                                    self.page = WorkspacePage::Findings;
                                }
                            }
                        });
                }
            } else if exported {
                // v3 #195/#197: same calm ③ success row as Findings (no path wall).
                if let Some(path) = self.last_export_path.clone() {
                    self.show_simple_export_success_actions(ui, &path);
                }
            } else if export_failed {
                // v3 #209/#272: only ③ retry primary first; error detail muted after.
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("③ 重试导出", "③ Retry Export Reports Path"))
                                .strong()
                                .size(15.0),
                        )
                        // v3 #523: recovery tip on hover (no Tips fold wall).
                        .on_hover_text(self.t(
                            "检查 reports/ 可写 · 重试 ③",
                            "Reports Writable · Retry ③ Export",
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
                if let Some(err) = self.last_export_error.clone() {
                    let short = if err.chars().count() > 100 {
                        format!("{}…", err.chars().take(100).collect::<String>())
                    } else {
                        err
                    };
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(short)
                            .small()
                            .color(colors::ERROR),
                    );
                }
                // v3 #209/#220: recovery via ···.
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                            self.page = WorkspacePage::Scan;
                            ui.close_menu();
                        }
                        if ui.button(self.t("② 发现", "② Findings")).clicked() {
                            self.page = WorkspacePage::Findings;
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: export-fail recovery map.
                    .on_hover_text(self.t("① 扫描 · ② 发现", "① Scan · ② Findings Path"));
                });
            } else {
                // v3 #179/#272: clean/triaged — ③ export primary first; status muted after.
                let clean = total_n == 0;
                // v3 #209: only ③ export is primary; ①/②/History under More.
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("③ SARIF", "③ SARIF"))
                                .strong()
                                .size(15.0),
                        )
                        // v3 #523: next-step tip on hover (③ is already the sole strong CTA).
                        .on_hover_text(if clean {
                            self.t(
                                "干净 · 下一步 ③ SARIF 路径",
                                "Clean · Next ③ Export SARIF Path",
                            )
                        } else {
                            self.t(
                                "已分诊 · 下一步 ③ SARIF 路径",
                                "Finding Triage Complete · Next ③ Export SARIF Path",
                            )
                        })
                        .clicked()
                    {
                        if let Some(id) = self.active_case_id.clone() {
                            self.export_case_sarif(&id);
                        } else {
                            self.export_sarif();
                        }
                    }
                });
                // v3 #209/#220: recovery via ··· (no peer Tips fold).
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("① 扫描", "① Scan")).clicked() {
                            self.page = WorkspacePage::Scan;
                            ui.close_menu();
                        }
                        if clean {
                            if ui.button(self.t("② 发现", "② Findings")).clicked() {
                                self.page = WorkspacePage::Findings;
                                ui.close_menu();
                            }
                        }
                        if ui.button(self.t("历史案件", "History Cases")).clicked() {
                            self.refresh_case_summaries();
                            self.page = WorkspacePage::History;
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: clean/triaged secondary map.
                    .on_hover_text(self.t("① · ② · 历史", "① Scan · ② Findings · History Path"));
                });
            }
        });
        // Quiet SOC unlock: only after a successful handoff, not during daily triage.
        // v3 #528: export success CTA owns next step (no full-console Tips fold wall).
        let _ = (exported, total_n);

        // No second empty-state card: "What to do now" already owns first-run CTA.
        let _ = total_n;
    }
    pub(in super::super) fn count_open_by_severity(&self, severity: Severity) -> usize {
        self.report
            .as_ref()
            .map(|r| {
                r.suspicious_domains
                    .iter()
                    .filter(|f| {
                        matches!(f.status, FindingStatus::Open) && f.severity == severity
                    })
                    .count()
            })
            .unwrap_or(0)
    }
    pub(in super::super) fn count_open_with(&self, pred: impl Fn(&crate::model::DetectionResult) -> bool) -> usize {
        self.report
            .as_ref()
            .map(|r| {
                r.suspicious_domains
                    .iter()
                    .filter(|f| matches!(f.status, FindingStatus::Open) && pred(f))
                    .count()
            })
            .unwrap_or(0)
    }
    pub(in super::super) fn priority_open_findings(&self, limit: usize) -> Vec<PriorityFinding> {
        let Some(report) = self.report.as_ref() else {
            return Vec::new();
        };
        let mut idxs: Vec<usize> = report
            .suspicious_domains
            .iter()
            .enumerate()
            .filter(|(_, f)| matches!(f.status, FindingStatus::Open))
            .map(|(i, _)| i)
            .collect();
        idxs.sort_by(|&a, &b| {
            let fa = &report.suspicious_domains[a];
            let fb = &report.suspicious_domains[b];
            let score = |f: &crate::model::DetectionResult| {
                (f.has_injection_occurrence() as u8) * 2 + (f.has_hidden_occurrence() as u8)
            };
            score(fb)
                .cmp(&score(fa))
                .then_with(|| fb.severity.cmp(&fa.severity))
                .then_with(|| fb.confidence_score.cmp(&fa.confidence_score))
        });
        idxs.into_iter()
            .take(limit)
            .map(|i| {
                let f = &report.suspicious_domains[i];
                PriorityFinding {
                    index: i,
                    domain: f.domain.clone(),
                    severity: f.severity.clone(),
                    hidden: f.has_hidden_occurrence(),
                    injection: f.has_injection_occurrence(),
                }
            })
            .collect()
    }

    /// Apply recommended IR Detection-as-Data packs (web compromise extract + URL heuristics).
    pub(in super::super) fn apply_recommended_ir_packs(&mut self) {
        self.extract_pack_paths =
            "examples/extract-packs/web-compromise-sinks.json".to_string();
        self.heuristic_pack_paths =
            "examples/heuristic-packs/ir-url-indicators.json".to_string();
    }
    #[allow(dead_code)] // kept for optional page call-sites; prefer widgets::kpi_tile
    pub(in super::super) fn kpi_card(&self, ui: &mut egui::Ui, title: &str, value: String) {
        // Keep for call-site compatibility; prefer widgets::kpi_tile in new UI.
        widgets::kpi_tile(ui, title, &value, colors::ACCENT);
    }
}
pub(in super::super) struct PriorityFinding {
    pub(in super::super) index: usize,
    pub(in super::super) domain: String,
    pub(in super::super) severity: Severity,
    pub(in super::super) hidden: bool,
    pub(in super::super) injection: bool,
}
