//! Persistent scan case / history store (v2).
//!
//! CLI and GUI share the same SQLite database so triage and history stay aligned.
//! Default location: `<exe-dir>/cases/cases.db` (fallback `./cases/cases.db`).
//!
//! Heavy report payloads reclaim via `crate::resource` after export; operator
//! resource/latency matrix is documented in GUI F1 / CLI help (`~4FPS` · `~500ms` · `~3s` · log 120/400).

mod helpers;
mod pack_io;
mod store;
mod types;

pub use helpers::{
    format_monitor_case_note, is_monitor_case_note, monitor_job_id_from_note,
    MONITOR_CASE_NOTE_PREFIX,
};
pub use pack_io::{
    autosave_report, diff_reports, path_looks_like_blcase, read_case_pack, write_case_pack,
};
pub use store::CaseStore;
pub use types::{
    CaseDiff, CaseFindingChange, CaseFindingDiff, CasePack, CaseRecord, CaseSummary,
    CASE_PACK_SCHEMA,
};

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
