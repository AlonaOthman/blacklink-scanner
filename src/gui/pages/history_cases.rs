//! History case open/list helpers (file-size hygiene; CLI case parity).

use super::super::{App, WorkspacePage};
use crate::case_store::CaseStore;

impl App {
    pub(in super::super) fn refresh_case_summaries(&mut self) {
        match CaseStore::open_default() {
            Ok(store) => match store.list(50) {
                Ok(rows) => self.case_summaries = rows,
                Err(e) => self.add_log(format!("{}: {e}", self.t("案件列表失败状态", "History Case List Failed Status"))),
            },
            Err(e) => self.add_log(format!("{}: {e}", self.t("打开案件失败状态", "Open History Case Failed Status"))),
        }
    }

    /// Load a case into the workspace and jump to Findings (History / Dashboard parity).
    pub(in super::super) fn open_case_by_id(&mut self, id: &str) {
        match CaseStore::open_default() {
            Ok(store) => match store.get(id) {
                Ok(Some(record)) => {
                    let case_id = record.summary.id.clone();
                    self.active_case_id = Some(case_id.clone());
                    self.case_note_draft = record.summary.note.clone().unwrap_or_default();
                    self.report = Some(record.report);
                    let open_n = self
                        .report
                        .as_ref()
                        .map(|r| r.open_finding_count())
                        .unwrap_or(0);
                    self.suspicious_count = open_n;
                    self.selected_result = None;
                    // v3 #543: open case lands on Open queue when triage work remains.
                    if open_n > 0 {
                        self.finding_status_filter =
                            Some(crate::model::FindingStatus::Open);
                    } else {
                        self.finding_status_filter = None;
                    }
                    self.page = WorkspacePage::Findings;
                    self.maybe_note_guided_unlock();
                    // v3 #598: open-case status/logs readable (not Missing/open case failed cipher).
                    if open_n > 0 {
                        self.set_status(
                            super::super::super::theme::StatusLevel::Info,
                            format!(
                                "{} ({})",
                                self.t("案件已打开状态 · ②", "Case Opened · ② Findings Status"),
                                open_n
                            ),
                        );
                    } else {
                        self.set_status(
                            super::super::super::theme::StatusLevel::Info,
                            self.t("案件已打开状态 · ③", "Case Opened · ③ Export Status").to_string(),
                        );
                    }
                    self.add_log(format!(
                        "{} {}",
                        self.t("已打开案件状态", "Opened History Case Status"),
                        case_id
                    ));
                }
                Ok(None) => self.add_log(self.t("案件不存在状态", "History Case Not Found Status").to_string()),
                Err(e) => self.add_log(format!(
                    "{}: {e}",
                    self.t("打开案件失败状态", "Open History Case Failed Status")
                )),
            },
            Err(e) => self.add_log(format!(
                "{}: {e}",
                self.t("打开案件失败状态", "Open History Case Failed Status")
            )),
        }
    }

    /// Newest monitor-origin case id (note=monitor:<job_id>), if any.
    pub(in super::super) fn latest_monitor_case_id(&self) -> Option<String> {
        self.case_summaries
            .iter()
            .find(|s| crate::case_store::is_monitor_case_note(s.note.as_deref()))
            .map(|s| s.id.clone())
    }
}
