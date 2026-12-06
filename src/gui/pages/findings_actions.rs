//! Findings triage / filter actions (CLI case triage parity).
use super::super::App;
use crate::case_store::CaseStore;
use crate::model::*;

impl App {
    pub(in super::super) fn apply_triage(&mut self, status: FindingStatus) {
        // Shift bulk: if multi-checked, apply to all checked; else single selection.
        if !self.finding_checked.is_empty() {
            self.apply_bulk_triage(status);
            return;
        }
        let Some(idx) = self.selected_result else {
            return;
        };
        let previous = self.selected_result;
        let domain = {
            let Some(report) = self.report.as_mut() else {
                return;
            };
            let Some(finding) = report.suspicious_domains.get_mut(idx) else {
                return;
            };
            finding.status = status.clone();
            finding.domain.clone()
        };
        let open_left = if let Some(report) = self.report.as_mut() {
            report.rebuild_incident_response();
            let n = report.open_finding_count();
            self.suspicious_count = n;
            n
        } else {
            0
        };
        self.persist_active_case_report();
        let status_name = self.status_display_name(&status).to_string();
        // v3 #599: triage log daily language.
        self.add_log(format!(
            "{} {} → {}",
            self.t("分诊更新状态", "Finding Triage Update Status"),
            domain,
            status_name
        ));
        // Guided IR queue: after Confirm / FP / Suppress, jump to next Open item.
        // v3 #375: quieter triage status toasts.
        if !matches!(status, FindingStatus::Open) {
            if self.ui_simple {
                if open_left == 0 {
                    self.set_status(
                        super::super::super::theme::StatusLevel::Success,
                        // v3 #410: after last open item, nudge ③ export.
                        self.t(
                            "② 已清零 · 下一步 ③ 路径",
                            "② Cleared · Next ③ Export Path",
                        )
                        .to_string(),
                    );
                } else {
                    // v3 #174: remaining open count after each F/B/S.
                    self.set_status(
                        super::super::super::theme::StatusLevel::Info,
                        format!(
                            "② {} {}",
                            open_left,
                            self.t("条待处置", "Open Findings Items Remaining Count")
                        ),
                    );
                }
            }
            self.advance_after_triage(previous);
        }
    }

    pub(in super::super) fn apply_bulk_triage(&mut self, status: FindingStatus) {
        if self.finding_checked.is_empty() {
            return;
        }
        let indices: Vec<usize> = self.finding_checked.iter().copied().collect();
        let mut updated = 0usize;
        let open_left = if let Some(report) = self.report.as_mut() {
            for idx in &indices {
                if let Some(finding) = report.suspicious_domains.get_mut(*idx) {
                    finding.status = status.clone();
                    updated += 1;
                }
            }
            report.rebuild_incident_response();
            let n = report.open_finding_count();
            self.suspicious_count = n;
            n
        } else {
            0
        };
        self.persist_active_case_report();
        let status_name = self.status_display_name(&status).to_string();
        // v3 #599: bulk triage log daily language.
        self.add_log(format!(
            "{} {} → {}",
            self.t("批量分诊", "Bulk Finding Triage Update Action"),
            updated,
            status_name
        ));
        if !matches!(status, FindingStatus::Open) {
            if self.ui_simple {
                if open_left == 0 {
                    self.set_status(
                        super::super::super::theme::StatusLevel::Success,
                        // v3 #410: after last open item, nudge ③ export.
                        self.t(
                            "② 已清零 · 下一步 ③ 路径",
                            "② Cleared · Next ③ Export Path",
                        )
                        .to_string(),
                    );
                } else {
                    self.set_status(
                        super::super::super::theme::StatusLevel::Info,
                        format!(
                            "{} · {} {}",
                            self.t("批量分诊完成状态", "Bulk Finding Triage Complete Status"),
                            open_left,
                            self.t("条待处置", "Open Findings Items Remaining Count")
                        ),
                    );
                }
            }
            self.advance_after_triage(self.selected_result);
        }
    }

    pub(in super::super) fn persist_active_case_report(&mut self) {
        if let (Some(case_id), Some(report)) = (self.active_case_id.clone(), self.report.clone()) {
            if let Ok(store) = CaseStore::open_default() {
                match store.update_report(&case_id, &report) {
                    Ok(_) => self.refresh_case_summaries(),
                    Err(e) => // v3 #581: operator log failure i18n.
                    self.add_log(format!("{}: {e}", self.t("报告更新失败状态", "Findings Report Update Failed Status"))),
                }
            }
        }
    }

    pub(in super::super) fn select_visible_findings(&mut self) {
        self.finding_checked.clear();
        for idx in self.filtered_finding_indices() {
            self.finding_checked.insert(idx);
        }
    }

    pub(in super::super) fn filtered_finding_indices(&self) -> Vec<usize> {
        let Some(report) = &self.report else {
            return Vec::new();
        };
        let q = self.finding_search.trim().to_ascii_lowercase();
        let mut indices: Vec<usize> = report
            .suspicious_domains
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                if let Some(status) = &self.finding_status_filter {
                    if &f.status != status {
                        return false;
                    }
                }
                if self.finding_hidden_only && !f.has_hidden_occurrence() {
                    return false;
                }
                if self.finding_injection_only && !f.has_injection_occurrence() {
                    return false;
                }
                let tag_q = self.finding_source_tag.trim();
                if !tag_q.is_empty() && !f.has_source_tag_containing(tag_q) {
                    return false;
                }
                if let Some(min) = &self.finding_min_severity {
                    if &f.severity < min {
                        return false;
                    }
                }
                if q.is_empty() {
                    return true;
                }
                f.domain.to_ascii_lowercase().contains(&q)
                    || f.matched_rule.to_ascii_lowercase().contains(&q)
                    || f.fingerprint.to_ascii_lowercase().contains(&q)
                    || f.threat_type.to_string().to_ascii_lowercase().contains(&q)
                    || f.occurrences
                        .iter()
                        .any(|o| o.source_tag.to_ascii_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect();

        // Duty queue order: open first, then injection/hidden placement, then severity/confidence.
        indices.sort_by(|&a, &b| {
            let fa = &report.suspicious_domains[a];
            let fb = &report.suspicious_domains[b];
            let open_a = matches!(fa.status, crate::model::FindingStatus::Open) as u8;
            let open_b = matches!(fb.status, crate::model::FindingStatus::Open) as u8;
            open_b
                .cmp(&open_a)
                .then_with(|| {
                    let score = |f: &crate::model::DetectionResult| {
                        (f.has_injection_occurrence() as u8) * 2 + (f.has_hidden_occurrence() as u8)
                    };
                    score(fb).cmp(&score(fa))
                })
                .then_with(|| fb.severity.cmp(&fa.severity))
                .then_with(|| fb.confidence_score.cmp(&fa.confidence_score))
                .then_with(|| fa.domain.cmp(&fb.domain))
        });
        indices
    }


    /// Keep selection on a valid filtered index; prefer first Open finding.
    pub(in super::super) fn ensure_findings_selection(&mut self) {
        let indices = self.filtered_finding_indices();
        if indices.is_empty() {
            self.selected_result = None;
            return;
        }
        let still_valid = self
            .selected_result
            .map(|idx| indices.contains(&idx))
            .unwrap_or(false);
        if still_valid {
            return;
        }
        let preferred = if let Some(report) = &self.report {
            indices
                .iter()
                .copied()
                .find(|&i| {
                    report
                        .suspicious_domains
                        .get(i)
                        .map(|f| matches!(f.status, FindingStatus::Open))
                        .unwrap_or(false)
                })
                .unwrap_or(indices[0])
        } else {
            indices[0]
        };
        self.selected_result = Some(preferred);
    }

    /// After triage, seat selection on the next Open finding in the filtered queue.
    /// Falls back to the first filtered row when the queue has no remaining Open items.
    pub(in super::super) fn advance_after_triage(&mut self, previous: Option<usize>) {
        let indices = self.filtered_finding_indices();
        if indices.is_empty() {
            self.selected_result = None;
            return;
        }
        let Some(report) = &self.report else {
            self.selected_result = None;
            return;
        };
        let is_open = |i: usize| {
            report
                .suspicious_domains
                .get(i)
                .map(|f| matches!(f.status, FindingStatus::Open))
                .unwrap_or(false)
        };

        let start_pos = if let Some(p) = previous.and_then(|cur| indices.iter().position(|&i| i == cur)) {
            // Previous still visible (e.g. status filter = all): resume after it.
            (p + 1) % indices.len()
        } else if let Some(prev) = previous {
            // Previous left the filter (common: Open-only queue): start at first index > prev.
            indices
                .iter()
                .position(|&i| i > prev)
                .unwrap_or(0)
        } else {
            0
        };

        let n = indices.len();
        for offset in 0..n {
            let idx = indices[(start_pos + offset) % n];
            if is_open(idx) {
                if self.selected_result != Some(idx) {
                    self.findings_timeline_expanded = false;
                }
                self.selected_result = Some(idx);
                return;
            }
        }
        // No Open left — park on first filtered row for export / review.
        if self.selected_result != Some(indices[0]) {
            self.findings_timeline_expanded = false;
        }
        self.selected_result = Some(indices[0]);
    }

}
