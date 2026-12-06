//! Guided simple status-bar daily path steps (① Scan → ② Findings → ③ Export).
//! Full-console status bar residual calm lives in chrome.rs (v3 #241).
use eframe::egui;

use super::super::{App, WorkspacePage};
use crate::model::FindingStatus;

impl App {
    pub(in super::super) fn show_simple_path_steps(&mut self, ui: &mut egui::Ui) {
        let open_n = self
            .report
            .as_ref()
            .map(|r| r.open_finding_count())
            .unwrap_or(0);
        let has_report = self.report.is_some();
        let exported = self.post_export_handoff && self.last_export_path.is_some();
        // 1 = scan, 2 = triage, 3 = export handoff
        let step = if !has_report || self.scanning {
            1u8
        } else if open_n > 0 {
            2
        } else {
            3
        };

        let unlocked = self.guided_path_unlocked();
        // v3 #183: cold open — only emphasize ① until first work exists.
        let cold = self.ui_simple && !unlocked && !self.scanning; // v3 #535: locked tips use Start ①

        let muted = super::super::super::theme::colors::TEXT_MUTED;
        let active = super::super::super::theme::colors::ACCENT;
        let done = super::super::super::theme::colors::SUCCESS;
        let faint = super::super::super::theme::colors::TEXT_FAINT;

        let c1 = if step == 1 {
            active
        } else if step > 1 {
            done
        } else {
            muted
        };
        let mut c2 = if step == 2 {
            active
        } else if step > 2 {
            done
        } else {
            muted
        };
        let mut c3 = if step == 3 {
            if exported {
                done
            } else {
                active
            }
        } else {
            muted
        };
        // v3 #172: before first scan, only ① is actionable chrome.
        if !unlocked {
            c2 = faint;
            c3 = faint;
        }

        // v3 #404: path-bar steps keep spaces + Findings/Export wording (#400/#402).
        let s1 = self.t("① 扫描", "① Scan");
        let s2 = self.t("② 发现", "② Findings");
        let s3 = if exported {
            self.t("③ 完成", "③ Export Done Path")
        } else {
            self.t("③ 导出", "③ Export")
        };

        // v3 #211: only the active step is strong; done/future stay normal weight.
        let r1_text = if step == 1 {
            egui::RichText::new(s1).small().strong().color(c1)
        } else {
            egui::RichText::new(s1).small().color(c1)
        };
        let r1 = ui
            .add(
                egui::Label::new(r1_text)
                .sense(egui::Sense::click()),
            )
            .on_hover_text(self.t(
                "① 授权 → URL → 扫描",
                "① authorize → URL → Scan",
            ));
        if r1.clicked() {
            self.page = WorkspacePage::Scan;
            if !self.authorization_acknowledged {
                self.scan_focus_auth = true;
            }
        }

        if cold {
            // Keep ②③ as faint map only — no competing click targets on first open.
            ui.label(egui::RichText::new("→").small().color(faint));
            ui.label(
                egui::RichText::new(s2)
                    .small()
                    .color(faint),
            )
            .on_hover_text(self.t("先 ①", "Start ① Path"));
            ui.label(egui::RichText::new("→").small().color(faint));
            ui.label(
                egui::RichText::new(s3)
                    .small()
                    .color(faint),
            )
            .on_hover_text(self.t("先 ①", "Start ① Path"));
            return;
        }

        ui.label(egui::RichText::new("→").small().color(muted));
        let r2_text = if step == 2 {
            egui::RichText::new(s2).small().strong().color(c2)
        } else {
            egui::RichText::new(s2).small().color(c2)
        };
        let r2 = ui
            .add(egui::Label::new(r2_text).sense(egui::Sense::click()))
            .on_hover_text(if unlocked {
                self.t("② · F/B/S 发现分诊", "② · F/B/S Finding Triage Path")
            } else {
                self.t("先 ①", "Start ①")
            });
        if r2.clicked() {
            // v3 #377/#378: quieter path-bar status when locked.
            if !unlocked {
                self.set_status(
                    super::super::super::theme::StatusLevel::Info,
                    self.t(
                        "先 ①",
                        "Start ①",
                    )
                    .to_string(),
                );
                self.page = WorkspacePage::Scan;
            } else if has_report {
                if open_n > 0 {
                    self.finding_status_filter = Some(FindingStatus::Open);
                }
                self.page = WorkspacePage::Findings;
            } else {
                self.set_status(
                    super::super::super::theme::StatusLevel::Info,
                    self.t(
                        "先 ①",
                        "Start ①",
                    )
                    .to_string(),
                );
                self.page = WorkspacePage::Scan;
            }
        }
        ui.label(egui::RichText::new("→").small().color(muted));
        let r3_text = if step == 3 {
            egui::RichText::new(s3).small().strong().color(c3)
        } else {
            egui::RichText::new(s3).small().color(c3)
        };
        let r3 = ui
            .add(egui::Label::new(r3_text).sense(egui::Sense::click()))
            .on_hover_text(if unlocked {
                self.t(
                    "③ SARIF · 然后 ①",
                    "③ SARIF · Then ① Next Path",
                )
            } else {
                self.t("先 ①", "Start ①")
            });
        if r3.clicked() {
            if !unlocked {
                self.set_status(
                    super::super::super::theme::StatusLevel::Info,
                    self.t(
                        "先完成 ①+②",
                        "Finish ①+② First Status",
                    )
                    .to_string(),
                );
                self.page = WorkspacePage::Scan;
            } else if has_report {
                self.page = WorkspacePage::Findings;
                // Open filter only when still triaging; export CTA shows when open=0.
                if open_n > 0 {
                    self.finding_status_filter = Some(FindingStatus::Open);
                }
            } else {
                self.set_status(
                    super::super::super::theme::StatusLevel::Info,
                    self.t(
                        "先完成 ①+②",
                        "Finish ①+② First Status",
                    )
                    .to_string(),
                );
                self.page = WorkspacePage::Scan;
            }
        }
    }
}
