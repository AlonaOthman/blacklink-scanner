//! Findings duty strip + two-pane queue/evidence (CLI case findings parity).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, Language};
use crate::model::*;

impl App {
    pub(in super::super) fn show_findings_queue_and_evidence(
        &mut self,
        ui: &mut egui::Ui,
        report: &ScanReport,
    ) {
        let indices = self.filtered_finding_indices();
        // Duty strip: open / hidden / injection counts for current filter (CLI Place column parity).
        {
            let mut open_n = 0usize;
            let mut hidden_n = 0usize;
            let mut inject_n = 0usize;
            let mut crit_n = 0usize;
            let mut high_n = 0usize;
            for idx in &indices {
                if let Some(f) = report.suspicious_domains.get(*idx) {
                    if matches!(f.status, FindingStatus::Open) {
                        open_n += 1;
                    }
                    if f.has_hidden_occurrence() {
                        hidden_n += 1;
                    }
                    if f.has_injection_occurrence() {
                        inject_n += 1;
                    }
                    match f.severity {
                        Severity::Critical => crit_n += 1,
                        Severity::High => high_n += 1,
                        _ => {}
                    }
                }
            }
            if self.ui_simple {
                // v3 #195: filter strip owns open count; skip extra queue chrome during triage.
                // Only surface a calm "done" note when the current filter has no open rows.
                if open_n == 0 && !indices.is_empty() {
                    ui.label(
                        // v3 #410: calm done note when open queue is empty.
                        egui::RichText::new(self.t(
                            "队列已分诊状态",
                            "Queue Done Status",
                        ))
                        .small()
                        .color(colors::SUCCESS),
                    );
                    ui.add_space(2.0);
                }
            } else {
                // v3 #276: open + filtered stay primary; density/severity/IOC under optional fold.
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "{}: {}",
                        self.t("已筛选发现", "Filtered Findings Count"),
                        indices.len()
                    ));
                    ui.separator();
                    ui.colored_label(
                        colors::SEV_HIGH,
                        format!("{} {}", open_n, self.t("待处置", "Open Items Count")),
                    );
                });
                // v3 #410: density fold title readable.
                egui::CollapsingHeader::new(self.t(
                    "密度 · 严重度",
                    "Density · Severity Panel",
                ))
                .default_open(false)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            colors::WARNING,
                            format!("{} {}", hidden_n, self.t("隐蔽命中", "Hidden Evidence Hits Count")),
                        );
                        ui.colored_label(
                            colors::BUSY,
                            format!("{} {}", inject_n, self.t("脚本命中", "Script Evidence Hits Count")),
                        );
                        ui.separator();
                        // v3 #602: severity counts readable (not Critical:n cipher).
                        ui.colored_label(
                            colors::SEV_CRITICAL,
                            format!("{} {}", self.t("危急", "Critical"), crit_n),
                        );
                        ui.colored_label(
                            colors::SEV_HIGH,
                            format!("{} {}", self.t("高危", "High"), high_n),
                        );
                        ui.separator();
                        ui.weak(crate::i18n::tr(
                            if matches!(self.language, Language::Zh) {
                                crate::i18n::Lang::Zh
                            } else {
                                crate::i18n::Lang::En
                            },
                            "cli.parity.iocs",
                        ));
                    });
                });
            }
            ui.add_space(4.0);
        }
        ui.columns(2, |cols| {
            // Left: queue
            cols[0].set_width(widgets::FINDINGS_QUEUE_WIDTH);
            cols[0].set_min_width(widgets::FINDINGS_QUEUE_WIDTH);
            egui::ScrollArea::vertical()
                .id_salt("findings_queue")
                .show(&mut cols[0], |ui| {
                    if indices.is_empty() {
                        ui.colored_label(
                            egui::Color32::GRAY,
                            self.t("无匹配 · 清筛选", "No Matching Findings Items · Clear Filters Action"),
                        );
                        ui.label(self.t(
                            "清筛选看更多",
                            "Clear Finding Filters for More Action",
                        ));
                        if ui.button(self.t("清除筛选", "Clear Finding Filters Action")).clicked() {
                            self.finding_status_filter = None;
                            self.finding_hidden_only = false;
                            self.finding_injection_only = false;
                            self.finding_source_tag.clear();
                            self.finding_min_severity = None;
                            self.finding_search.clear();
                        }
                        return;
                    }
                    for &idx in &indices {
                        let result = &report.suspicious_domains[idx];
                        let selected = self.selected_result == Some(idx);
                        let mut checked = self.finding_checked.contains(&idx);
                        let sev_color = widgets::severity_color(&result.severity);
                        let stroke = if selected {
                            egui::Stroke::new(1.5_f32, colors::ACCENT)
                        } else {
                            egui::Stroke::new(1.0_f32, colors::BORDER)
                        };
                        let fill = if selected {
                            colors::BG_HOVER
                        } else {
                            colors::BG_ELEVATED
                        };
                        let response = egui::Frame::group(ui.style())
                            .fill(fill)
                            .stroke(stroke)
                            .rounding(egui::Rounding::same(4.0_f32))
                            .inner_margin(egui::Margin::symmetric(8.0_f32, 6.0_f32))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut checked, "").changed() {
                                        if checked {
                                            self.finding_checked.insert(idx);
                                        } else {
                                            self.finding_checked.remove(&idx);
                                        }
                                    }
                                    widgets::status_pill(
                                        ui,
                                        self.severity_display_name(&result.severity),
                                        sev_color,
                                    );
                                    widgets::status_pill(
                                        ui,
                                        self.status_display_name(&result.status),
                                        match result.status {
                                            FindingStatus::Open => colors::SEV_HIGH,
                                            FindingStatus::Confirmed => colors::ERROR,
                                            FindingStatus::FalsePositive => colors::TEXT_MUTED,
                                            FindingStatus::Suppressed => colors::WARNING,
                                        },
                                    );
                                    if result.has_hidden_occurrence() {
                                        widgets::status_pill(
                                            ui,
                                            self.t("隐蔽命中", "Hidden Evidence Hits Count"),
                                            colors::WARNING,
                                        );
                                    }
                                    if result.has_injection_occurrence() {
                                        widgets::status_pill(
                                            ui,
                                            self.t("注入命中", "Injection Evidence Hits Count"),
                                            colors::BUSY,
                                        );
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(widgets::truncate_middle(
                                            &result.domain,
                                            42,
                                        ))
                                        .strong()
                                        .color(colors::TEXT),
                                    );
                                    // v3 #575: queue row metrics readable (not n= cipher).
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}% · {} {}",
                                            result.confidence_score,
                                            result.occurrences.len(),
                                            self.t("证据命中", "Evidence Hit Count")
                                        ))
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(
                                            self.threat_type_display_name(&result.threat_type),
                                        )
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                    );
                                    let chips = result.evidence_tag_chip_line_localized(
                                        matches!(self.language, Language::Zh),
                                    );
                                    if !chips.is_empty() {
                                        ui.label(
                                            egui::RichText::new(widgets::truncate_middle(
                                                &chips, 36,
                                            ))
                                            .small()
                                            .color(colors::TEXT_FAINT),
                                        );
                                    }
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if response.clicked() {
                            if self.selected_result != Some(idx) {
                                self.findings_timeline_expanded = false;
                            }
                            self.selected_result = Some(idx);
                        }
                        ui.add_space(4.0);
                    }

                });

            // Right: evidence + triage actions
            egui::ScrollArea::vertical()
                .id_salt("findings_evidence")
                .show(&mut cols[1], |ui| {
                    self.show_findings_evidence_pane(ui, &report, &indices);
                });
        });
    }
}
