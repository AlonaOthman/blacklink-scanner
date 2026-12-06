//! Global keyboard shortcuts for the analyst workspace chrome.
use eframe::egui;

use super::super::{App, WorkspacePage};
use crate::model::FindingStatus;

impl App {
    pub(in super::super) fn handle_global_shortcuts(&mut self, ctx: &egui::Context) {
        let wants_text = ctx.wants_keyboard_input();
        let modifiers = ctx.input(|i| i.modifiers);
        if !wants_text {
            // F1 / ? : shortcut map & onboarding help
            let open_help = ctx.input(|i| {
                i.key_pressed(egui::Key::F1) || (i.key_pressed(egui::Key::Slash) && modifiers.shift)
            });
            if open_help {
                self.open_shortcuts_help();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                if self.welcome_open {
                    self.dismiss_welcome(self.ui_simple);
                } else if self.help_window_open {
                    self.help_window_open = false;
                }
            }

            // L / Ctrl+L: toggle log side panel (progressive disclosure).
            // Plain L skipped on Findings to avoid colliding with future triage binds.
            let on_findings = matches!(self.page, WorkspacePage::Findings);
            let pressed_l = ctx.input(|i| i.key_pressed(egui::Key::L));
            let toggle_log = pressed_l
                && ((modifiers.ctrl && !modifiers.alt)
                    || (!modifiers.ctrl && !modifiers.alt && !modifiers.shift && !on_findings));
            if toggle_log {
                self.show_log_panel = !self.show_log_panel;
                        self.persist_gui_prefs();
            }
            // Ctrl+, : Settings (enterprise desktop convention; always available)
            if modifiers.ctrl && !modifiers.alt && ctx.input(|i| i.key_pressed(egui::Key::Comma)) {
                self.page = WorkspacePage::Settings;
            }

            // Ctrl+Shift+E : export SARIF when a report is loaded (SOC pipeline handoff)
            if modifiers.ctrl
                && modifiers.shift
                && !modifiers.alt
                && ctx.input(|i| i.key_pressed(egui::Key::E))
            {
                if self.report.is_some() {
                    self.export_sarif();
                } else {
                    self.note_export_warn(self.t(
                        "无报告 · 先 ①",
                        "No Report · Start ① Path",
                    ));
                }
            }

            // Number keys: workspace navigation (analyst muscle memory)
            // v3 #172: guided simple keeps 4–7 locked until first scan/case work.
            if !modifiers.ctrl && !modifiers.alt && !modifiers.shift {
                let unlocked = self.guided_path_unlocked();
                if ctx.input(|i| i.key_pressed(egui::Key::Num1)) {
                    self.page = WorkspacePage::Dashboard;
                } else if ctx.input(|i| i.key_pressed(egui::Key::Num2)) {
                    self.page = WorkspacePage::Scan;
                    if self.ui_simple && !self.authorization_acknowledged {
                        self.scan_focus_auth = true;
                    }
                } else if ctx.input(|i| i.key_pressed(egui::Key::Num3)) {
                    if unlocked || !self.ui_simple {
                        self.page = WorkspacePage::Findings;
                    } else {
                        self.set_status(
                            super::super::super::theme::StatusLevel::Info,
                            self.t(
                                "先 ①，再 ②",
                                "Start ① Path, Then ② Findings Path",
                            )
                            .to_string(),
                        );
                        self.page = WorkspacePage::Scan;
                    }
                } else if ctx.input(|i| i.key_pressed(egui::Key::Num4)) {
                    if unlocked || !self.ui_simple {
                        self.page = WorkspacePage::Inventory;
                    } else {
                        self.set_status(
                            super::super::super::theme::StatusLevel::Info,
                            self.t(
                                "先 ①",
                                "Start ① Path",
                            )
                            .to_string(),
                        );
                    }
                } else if ctx.input(|i| i.key_pressed(egui::Key::Num5)) {
                    if unlocked || !self.ui_simple {
                        self.page = WorkspacePage::Intel;
                    } else {
                        self.set_status(
                            super::super::super::theme::StatusLevel::Info,
                            self.t(
                                "先 ①",
                                "Start ① Path",
                            )
                            .to_string(),
                        );
                    }
                } else if ctx.input(|i| i.key_pressed(egui::Key::Num6)) {
                    if unlocked || !self.ui_simple {
                        self.refresh_case_summaries();
                        self.page = WorkspacePage::History;
                    } else {
                        self.set_status(
                            super::super::super::theme::StatusLevel::Info,
                            self.t(
                                "先 ①",
                                "Start ① Path",
                            )
                            .to_string(),
                        );
                    }
                } else if ctx.input(|i| i.key_pressed(egui::Key::Num7)) {
                    self.page = WorkspacePage::Settings;
                }
            }

            // Findings triage + queue navigation
            if matches!(self.page, WorkspacePage::Findings) && !modifiers.ctrl && !modifiers.alt {
                let pressed_f = ctx.input(|i| i.key_pressed(egui::Key::F));
                let pressed_b = ctx.input(|i| i.key_pressed(egui::Key::B));
                let pressed_s = ctx.input(|i| i.key_pressed(egui::Key::S));
                let pressed_o = ctx.input(|i| i.key_pressed(egui::Key::O));
                let pressed_n = ctx.input(|i| i.key_pressed(egui::Key::N));
                let pressed_p = ctx.input(|i| i.key_pressed(egui::Key::P));
                let pressed_j = ctx.input(|i| i.key_pressed(egui::Key::J));
                let pressed_k = ctx.input(|i| i.key_pressed(egui::Key::K));
                let pressed_a = ctx.input(|i| i.key_pressed(egui::Key::A));
                let pressed_c = ctx.input(|i| i.key_pressed(egui::Key::C));
                let pressed_y = ctx.input(|i| i.key_pressed(egui::Key::Y));
                let pressed_d = ctx.input(|i| i.key_pressed(egui::Key::D));
                let pressed_u = ctx.input(|i| i.key_pressed(egui::Key::U));
                let shift = modifiers.shift;
                if pressed_a && !shift {
                    self.select_visible_findings();
                } else if pressed_c && !shift {
                    // C: copy filtered IOCs (CLI case iocs parity)
                    self.copy_filtered_iocs(false);
                } else if pressed_y && !shift {
                    // Y: copy checked IOCs when present, else filtered
                    self.copy_filtered_iocs(true);
                } else if pressed_d && !shift {
                    // D: copy selected finding domain
                    self.copy_selected_domain();
                } else if pressed_u && !shift {
                    // U: copy selected finding primary URL
                    self.copy_selected_url();
                } else if pressed_f {
                    self.apply_triage(FindingStatus::Confirmed);
                } else if pressed_b {
                    self.apply_triage(FindingStatus::FalsePositive);
                } else if pressed_s {
                    self.apply_triage(FindingStatus::Suppressed);
                } else if pressed_o {
                    self.apply_triage(FindingStatus::Open);
                } else if pressed_n || pressed_j {
                    self.select_finding_delta(1);
                } else if pressed_p || pressed_k {
                    self.select_finding_delta(-1);
                }
            }
        }

    }
}
