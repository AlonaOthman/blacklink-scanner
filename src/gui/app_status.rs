//! Status bar, logs, and small UI helpers (file-size hygiene for app.rs).
use eframe::egui;
use super::{App, Language};

impl App {
    pub(super) fn select_finding_delta(&mut self, delta: isize) {
        let indices = self.filtered_finding_indices();
        if indices.is_empty() {
            return;
        }
        let current = self
            .selected_result
            .and_then(|cur| indices.iter().position(|i| *i == cur));
        let len = indices.len() as isize;
        let next_pos = match current {
            Some(p) => (p as isize + delta).rem_euclid(len) as usize,
            None => 0,
        };
        self.selected_result = Some(indices[next_pos]);
    }


    pub(super) fn live_elapsed_secs(&self) -> f64 {
        self.scan_elapsed_base_secs
            + self
                .scan_elapsed_started_at
                .map(|started_at| started_at.elapsed().as_secs_f64())
                .unwrap_or(0.0)
    }

    pub(super) fn live_scan_status_message(&self, elapsed_secs: f64) -> String {
        if self.scan_stop_requested {
            return match self.language {
                Language::Zh => format!(
                    "停止扫描运行时状态… {:.1}s",
                    elapsed_secs
                ),
                Language::En => format!("Stopping Scan Session Runtime Status… {:.1}s", elapsed_secs),
            };
        }

        // v3 #537: simple status is short next-action chrome (no URL wall);
        // full keeps queue + compact URL for analyst feedback.
        if self.ui_simple {
            // v3 #601: queue word readable (not 队/q cipher).
            return match self.language {
                Language::Zh => format!(
                    "① 扫描会话状态中… {:.1}s · 队列计数 {}",
                    elapsed_secs, self.last_scan_queue_len
                ),
                Language::En => format!(
                    "① Scanning Session Status… {:.1}s · Queue Length Count {}",
                    elapsed_secs, self.last_scan_queue_len
                ),
            };
        }

        let current = if self.last_scan_request_url.is_empty() {
            self.t(
                "准备扫描运行时状态…",
                "Preparing Scan Session Runtime Status…",
            )
            .to_string()
        } else {
            self.last_scan_request_url.clone()
        };

        // v3 #601: full live status queue readable (not 队/q cipher).
        match self.language {
            Language::Zh => format!(
                "① 扫描会话状态中… {:.1}s · 队列计数 {} · {}",
                elapsed_secs, self.last_scan_queue_len, current
            ),
            Language::En => format!(
                "① Scanning Session Status… {:.1}s · Queue Length Count {} · {}",
                elapsed_secs, self.last_scan_queue_len, current
            ),
        }
    }

    pub(super) fn add_log(&mut self, msg: String) {
        let timestamp = chrono::Local::now().format("%H:%M:%S");
        self.logs.push(format!("[{}] {}", timestamp, msg));
        // Cap + bulk drain (O(n) remove(0) is expensive at 1000).
        // v3 #181: guided simple keeps a shorter ring for scannable side panel.
        let max_logs = if self.ui_simple {
            crate::resource::MAX_GUI_LOG_LINES_SIMPLE
        } else {
            crate::resource::MAX_GUI_LOG_LINES
        };
        if self.logs.len() > max_logs {
            let drop_n = self.logs.len() - max_logs;
            self.logs.drain(0..drop_n);
        }
    }

    /// Copy last N log lines to clipboard (support handoff).
    pub(super) fn copy_recent_logs(&mut self, ui: &egui::Ui, n: usize) {
        if self.logs.is_empty() {
            self.set_status(
                super::super::theme::StatusLevel::Info,
                self.t("暂无日志状态", "No Event Log Side Panel Lines Yet Status").to_string(),
            );
            return;
        }
        let start = self.logs.len().saturating_sub(n);
        let body = self.logs[start..].join("\n");
        ui.ctx().copy_text(body);
        self.set_status(
            super::super::theme::StatusLevel::Success,
            self.t("日志已复制状态", "Event Log Side Panel Lines Copied Status").to_string(),
        );
    }

    /// Set status bar text + semantic level (enterprise analyst feedback).
    pub(crate) fn set_status(&mut self, level: super::super::theme::StatusLevel, msg: impl Into<String>) {
        self.status_level = level;
        self.status_message = msg.into();
    }

    pub(super) fn copyable_url(&self, ui: &mut egui::Ui, label: &str, url: &str) {
        if url.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(label);
            let response = ui.link(url);
            if response.clicked() {
                ui.ctx().copy_text(url.to_string());
            }
            response.on_hover_text(self.t(
                "复制链接 URL",
                "Copy Link URL Action",
            ));
        });
    }

    pub(super) fn left_wrapped_text(&self, ui: &mut egui::Ui, text: impl Into<String>) {
        let width = ui.available_width();
        ui.allocate_ui_with_layout(
            egui::vec2(width, 0.0),
            egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true),
            |ui| {
                ui.add(egui::Label::new(text.into()).wrap());
            },
        );
    }

    /// Guided simple progressive unlock: secondary chrome after first scan/case work.
    pub(crate) fn guided_path_unlocked(&self) -> bool {
        if !self.ui_simple {
            return true;
        }
        self.report.is_some()
            || self.scanning
            || self.active_case_id.is_some()
            || !self.case_summaries.is_empty()
    }

    /// v3 #173: one-shot log + status when secondary tools unlock.
    pub(crate) fn maybe_note_guided_unlock(&mut self) {
        if !self.ui_simple || self.guided_unlock_tip_shown {
            return;
        }
        if !self.guided_path_unlocked() {
            return;
        }
        self.guided_unlock_tip_shown = true;
        let msg = self.t(
            "已解锁状态：概览/②/主机/规则/历史",
            "Unlocked: Overview/②/Hosts/Rules/History Status",
        );
        self.add_log(msg.to_string());
        self.set_status(super::super::theme::StatusLevel::Info, msg);
    }
}
