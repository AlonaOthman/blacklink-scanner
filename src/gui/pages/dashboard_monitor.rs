//! Dashboard continuous monitoring posture card (split for file-size hygiene).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};

impl App {
    pub(in super::super) fn show_dashboard_monitor_posture(&mut self, ui: &mut egui::Ui) {
        // Body only — Dashboard full mode wraps with CollapsingHeader (#169).
        let mon_summary = crate::monitor::MonitorStore::open_default()
            .ok()
            .and_then(|store| store.list(32).ok());
        let jobs = mon_summary.unwrap_or_default();
        let total = jobs.len();
        let active = jobs
            .iter()
            .filter(|j| matches!(j.status, crate::monitor::MonitorJobStatus::Active))
            .count();
        let unauthorized = jobs.iter().filter(|j| !j.i_am_authorized).count();
        let with_case = jobs.iter().filter(|j| j.last_case_id.is_some()).count();
        let error_n = jobs
            .iter()
            .filter(|j| matches!(j.status, crate::monitor::MonitorJobStatus::Error))
            .count();

        ui.horizontal_wrapped(|ui| {
            if total > 0 {
                widgets::kpi_tile(
                    ui,
                    self.t("监控任务", "Monitor Jobs Count"),
                    &total.to_string(),
                    colors::ACCENT,
                );
            }
            if active > 0 {
                widgets::kpi_tile(
                    ui,
                    self.t("运行中任务", "Running Monitor Jobs Count"),
                    &active.to_string(),
                    colors::SUCCESS,
                );
            }
            if unauthorized > 0 {
                // v3 #588: unauthorized KPI full word (not No auth cipher).
                widgets::kpi_tile(
                    ui,
                    self.t("未授权任务", "Unauthorized Monitor Jobs Count"),
                    &unauthorized.to_string(),
                    colors::WARNING,
                );
            }
            if with_case > 0 {
                widgets::kpi_tile(
                    ui,
                    self.t("关联案件", "Linked History Cases Count"),
                    &with_case.to_string(),
                    colors::INFO,
                );
            }
            if error_n > 0 {
                // v3 #588: error KPI parity job status Error (not Failed cipher).
                widgets::kpi_tile(
                    ui,
                    self.t("任务异常", "Monitor Job Errors Count"),
                    &error_n.to_string(),
                    colors::SEV_HIGH,
                );
            }
        });

        if total > 0 {
            // v3 #254/#267: job list first (list stays primary).
            // v3 #543: readable job lines (not dense id|status|a|c wall).
            for job in jobs.iter().take(3) {
                // v3 #588: auth/case daily language (not Auth OK / No auth / no case cipher).
                let auth = if job.i_am_authorized {
                    self.t("已授权状态", "Monitor Job Authorized Status")
                } else {
                    self.t("未授权任务", "Unauthorized Monitor Jobs Count")
                };
                let case_s = job
                    .last_case_id
                    .as_deref()
                    .map(|c| widgets::truncate_middle(c, 14))
                    .unwrap_or_else(|| self.t("无关联案件状态", "No Linked History Case Yet Status").to_string());
                // v3 #578: monitor status daily language (not raw active/paused/error).
                let status_label = match job.status {
                    crate::monitor::MonitorJobStatus::Active => self.t("运行中状态", "Running Monitor Job Status"),
                    crate::monitor::MonitorJobStatus::Paused => self.t("已暂停状态", "Monitor Job Paused Status"),
                    crate::monitor::MonitorJobStatus::Error => self.t("任务异常状态", "Monitor Job Faulted Status"),
                };
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} · {} · {}",
                        widgets::truncate_middle(&job.id, 10),
                        status_label,
                        auth,
                        case_s
                    ))
                    .small()
                    .color(colors::TEXT_MUTED),
                );
            }
        }

        ui.add_space(4.0);
        // v3 #205/#270: one strong primary by state first; education after CTA.
        ui.horizontal_wrapped(|ui| {
            if unauthorized > 0 {
                // v3 #543: unauthorized monitor jobs → ① auth path.
                if ui
                    .button(
                        egui::RichText::new(self.t("先 ①", "Start ①"))
                            .strong(),
                    )
                    .on_hover_text(self.t(
                        "① 授权 → URL → 扫描",
                        "① authorize → URL → Scan",
                    ))
                    .clicked()
                {
                    self.page = WorkspacePage::Scan;
                    self.scan_focus_auth = true;
                }
            } else if ui
                .button(
                    egui::RichText::new(self.t("添加监控", "Add Monitor Job Action")).strong(),
                )
                .on_hover_text(self.t(
                    "设置 · 添加监控任务",
                    "Settings · Add Monitor Job Panel",
                ))
                .clicked()
            {
                self.page = WorkspacePage::Settings;
            }
        });
        // v3 #205/#223: refresh/tick/History via ··· (one strong primary above).
        ui.horizontal(|ui| {
            ui.menu_button("···", |ui| {
                if ui.button(self.t("刷新任务", "Refresh Scheduled Monitor Jobs Action")).clicked() {
                    self.refresh_monitor_jobs();
                    ui.close_menu();
                }
                if ui
                    .button(self.t("立即检查", "Run Scheduled Monitor Check Action"))
                    .on_hover_text(self.t(
                        "运行到期检查提示",
                        "Run Due Monitor Checks Hint",
                    ))
                    .clicked()
                {
                    self.run_monitor_tick_from_ui();
                    ui.close_menu();
                }
                if with_case > 0
                    && ui.button(self.t("历史案件", "History Cases")).clicked()
                {
                    self.refresh_case_summaries();
                    self.history_monitor_origin_only = true;
                    self.page = WorkspacePage::History;
                    ui.close_menu();
                }
                if unauthorized > 0 {
                    if ui.button(self.t("监控设置", "Monitor Job Settings Panel")).clicked() {
                        self.page = WorkspacePage::Settings;
                        ui.close_menu();
                    }
                }
            })
            .response
            // v3 #527: monitor tip on ··· hover (no Tips fold wall).
            .on_hover_text(if total == 0 {
                self.t(
                    "暂无任务状态 · 去设置",
                    "No Monitor Jobs Yet Status · Open Settings Path",
                )
            } else if unauthorized > 0 {
                self.t(
                    "有任务未授权状态 · 先 ①",
                    "Monitor Jobs Need Authorization Status · Start ① Path",
                )
            } else {
                // v3 #568: default monitor ··· names contents.
                self.t("刷新 · 检查", "Refresh Monitor Jobs · Run Check Action")
            });
        });
        // v3 #527: ··· hover owns monitor education (no Tips fold).
    }
}
