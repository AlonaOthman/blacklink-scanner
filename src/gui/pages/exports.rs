//! Export tipsers used by workspace pages.
use eframe::egui;
use super::super::super::theme::{colors, StatusLevel};
use super::super::super::widgets;
use super::super::{App, Language, WorkspacePage};
use crate::case_store::CaseStore;
use crate::model::ScanReport;
use crate::report;

impl App {
    pub(in super::super) fn note_export_ok(&mut self, label: &str, path: &str) {
        self.last_export_path = Some(path.to_string());
        self.last_export_error = None;
        let file_name = std::path::Path::new(path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(path);
        // v3 #544: success status names next ① for simple + full.
        let msg = format!("{label} · {file_name} · ① Scan Path");
        self.set_status(StatusLevel::Success, msg.clone());
        self.add_log(format!("{label}: {path}"));
        self.post_export_handoff = true;
    }

    pub(in super::super) fn note_export_err(&mut self, label: &str, err: impl std::fmt::Display) {
        // v3 #405: simple status keeps ③ so operators see export step failed.
        // v3 #544: both modes keep ③ in failed export status.
        let msg = format!("③ Export Path · {label}: {err}");
        self.set_status(StatusLevel::Error, msg.clone());
        self.add_log(msg.clone());
        self.last_export_error = Some(msg);
        // Failed export is not a successful handoff.
        self.post_export_handoff = false;
    }

    pub(in super::super) fn note_export_warn(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        self.set_status(StatusLevel::Warning, msg.clone());
        self.add_log(msg);
    }

    /// v3 #195/#208: guided-simple ③ success row — one primary next step, not a button wall.
    /// Primary: ① Scan next (#536). Folder + Copy path under ··· menu (#221).
    pub(in super::super) fn show_simple_export_success_actions(
        &mut self,
        ui: &mut egui::Ui,
        path: &str,
    ) {
        let name = std::path::Path::new(path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(path);
        // v3 #208/#271: only ① is strong after export first; success path muted after.
        ui.horizontal_wrapped(|ui| {
            // v3 #404: after ③, primary returns to ① with a readable Scan-next label.
            // v3 #536: after ③, primary is daily ① Scan (not vague Continue).
            if ui
                .button(
                    egui::RichText::new(self.t("① 扫描", "① Scan"))
                        .strong()
                        .size(15.0),
                )
                .on_hover_text(self.t(
                    "① 授权 → URL → 扫描",
                    "① authorize → URL → Scan",
                ))
                .clicked()
            {
                self.post_export_handoff = false;
                self.page = WorkspacePage::Scan;
                if self.authorization_acknowledged {
                    self.scan_focus_url = true;
                } else {
                    self.scan_focus_auth = true;
                }
            }
        });
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!(
                "{} · {}",
                self.t("导出已完成状态", "Report Export Complete Status"),
                name
            ))
            .small()
            .color(colors::SUCCESS),
        );
        // v3 #208/#221: folder/path/re-export/history via ··· (primary stays ① Scan next).
        ui.horizontal(|ui| {
            ui.menu_button("···", |ui| {
                ui.label(
                    egui::RichText::new(path)
                        .small()
                        .monospace()
                        .color(colors::TEXT_MUTED),
                );
                ui.separator();
                if ui
                    .button(self.t("打开文件夹", "Open Export Folder Now Action"))
                    .on_hover_text(self.t(
                        "在文件夹中显示",
                        "Show in Folder Action",
                    ))
                    .clicked()
                {
                    self.open_export_in_folder(path);
                    ui.close_menu();
                }
                if ui.button(self.t("复制路径", "Copy Export Path Now Action")).clicked() {
                    ui.ctx().copy_text(path.to_string());
                    self.set_status(
                        StatusLevel::Success,
                        self.t("路径已复制状态", "Export Path Copied to Clipboard Status").to_string(),
                    );
                    self.add_log(format!(
                        "{}: {path}",
                        self.t("路径已复制状态", "Export Path Copied to Clipboard Status")
                    ));
                    ui.close_menu();
                }
                if ui
                    .button(self.t("③ 再次导出", "③ Export Reports Again Action"))
                    .clicked()
                {
                    if let Some(id) = self.active_case_id.clone() {
                        self.export_case_sarif(&id);
                    } else {
                        self.export_sarif();
                    }
                    ui.close_menu();
                }
                if ui.button(self.t("历史案件", "History Cases Path")).clicked() {
                    self.refresh_case_summaries();
                    self.page = WorkspacePage::History;
                    ui.close_menu();
                }
            })
            .response
            // v3 #573: export success ··· names contents (not History-only).
            .on_hover_text(self.t(
                "文件夹 · 路径 · ③ · 历史",
                "Folder · Path · ③ Export · History Path",
            ));
        });
        // v3 #508: success row is ① Continue + ··· only (path tip on ① hover).
    }

    /// v3 #176: reveal exported SARIF/report in the OS file manager (③ handoff).
    pub(in super::super) fn open_export_in_folder(&mut self, path: &str) {
        let p = std::path::Path::new(path);
        if !p.exists() {
            self.note_export_warn(self.t(
                "文件不存在状态",
                "Export File Missing Status",
            ));
            return;
        }
        let result = open_path_in_file_manager(p);
        match result {
            Ok(()) => {
                self.set_status(
                    StatusLevel::Success,
                    self.t("已打开文件夹状态", "Export Folder Opened Successfully Status").to_string(),
                );
                self.add_log(format!(
                    "{}: {path}",
                    self.t("已打开文件夹状态", "Export Folder Opened Successfully Status")
                ));
            }
            // v3 #586: folder-open failure readable (not bare Failed).
            Err(e) => {
                self.note_export_err(
                    self.t("打开文件夹失败状态", "Open Export Folder Failed Status"),
                    e,
                );
            }
        }
    }

    fn safe_case_token(case_id: &str) -> String {
        case_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect::<String>()
            .chars()
            .take(48)
            .collect()
    }

    /// Export SARIF for a stored case id (History handoff; does not require loaded report).
    pub(in super::super) fn export_case_sarif(&mut self, case_id: &str) {
        match Self::load_case_report(case_id) {
            Ok(report) => self.export_sarif_from_report(&report, Some(case_id)),
            // v3 #587: case SARIF load failure readable (not bare Failed).
            Err(e) => self.note_export_err(
                self.t("SARIF 导出失败状态", "SARIF Export Failed · Retry Status"),
                e,
            ),
        }
    }

    pub(in super::super) fn export_case_html(&mut self, case_id: &str) {
        match Self::load_case_report(case_id) {
            Ok(report) => self.export_html_from_report(&report, Some(case_id)),
            // v3 #587: HTML export failure readable (not bare HTML cipher).
            Err(e) => self.note_export_err(
                self.t("HTML 导出失败状态", "HTML Export Failed · Retry Status"),
                e,
            ),
        }
    }

    pub(in super::super) fn export_case_json(&mut self, case_id: &str) {
        match Self::load_case_report(case_id) {
            Ok(report) => self.export_json_from_report(&report, Some(case_id)),
            // v3 #587: JSON export failure readable (not bare JSON cipher).
            Err(e) => self.note_export_err(
                self.t("JSON 导出失败状态", "JSON Export Failed · Retry Status"),
                e,
            ),
        }
    }

    pub(in super::super) fn export_case_incident_markdown(&mut self, case_id: &str) {
        match Self::load_case_report(case_id) {
            Ok(report) => self.export_incident_from_report(&report, Some(case_id)),
            // v3 #587: notes export failure readable (not Notes fail cipher).
            Err(e) => self.note_export_err(
                self.t("笔记导出失败状态", "Notes Export Failed · Retry Status"),
                e,
            ),
        }
    }

    fn load_case_report(case_id: &str) -> Result<ScanReport, String> {
        let store = CaseStore::open_default().map_err(|e| e.to_string())?;
        match store.get(case_id).map_err(|e| e.to_string())? {
            Some(record) => Ok(record.report),
            None => Err("case not found".into()),
        }
    }

    fn export_filename(prefix: &str, case_id: Option<&str>, ext: &str) -> String {
        let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        match case_id {
            Some(id) => format!("{prefix}_{}_{stamp}.{ext}", Self::safe_case_token(id)),
            None => format!("{prefix}_{stamp}.{ext}"),
        }
    }

    fn export_html_from_report(&mut self, report: &ScanReport, case_id: Option<&str>) {
        let zh = matches!(self.language, Language::Zh);
        match report::html::generate(report, zh).and_then(|html| {
            let filename = Self::export_filename("report", case_id, "html");
            let path = report::default_export_path(&filename);
            std::fs::write(&path, html)?;
            Ok(path.display().to_string())
        }) {
            Ok(path) => self.note_export_ok(
                // v3 #597: HTML success label readable (not bare HTML cipher).
                self.t("HTML 导出已完成状态", "HTML Report Export Complete Status"),
                &path,
            ),
            // v3 #587: HTML export failure readable (not bare HTML cipher).
            Err(e) => self.note_export_err(
                self.t("HTML 导出失败状态", "HTML Export Failed · Retry Status"),
                e,
            ),
        }
    }

    fn export_json_from_report(&mut self, report: &ScanReport, case_id: Option<&str>) {
        match report::json::generate(report).and_then(|json| {
            let filename = Self::export_filename("report", case_id, "json");
            let path = report::default_export_path(&filename);
            std::fs::write(&path, json)?;
            Ok(path.display().to_string())
        }) {
            Ok(path) => self.note_export_ok(
                // v3 #597: JSON success label readable (not bare JSON cipher).
                self.t("JSON 导出已完成状态", "JSON Report Export Complete Status"),
                &path,
            ),
            // v3 #587: JSON export failure readable (not bare JSON cipher).
            Err(e) => self.note_export_err(
                self.t("JSON 导出失败状态", "JSON Export Failed · Retry Status"),
                e,
            ),
        }
    }

    fn export_incident_from_report(&mut self, report: &ScanReport, case_id: Option<&str>) {
        let zh = matches!(self.language, Language::Zh);
        match report::incident::generate_markdown(report, zh).and_then(|md| {
            let filename = Self::export_filename("incident", case_id, "md");
            let path = report::default_export_path(&filename);
            std::fs::write(&path, md)?;
            Ok(path.display().to_string())
        }) {
            Ok(path) => self.note_export_ok(
                // v3 #597: notes success label readable (not Notes out cipher).
                self.t("笔记导出已完成状态", "Notes Report Export Complete Status"),
                &path,
            ),
            // v3 #587: notes export failure readable (not Notes fail cipher).
            Err(e) => self.note_export_err(
                self.t("笔记导出失败状态", "Notes Export Failed · Retry Status"),
                e,
            ),
        }
    }

    fn export_sarif_from_report(&mut self, report: &ScanReport, case_id: Option<&str>) {
        match report::sarif::generate(report) {
            Ok(sarif) => {
                let filename = Self::export_filename("report", case_id, "sarif");
                let path = report::default_export_path(&filename);
                match std::fs::write(&path, sarif) {
                    Ok(()) => {
                        self.note_export_ok(
                            // v3 #597: SARIF note_export_ok parity with status toast.
                            self.t("SARIF 导出已完成状态", "SARIF Report Export Complete Status"),
                            &path.display().to_string(),
                        );
                        if self.ui_simple {
                            // Append path hint into status for handoff (truncate in bar).
                            let p = path.display().to_string();
                            self.set_status(
                                StatusLevel::Success,
                                // v3 #596: SARIF success readable (not bare SARIF name cipher).
                                format!(
                                    "{} {}",
                                    self.t("SARIF 导出已完成状态", "SARIF Report Export Complete Status"),
                                    path.file_name()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("report.sarif")
                                ),
                            );
                            let _ = p;
                        }
                    }
                    // v3 #587: SARIF write failure readable (not bare S cipher).
                    Err(e) => self.note_export_err(
                        self.t("SARIF 导出失败状态", "SARIF Export Failed · Retry Status"),
                        e,
                    ),
                }
            }
            // v3 #587: SARIF write failure readable (not bare S cipher).
                    Err(e) => self.note_export_err(
                        self.t("SARIF 导出失败状态", "SARIF Export Failed · Retry Status"),
                        e,
                    ),
        }
    }

    pub(in super::super) fn export_html(&mut self) {
        if let Some(report) = self.report.clone() {
            let case_id = self.active_case_id.clone();
            self.export_html_from_report(&report, case_id.as_deref());
        } else {
            // v3 #597: no-report export gate readable (not bare 0 cipher).
            self.note_export_warn(self.t(
                "无报告 · 先 ①",
                "No Report · Start ① Path",
            ));
        }
    }

    pub(in super::super) fn export_json(&mut self) {
        if let Some(report) = self.report.clone() {
            let case_id = self.active_case_id.clone();
            self.export_json_from_report(&report, case_id.as_deref());
        } else {
            // v3 #597: no-report export gate readable (not bare 0 cipher).
            self.note_export_warn(self.t(
                "无报告 · 先 ①",
                "No Report · Start ① Path",
            ));
        }
    }

    pub(in super::super) fn export_incident_markdown(&mut self) {
        if let Some(report) = self.report.clone() {
            let case_id = self.active_case_id.clone();
            self.export_incident_from_report(&report, case_id.as_deref());
        } else {
            // v3 #597: no-report export gate readable (not bare 0 cipher).
            self.note_export_warn(self.t(
                "无报告 · 先 ①",
                "No Report · Start ① Path",
            ));
        }
    }

    pub(in super::super) fn export_sarif(&mut self) {
        let Some(report) = self.report.clone() else {
            // v3 #597: no-report export gate readable (not bare 0 cipher).
            self.note_export_warn(self.t(
                "无报告 · 先 ①",
                "No Report · Start ① Path",
            ));
            return;
        };
        let case_id = self.active_case_id.clone();
        self.export_sarif_from_report(&report, case_id.as_deref());
    }

    /// Collect IOCs from the current Findings filter (optional: checked-only).
    pub(in super::super) fn filtered_iocs(
        &self,
        checked_only: bool,
    ) -> Option<crate::model::FilteredIocs> {
        let report = self.report.as_ref()?;
        let indices = self.filtered_finding_indices();
        let use_checked = checked_only && !self.finding_checked.is_empty();
        let findings: Vec<&crate::model::DetectionResult> = indices
            .into_iter()
            .filter(|idx| !use_checked || self.finding_checked.contains(idx))
            .filter_map(|idx| report.suspicious_domains.get(idx))
            .collect();
        Some(crate::model::collect_iocs_from_findings(findings))
    }

    pub(in super::super) fn copy_filtered_iocs(&mut self, checked_only: bool) {
        let Some(iocs) = self.filtered_iocs(checked_only) else {
            self.add_log(
                self.t(
                    "无可用报告/指标状态",
                    "No Report or Indicators Yet Status",
                )
                .to_string(),
            );
            return;
        };
        if iocs.is_empty() {
            self.add_log(
                self.t(
                    "无可用报告/指标状态",
                    "No Report or Indicators Yet Status",
                )
                .to_string(),
            );
            return;
        }
        self.last_iocs_clipboard = Some(iocs.to_text());
        self.add_log(format!(
            "{} · Domains {} · URLs {} ({})",
            self.t("IOC 已复制状态", "IOC Indicators Copied to Clipboard Status"),
            iocs.domains.len(),
            iocs.urls.len(),
            if checked_only {
                self.t("仅勾选", "Selected Findings Only Scope Option")
            } else {
                self.t("当前筛选", "Current Findings Filter Scope Option")
            }
        ));
    }

    pub(in super::super) fn export_filtered_iocs(&mut self, checked_only: bool) {
        let Some(iocs) = self.filtered_iocs(checked_only) else {
            self.add_log(
                self.t(
                    "无可用报告/指标状态",
                    "No Report or Indicators Yet Status",
                )
                .to_string(),
            );
            return;
        };
        if iocs.is_empty() {
            self.add_log(
                self.t(
                    "无可用报告/指标状态",
                    "No Report or Indicators Yet Status",
                )
                .to_string(),
            );
            return;
        }
        let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let text_name = format!("iocs_{stamp}.txt");
        let csv_name = format!("iocs_{stamp}.csv");
        let text_path = report::default_export_path(&text_name);
        let csv_path = report::default_export_path(&csv_name);
        match (
            std::fs::write(&text_path, iocs.to_text()),
            std::fs::write(&csv_path, iocs.to_csv()),
        ) {
            (Ok(()), Ok(())) => self.add_log(format!(
                "{}: {} | {} (Domains {} · URLs {})",
                self.t(
                    "指标已导出状态",
                    "IOC Indicators Export Complete Status"
                ),
                text_path.display(),
                csv_path.display(),
                iocs.domains.len(),
                iocs.urls.len()
            )),
            // v3 #585: IOC export failure readable (not IOC fail cipher).
            (e1, e2) => self.add_log(format!(
                "{}: {e1:?} · {e2:?}",
                self.t("指标导出失败状态", "Indicators Export Failed · Retry Status"),
            )),
        }
    }

    /// Copy the currently selected finding domain (CLI `case iocs --format domains` one-liner parity).
    pub(in super::super) fn copy_selected_domain(&mut self) {
        let Some(report) = self.report.as_ref() else {
            self.add_log(
                self.t(
                    "无可用报告/指标状态",
                    "No Report or Indicators Yet Status",
                )
                .to_string(),
            );
            return;
        };
        let Some(idx) = self.selected_result else {
            self.add_log(
                self.t(
                    "先选择一条发现",
                    "Select a Finding First Action",
                )
                .to_string(),
            );
            return;
        };
        let Some(result) = report.suspicious_domains.get(idx) else {
            return;
        };
        self.last_iocs_clipboard = Some(result.domain.clone());
        self.add_log(format!(
            "{}: {}",
            self.t("域名已复制状态", "Finding Domain Copied to Clipboard Status"),
            result.domain
        ));
    }

    /// Copy selected finding primary URL (first occurrence link_url).
    pub(in super::super) fn copy_selected_url(&mut self) {
        let Some(report) = self.report.as_ref() else {
            self.add_log(
                self.t(
                    "无可用报告/指标状态",
                    "No Report or Indicators Yet Status",
                )
                .to_string(),
            );
            return;
        };
        let Some(idx) = self.selected_result else {
            self.add_log(
                self.t(
                    "先选择一条发现",
                    "Select a Finding First Action",
                )
                .to_string(),
            );
            return;
        };
        let Some(result) = report.suspicious_domains.get(idx) else {
            return;
        };
        let url = result
            .occurrences
            .first()
            .map(|o| o.link_url.clone())
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| result.domain.clone());
        self.last_iocs_clipboard = Some(url.clone());
        self.add_log(format!(
            "{}: {}",
            self.t("URL 已复制状态", "Finding URL Copied to Clipboard Status"),
            url
        ));
    }
}

fn open_path_in_file_manager(path: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // Prefer select-in-explorer when path is a file.
        let status = if path.is_file() {
            std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn()
                .map_err(|e| e.to_string())?
        } else {
            std::process::Command::new("explorer")
                .arg(path.as_os_str())
                .spawn()
                .map_err(|e| e.to_string())?
        };
        let _ = status;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let status = if path.is_file() {
            std::process::Command::new("open")
                .args(["-R", &path.display().to_string()])
                .status()
                .map_err(|e| e.to_string())?
        } else {
            std::process::Command::new("open")
                .arg(path.as_os_str())
                .status()
                .map_err(|e| e.to_string())?
        };
        if status.success() {
            Ok(())
        } else {
            Err(format!("exit status: {status}"))
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let dir = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        let status = std::process::Command::new("xdg-open")
            .arg(dir.as_os_str())
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("exit status: {status}"))
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    {
        let _ = path;
        Err("open folder not supported on this platform".into())
    }
}
