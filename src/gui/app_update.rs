//! Background channel drain + ScanUpdate apply (file-size hygiene for app.rs).
use std::time::{Duration, Instant};

use super::super::widgets;
use super::{App, Language, ScanUpdate, WorkspacePage};
use crate::model::*;

impl App {
    /// Drain `rx` and apply scan / rules / API / monitor updates on the UI thread.
    pub(super) fn drain_and_apply_updates(&mut self) {
        let mut updates = Vec::new();
        while let Ok(update) = self.rx.try_recv() {
            updates.push(update);
        }

        for update in updates {
            match update {
                ScanUpdate::Log(msg) => self.add_log(msg),
                ScanUpdate::Stage(stage) => {
                    self.pipeline_stage = stage;
                    // v3 #537: simple keeps live status short; full shows stage name.
                    if self.ui_simple {
                        self.status_message =
                            self.live_scan_status_message(self.live_elapsed_secs());
                    } else {
                        // v3 #602: stage status uses daily labels (not raw as_str cipher).
                        self.status_message = format!(
                            "{} {}",
                            self.t("扫描阶段状态", "Scan Pipeline Stage Status"),
                            self.pipeline_stage_label()
                        );
                    }
                }
                ScanUpdate::Progress(progress) => {
                    self.pages_scanned = progress.pages_scanned;
                    self.links_found = progress.links_found;
                    self.last_scan_request_url = progress.current_url.clone();
                    self.last_scan_queue_len = progress.queue_len;
                    self.scan_elapsed_base_secs = progress.elapsed_secs;
                    self.scan_elapsed_started_at = Some(Instant::now());
                    if let Some(page_url) = progress.current_page_url.as_deref() {
                        self.current_scan_full_url = page_url.to_string();
                        self.current_scan_url = widgets::compact_scan_url(page_url);
                    }
                    let suspicious_domains = if progress.suspicious_domains.is_empty() {
                        self.report
                            .as_ref()
                            .map(|report| report.suspicious_domains.clone())
                            .unwrap_or_default()
                    } else {
                        progress.suspicious_domains
                    };
                    let overall_severity = suspicious_domains
                        .iter()
                        .map(|d| &d.severity)
                        .max()
                        .cloned()
                        .unwrap_or(Severity::Low);
                    let incident_response =
                        IncidentResponse::from_findings(&suspicious_domains, &[]);
                    self.suspicious_count = suspicious_domains.len();
                    self.report = Some(ScanReport {
                        schema_version: "blacklink.report.v2".to_string(),
                        target: self.url.trim().to_string(),
                        start_time: chrono::Utc::now(),
                        end_time: chrono::Utc::now(),
                        duration_secs: self.live_elapsed_secs(),
                        total_pages: progress.pages_scanned,
                        total_links: progress.links_found,
                        internal_links: 0,
                        external_links: 0,
                        observed_external_links: Vec::new(),
                        observed_package_urls: Vec::new(),
                        suspicious_domains,
                        overall_severity,
                        incident_response,
                        errors: Vec::new(),
                        baseline_diff: None,
                        policy_audit: None,
                        last_stage: Some(ScanStage::Match),
                        discovery: None,
                    });
                    self.status_message = self.live_scan_status_message(self.live_elapsed_secs());
                }
                ScanUpdate::Finished(mut report) => {
                    self.last_scan_error = None;
                    let final_elapsed = report.duration_secs.max(self.live_elapsed_secs());
                    report.duration_secs = final_elapsed;
                    report.ensure_finding_fingerprints();
                    self.pages_scanned = report.total_pages;
                    self.links_found = report.total_links;
                    self.suspicious_count = report.open_finding_count();
                    self.pipeline_stage = ScanStage::Finished;
                    let open_n = report.open_finding_count();
                    let total_n = report.suspicious_domains.len();
                    // v3 #537: post-scan status matches nudge ① Done · ②/③ language.
                    let status_msg = if self.ui_simple {
                        if total_n == 0 {
                            self.t(
                                "① 完成 · ③ 导出路径",
                                "① Done · ③ Export Path",
                            )
                            .to_string()
                        } else if open_n == 0 {
                            self.t(
                                "① 完成 · ③ 导出路径",
                                "① Done · ③ Export Path",
                            )
                            .to_string()
                        } else {
                            match self.language {
                                Language::Zh => {
                                    format!("① 完成 · ② 发现路径（{}）", open_n)
                                }
                                Language::En => {
                                    format!("① Done · ② Findings Path ({})", open_n)
                                }
                            }
                        }
                    } else {
                        self.t("扫描完成状态", "Scan Session Complete Status").to_string()
                    };
                    self.set_status(super::super::theme::StatusLevel::Success, status_msg);
                    self.scanning = false;
                    self.post_scan_nudge = true;
                    self.scan_cancel_flag = None;
                    self.scan_elapsed_base_secs = final_elapsed;
                    self.scan_elapsed_started_at = None;
                    self.scan_stop_requested = false;
                    // Release live-progress strings; report owns final state.
                    self.current_scan_url.clear();
                    self.current_scan_full_url.clear();
                    self.last_scan_request_url.clear();
                    // v3 #402: scan log remains short; status bar carries the readable path.
                    self.add_log(match self.language {
                        Language::Zh => format!(
                            "扫描会话完成状态 · 发现{} · 待处置{}",
                            report.suspicious_domains.len(),
                            report.open_finding_count()
                        ),
                        Language::En => format!(
                            "Scan Session Complete Status · Findings {} · Open Items {}",
                            report.suspicious_domains.len(),
                            report.open_finding_count()
                        ),
                    });
                    let mut report = *report;
                    // v3 #654: auto reclaim after scan with operator-visible memory log.
                    let before = report.retained_evidence_weight();
                    report.reclaim_heavy_buffers();
                    let after = report.retained_evidence_weight();
                    if before.occurrences != after.occurrences
                        || before.observed_external_links != after.observed_external_links
                        || before.snippet_chars != after.snippet_chars
                    {
                        self.add_log(match self.language {
                            Language::Zh => format!(
                                "已释放证据内存 · 扫后自动 · 命中 {}→{} · 外链 {}→{} · 片段字符 {}→{} · 已应用上限状态",
                                before.occurrences,
                                after.occurrences,
                                before.observed_external_links,
                                after.observed_external_links,
                                before.snippet_chars,
                                after.snippet_chars
                            ),
                            Language::En => format!(
                                "Evidence Memory Freed · Auto After Scan · Occurrences {}→{} · External Links {}→{} · Snippet Chars {}→{} · Caps Applied Status",
                                before.occurrences,
                                after.occurrences,
                                before.observed_external_links,
                                after.observed_external_links,
                                before.snippet_chars,
                                after.snippet_chars
                            ),
                        });
                    }
                    self.report = Some(report);
                    self.refresh_case_summaries();
                    if let Some(summary) = self.case_summaries.first() {
                        // Best-effort: newest case is the one just autosaved.
                        self.active_case_id = Some(summary.id.clone());
                    }

                    // Full mode: auto-open Findings on any hits.
                    // Guided simple: jump when open items remain, or clean report for ③ archive (#179).
                    let has_hits = self
                        .report
                        .as_ref()
                        .map(|r| !r.suspicious_domains.is_empty())
                        .unwrap_or(false);
                    let open_hits = self
                        .report
                        .as_ref()
                        .map(|r| r.open_finding_count() > 0)
                        .unwrap_or(false);
                    let clean_report = self.report.is_some() && !has_hits;
                    // v3 #173: one-shot tip when guided path unlocks after first scan.
                    self.maybe_note_guided_unlock();
                    if (!self.ui_simple && has_hits)
                        || (self.ui_simple
                            && self.post_scan_jump_findings
                            && (open_hits || clean_report))
                    {
                        // v3 #541: Open queue on first Findings entry (simple + full).
                        if open_hits {
                            self.finding_status_filter =
                                Some(crate::model::FindingStatus::Open);
                        } else if clean_report {
                            self.finding_status_filter = None;
                        }
                        // v3 #541: post-scan status matches ① Done · ②/③ language.
                        if self.ui_simple {
                            if open_hits {
                                let n = self
                                    .report
                                    .as_ref()
                                    .map(|r| r.open_finding_count())
                                    .unwrap_or(0);
                                self.set_status(
                                    super::super::theme::StatusLevel::Success,
                                    match self.language {
                                        Language::Zh => {
                                            format!("① 完成 · ② 发现路径（{}）", n)
                                        }
                                        Language::En => {
                                            format!("① Done · ② Findings Path ({})", n)
                                        }
                                    },
                                );
                            } else if clean_report {
                                self.set_status(
                                    super::super::theme::StatusLevel::Success,
                                    self.t(
                                        "① 完成 · ③ 导出路径",
                                        "① Done · ③ Export Path",
                                    )
                                    .to_string(),
                                );
                            }
                        }
                        self.page = WorkspacePage::Findings;
                    } else {
                        self.page = WorkspacePage::Scan;
                    }
                }
                ScanUpdate::Error(err) => {
                    let final_elapsed = self.live_elapsed_secs();
                    // v3 #538: simple status short; full keeps error detail in status.
                    let msg = if self.ui_simple {
                        self.t("① 扫描失败 · 重试", "① Scan Session Run Failed · Retry Status").to_string()
                    } else {
                        match self.language {
                            Language::Zh => format!("扫描会话运行失败状态：{}", err),
                            Language::En => format!("Scan Session Run Failed Status: {}", err),
                        }
                    };
                    let log_msg = match self.language {
                        Language::Zh => format!("扫描会话运行失败状态：{}", err),
                        Language::En => format!("Scan Session Run Failed Status: {}", err),
                    };
                    self.last_scan_error = Some(err.clone());
                    self.set_status(super::super::theme::StatusLevel::Error, msg);
                    self.scanning = false;
                    self.scan_cancel_flag = None;
                    self.scan_elapsed_base_secs = final_elapsed;
                    self.scan_elapsed_started_at = None;
                    self.scan_stop_requested = false;
                    self.current_scan_url.clear();
                    self.current_scan_full_url.clear();
                    self.last_scan_request_url.clear();
                    self.page = WorkspacePage::Scan;
                    self.add_log(log_msg);
                }
                ScanUpdate::RuleUpdateFinished {
                    automatic,
                    success,
                    sources_updated,
                    errors,
                } => {
                    self.updating_rules = false;
                    // v3 #603: rule update daily language (not Bootstrap/Update n/m cipher).
                    let prefix = match (self.language, automatic) {
                        (Language::Zh, true) => "初始化检测规则包更新",
                        (Language::Zh, false) => "检测规则包更新",
                        (Language::En, true) => "Initial Detection Rules Package Update Status",
                        (Language::En, false) => "Detection Rules Package Update Status",
                    };
                    self.status_level = super::super::theme::StatusLevel::Success;
                    self.status_message = match self.language {
                        Language::Zh => format!("{}完成状态", prefix),
                        Language::En => format!("{} Complete Status", prefix),
                    };
                    let src_n = sources_updated.len();
                    self.package_message = match self.language {
                        Language::Zh => format!(
                            "{}完成状态 · 成功 {} / 源 {}",
                            prefix,
                            success,
                            src_n
                        ),
                        Language::En => format!(
                            "{} Complete Status · {} of {} Detection Rule Sources",
                            prefix,
                            success,
                            src_n
                        ),
                    };
                    self.add_log(self.package_message.clone());
                    if !sources_updated.is_empty() {
                        self.add_log(match self.language {
                            Language::Zh => format!(
                                "已更新检测规则源状态：{}",
                                self.source_display_list(&sources_updated)
                            ),
                            Language::En => {
                                format!(
                                    "Detection Rule Sources Updated Status: {}",
                                    self.source_display_list(&sources_updated)
                                )
                            }
                        });
                    }
                    if !errors.is_empty() {
                        self.add_log(match self.language {
                            Language::Zh => format!("检测规则源错误状态：{}", errors.join(" | ")),
                            Language::En => format!("Detection Rule Source Errors Status: {}", errors.join(" | ")),
                        });
                    }
                }
                ScanUpdate::RuleUpdateError { automatic, error } => {
                    self.updating_rules = false;
                    // v3 #603: rule update failure daily language.
                    let prefix = match (self.language, automatic) {
                        (Language::Zh, true) => "初始化规则失败状态",
                        (Language::Zh, false) => "规则更新失败状态",
                        (Language::En, true) => "Initial Detection Rules Package Update Failed Status",
                        (Language::En, false) => "Detection Rules Package Update Failed Status",
                    };
                    self.status_level = super::super::theme::StatusLevel::Error;
                    self.status_message = prefix.to_string();
                    self.package_message = format!("{}: {}", prefix, error);
                    self.add_log(self.package_message.clone());
                }

                ScanUpdate::ApiStatus { running, message } => {
                    if let Some(r) = running {
                        self.api_server_running = r;
                        if !r {
                            self.api_bar_ok = None;
                            self.api_bar_label = String::new();
                            self.api_bar_detail = String::new();
                            self.api_bar_probe_inflight = false;
                        }
                    }
                    self.api_server_message = message.clone();
                    // Status-bar probe updates use the same channel; detect OK/fail without flooding logs.
                    // v3 #592/#593: accept OK schema=… health lines; chip labels daily language.
                    let is_probe = message.starts_with("OK s")
                        || message.starts_with("H");
                    if is_probe {
                        self.api_bar_probe_inflight = false;
                        self.api_bar_refreshed_at = Some(std::time::Instant::now());
                        if message.starts_with("OK s") {
                            self.api_bar_ok = Some(true);
                            self.api_bar_label = self.t("API 正常状态", "Local API Server Healthy Status").to_string();
                            self.api_bar_detail = message.clone();
                            // Periodic OK probes stay quiet; Settings still shows api_server_message.
                        } else {
                            self.api_bar_ok = Some(false);
                            self.api_bar_label = self.t("API 异常状态", "Local API Server Unhealthy Status").to_string();
                            self.api_bar_detail = message.clone();
                            self.add_log(message);
                        }
                    } else {
                        self.add_log(message);
                    }
                }
                ScanUpdate::MonitorStatus(message) => {
                    self.monitor_status_text = message.clone();
                    self.add_log(message);
                }
            }
        }
    }

    /// Live elapsed status while scanning + resource repaint cadence.
    pub(super) fn tick_live_scan_and_schedule_repaint(&mut self, ctx: &eframe::egui::Context) {
        if self.scanning {
            let elapsed_secs = self.live_elapsed_secs();
            self.status_level = super::super::theme::StatusLevel::Busy;
            self.status_message = self.live_scan_status_message(elapsed_secs);
            if let Some(report) = &mut self.report {
                report.duration_secs = elapsed_secs;
            }
            // v3 #663: shared repaint policy from resource.rs (scan ~4FPS / active / idle).
            ctx.request_repaint_after(Duration::from_millis(
                crate::resource::GUI_REPAINT_SCANNING_MS,
            ));
        } else if self.updating_rules || self.api_server_running {
            ctx.request_repaint_after(Duration::from_millis(
                crate::resource::GUI_REPAINT_ACTIVE_MS,
            ));
        } else {
            // Idle: enterprise desktop tools should not spin the GPU/CPU.
            ctx.request_repaint_after(Duration::from_secs(
                crate::resource::GUI_REPAINT_IDLE_SECS,
            ));
        }
    }
}
