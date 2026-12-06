//! Pipeline stage strip + peel budget diagnostics (CLI stage / extract parity).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::App;
use crate::model::ScanStage;

impl App {
    pub(in super::super) fn show_pipeline(&self, ui: &mut egui::Ui) {
        let stages = [
            ScanStage::Discover,
            ScanStage::Crawl,
            ScanStage::Match,
            ScanStage::Verify,
            ScanStage::Report,
            ScanStage::Finished,
        ];
        let order = |s: ScanStage| match s {
            ScanStage::Queued => 0,
            ScanStage::Discover => 1,
            ScanStage::Crawl => 2,
            ScanStage::Match => 3,
            ScanStage::Verify => 4,
            ScanStage::Report => 5,
            ScanStage::Finished => 6,
            ScanStage::Cancelled => 7,
        };
        let current = order(self.pipeline_stage);
        ui.horizontal_wrapped(|ui| {
            for (i, stage) in stages.iter().enumerate() {
                let stage_ord = order(*stage);
                let reached = current >= stage_ord;
                let active = self.pipeline_stage == *stage
                    || (matches!(self.pipeline_stage, ScanStage::Queued)
                        && *stage == ScanStage::Discover
                        && self.scanning);
                let (fill, stroke, text_color) = if active {
                    (
                        egui::Color32::from_rgba_unmultiplied(
                            colors::ACCENT.r(),
                            colors::ACCENT.g(),
                            colors::ACCENT.b(),
                            40,
                        ),
                        colors::ACCENT,
                        colors::TEXT,
                    )
                } else if reached {
                    (
                        egui::Color32::from_rgba_unmultiplied(
                            colors::SUCCESS.r(),
                            colors::SUCCESS.g(),
                            colors::SUCCESS.b(),
                            28,
                        ),
                        colors::SUCCESS,
                        colors::TEXT,
                    )
                } else {
                    (colors::BG_ELEVATED, colors::BORDER, colors::TEXT_FAINT)
                };
                egui::Frame::none()
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0_f32, stroke))
                    .rounding(egui::Rounding::same(4.0_f32))
                    .inner_margin(egui::Margin::symmetric(6.0_f32, 2.0_f32))
                    .show(ui, |ui| {
                        // v3 #574/#582: stage chips via shared helper.
                        let stage_label = self.pipeline_stage_chip_label(*stage);
                        let label = if active {
                            egui::RichText::new(stage_label).strong().color(text_color)
                        } else {
                            egui::RichText::new(stage_label).small().color(text_color)
                        };
                        ui.label(label);
                    });
                if i + 1 < stages.len() {
                    ui.label(egui::RichText::new("→").color(colors::TEXT_FAINT));
                }
            }
            if matches!(self.pipeline_stage, ScanStage::Cancelled) {
                ui.separator();
                // v3 #573: Cancel pill readable (not bare EN Cancel).
                widgets::status_pill(ui, self.t("扫描已停止状态", "Scan Session Cancelled Status"), colors::WARNING);
            }

            // Parse budget diagnostics: full console only (v3 #175 guided simple stays calm).
            // v3 #573: peel pills readable (not p/s/g/t cipher).
            if self.ui_simple {
                return;
            }
            let (peels_ran, peels_skipped) = crate::resource::peel_budget_stats();
            let (sess_ran, sess_skipped, pages_peel, pages_stop) =
                crate::resource::peel_budget_session_stats();
            if peels_ran > 0
                || peels_skipped > 0
                || sess_ran > 0
                || sess_skipped > 0
                || pages_peel > 0
            {
                ui.separator();
                let last_label = if peels_skipped > 0 {
                    format!(
                        "{} {} · {} {}",
                        peels_ran,
                        self.t("Peel 运行", "Peel Page Runs Count"),
                        peels_skipped,
                        self.t("Peel 跳过", "Peel Page Runs Skipped Count"),
                    )
                } else if peels_ran > 0 {
                    format!("{} {}", peels_ran, self.t("Peel 运行", "Peel Page Runs Count"))
                } else {
                    self.t("—", "N/A Status").to_string()
                };
                let last_color = if peels_skipped > 0 {
                    colors::WARNING
                } else {
                    colors::TEXT_MUTED
                };
                widgets::status_pill_with_hover(
                    ui,
                    &last_label,
                    last_color,
                    Some(self.t(
                        "最近页 Peel 运行/跳过",
                        "Last-Page Peel Runs/Skipped Count",
                    )),
                );

                if sess_ran > 0 || sess_skipped > 0 || pages_peel > 0 {
                    let sess_label = if sess_skipped > 0 {
                        format!(
                            "{} {} · {} {} · {} {} · {} {}",
                            sess_ran,
                            self.t("Peel 运行", "Peel Page Runs Count"),
                            sess_skipped,
                            self.t("Peel 跳过", "Peel Page Runs Skipped Count"),
                            pages_peel,
                            self.t("解析页", "Peel Parsed Pages Count"),
                            pages_stop,
                            self.t("达上限页", "Cap-Limited Peel Pages Count"),
                        )
                    } else {
                        format!(
                            "{} {} · {} {}",
                            sess_ran,
                            self.t("Peel 运行", "Peel Page Runs Count"),
                            pages_peel,
                            self.t("解析页", "Peel Parsed Pages Count"),
                        )
                    };
                    let sess_color = if sess_skipped > 0 || pages_stop > 0 {
                        colors::WARNING
                    } else {
                        colors::INFO
                    };
                    widgets::status_pill_with_hover(
                        ui,
                        &sess_label,
                        sess_color,
                        Some(self.t(
                            "本会话 Peel 预算状态",
                            "Session Peel Budget Status",
                        )),
                    );
                }
            }
        });
    }

    /// v3 #175: guided simple live scan card (pages/queue/elapsed, no peel jargon).
    pub(in super::super) fn show_scan_live_progress_simple(&self, ui: &mut egui::Ui) {
        let elapsed = self.live_elapsed_secs();
        // v3 #582: shared stage label helper (display.rs).
        let stage_label = self.pipeline_stage_label();
        // v3 #537: live card title matches dashboard Scanning language.
        widgets::section_card(
            ui,
            self.t("① 扫描会话状态中…", "① Scanning Session Status…"),
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label(
                        egui::RichText::new(format!("{stage_label} · {elapsed:.1}s")).strong(),
                    );
                });
                // v3 #275: keep stage+elapsed primary; metrics/URL/notes under one optional fold.
                if self.scan_stop_requested {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(self.t(
                            "停止扫描运行时状态…",
                            "Stopping Scan Session Runtime Status…",
                        ))
                        .small()
                        .color(colors::WARNING),
                    );
                } else {
                    egui::CollapsingHeader::new(self.t(
                        "管道细节",
                        "Pipeline Details Panel",
                    ))
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    self.t("已扫页", "Pages Scanned Count"),
                                    self.pages_scanned
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    self.t("链接数", "Links Discovered Count"),
                                    self.links_found
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    self.t("队列长度", "Queue Length Count"),
                                    self.last_scan_queue_len
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                            if self.suspicious_count > 0 {
                                ui.separator();
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} {}",
                                        self.t("可疑命中", "Suspicious Finding Hits Count"),
                                        self.suspicious_count
                                    ))
                                    .small()
                                    .color(colors::SEV_HIGH),
                                );
                            }
                        });
                        let current = if !self.current_scan_url.is_empty() {
                            self.current_scan_url.as_str()
                        } else if !self.last_scan_request_url.is_empty() {
                            self.last_scan_request_url.as_str()
                        } else {
                            ""
                        };
                        if !current.is_empty() {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    self.t("当前 URL", "Current Scan Session URL Label"),
                                    widgets::truncate_middle(current, 56)
                                ))
                                .small()
                                .monospace()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                        // v3 #526: live card owns progress; next step is ② after finish (no Tips fold).
                    });
                }
            },
        );
    }
}
