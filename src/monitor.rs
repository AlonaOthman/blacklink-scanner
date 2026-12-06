//! Continuous monitoring jobs (Phase 5 platformization).
//!
//! Design (security-tool / IR first):
//! - Local SQLite store under `<exe-dir>/monitor/monitor.db` (CLI/GUI/API share)
//! - Jobs are declarative: target + profile + interval + authorization flag
//! - `monitor run` / `monitor once` / API tick execute due jobs via `ScanService`
//! - Diff against previous case via `case_store::diff_reports` (new/removed findings)
//! - Defensive IR only — no exploit generation; requires `i_am_authorized` per job
//! - Resource policy: scans go through `ScanService` + `crate::resource` (GUI F1 matrix: ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8)

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration as StdDuration;

use crate::case_store::{self, CaseDiff, CaseStore};
use crate::config::Config;
use crate::model::ScanReport;
use crate::profile::ProfileKind;
use crate::service::{ScanRequest, ScanService};

pub const MONITOR_SCHEMA: &str = "blacklink.monitor.v1";
pub const ENV_MONITOR_DIR: &str = "BLACKLINK_MONITOR_DIR";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MonitorJobStatus {
    Active,
    Paused,
    Error,
}

impl MonitorJobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Error => "error",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" | "a" | "enabled" | "on" => Ok(Self::Active),
            "paused" | "p" | "disabled" | "off" => Ok(Self::Paused),
            "error" | "e" => Ok(Self::Error),
            other => bail!("invalid monitor status `{other}` (active|paused|error)"),
        }
    }
}

impl Default for MonitorJobStatus {
    fn default() -> Self {
        Self::Active
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorJob {
    pub id: String,
    pub target: String,
    pub profile: String,
    /// Interval between runs in minutes (minimum 1).
    pub interval_minutes: u64,
    pub status: MonitorJobStatus,
    /// Must be true to execute (policy / legal IR gate).
    pub i_am_authorized: bool,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub next_run_at: DateTime<Utc>,
    pub last_case_id: Option<String>,
    pub last_error: Option<String>,
    pub run_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorRunResult {
    pub job_id: String,
    pub target: String,
    pub case_id: Option<String>,
    pub previous_case_id: Option<String>,
    pub open_findings: usize,
    pub total_findings: usize,
    pub overall_severity: String,
    pub new_findings: usize,
    pub removed_findings: usize,
    pub changed_status: usize,
    pub duration_secs: f64,
    pub error: Option<String>,
    pub ran_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorTickSummary {
    pub schema: String,
    pub due_jobs: usize,
    pub ran: usize,
    pub failed: usize,
    pub results: Vec<MonitorRunResult>,
}

pub struct MonitorStore {
    conn: Connection,
    path: PathBuf,
}

impl MonitorStore {
    pub fn open_default() -> Result<Self> {
        Self::open(default_monitor_db_path())
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(&path)
            .with_context(|| format!("open monitor db {}", path.display()))?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA busy_timeout=5000;
            CREATE TABLE IF NOT EXISTS monitor_jobs (
                id TEXT PRIMARY KEY,
                target TEXT NOT NULL,
                profile TEXT NOT NULL,
                interval_minutes INTEGER NOT NULL,
                status TEXT NOT NULL,
                i_am_authorized INTEGER NOT NULL,
                note TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                last_run_at TEXT,
                next_run_at TEXT NOT NULL,
                last_case_id TEXT,
                last_error TEXT,
                run_count INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_monitor_next ON monitor_jobs(next_run_at);
            CREATE INDEX IF NOT EXISTS idx_monitor_status ON monitor_jobs(status);
            "#,
        )?;
        Ok(Self { conn, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn add(
        &self,
        target: &str,
        profile: &str,
        interval_minutes: u64,
        i_am_authorized: bool,
        note: Option<&str>,
        run_immediately: bool,
    ) -> Result<MonitorJob> {
        let target = target.trim();
        if target.is_empty() {
            bail!("target is required");
        }
        if url::Url::parse(target).is_err() {
            bail!("invalid target URL: {target}");
        }
        let interval_minutes = interval_minutes.max(1);
        let profile = ProfileKind::parse(profile)
            .map(|p| p.as_str().to_string())
            .unwrap_or_else(|| {
                let p = profile.trim();
                if p.is_empty() {
                    "incident".to_string()
                } else {
                    p.to_string()
                }
            });
        let now = Utc::now();
        let id = match now.timestamp_nanos_opt() {
            Some(ns) => format!("mon-{ns}"),
            None => format!("mon-{}", now.format("%Y%m%dT%H%M%S%.3f")),
        };
        let next_run_at = if run_immediately {
            now
        } else {
            now + Duration::minutes(interval_minutes as i64)
        };
        let job = MonitorJob {
            id: id.clone(),
            target: target.to_string(),
            profile,
            interval_minutes,
            status: MonitorJobStatus::Active,
            i_am_authorized,
            note: note.unwrap_or("").to_string(),
            created_at: now,
            updated_at: now,
            last_run_at: None,
            next_run_at,
            last_case_id: None,
            last_error: None,
            run_count: 0,
        };
        self.insert(&job)?;
        Ok(job)
    }

    fn insert(&self, job: &MonitorJob) -> Result<()> {
        self.conn.execute(
            r#"INSERT INTO monitor_jobs (
                id, target, profile, interval_minutes, status, i_am_authorized, note,
                created_at, updated_at, last_run_at, next_run_at, last_case_id, last_error, run_count
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)"#,
            params![
                job.id,
                job.target,
                job.profile,
                job.interval_minutes as i64,
                job.status.as_str(),
                if job.i_am_authorized { 1 } else { 0 },
                job.note,
                job.created_at.to_rfc3339(),
                job.updated_at.to_rfc3339(),
                job.last_run_at.map(|t| t.to_rfc3339()),
                job.next_run_at.to_rfc3339(),
                job.last_case_id,
                job.last_error,
                job.run_count as i64,
            ],
        )?;
        Ok(())
    }

    pub fn list(&self, limit: usize) -> Result<Vec<MonitorJob>> {
        let mut stmt = self.conn.prepare(
            r#"SELECT id, target, profile, interval_minutes, status, i_am_authorized, note,
                      created_at, updated_at, last_run_at, next_run_at, last_case_id, last_error, run_count
               FROM monitor_jobs
               ORDER BY next_run_at ASC
               LIMIT ?1"#,
        )?;
        let rows = stmt.query_map(params![limit as i64], row_to_job)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<Option<MonitorJob>> {
        self.conn
            .query_row(
                r#"SELECT id, target, profile, interval_minutes, status, i_am_authorized, note,
                          created_at, updated_at, last_run_at, next_run_at, last_case_id, last_error, run_count
                   FROM monitor_jobs WHERE id = ?1"#,
                params![id],
                row_to_job,
            )
            .optional()
            .context("get monitor job")
    }

    pub fn delete(&self, id: &str) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM monitor_jobs WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    pub fn set_status(&self, id: &str, status: MonitorJobStatus) -> Result<MonitorJob> {
        let now = Utc::now().to_rfc3339();
        let n = self.conn.execute(
            "UPDATE monitor_jobs SET status = ?1, updated_at = ?2 WHERE id = ?3",
            params![status.as_str(), now, id],
        )?;
        if n == 0 {
            bail!("monitor job not found: {id}");
        }
        self.get(id)?
            .ok_or_else(|| anyhow::anyhow!("monitor job missing after update: {id}"))
    }

    pub fn set_interval(&self, id: &str, interval_minutes: u64) -> Result<MonitorJob> {
        let interval_minutes = interval_minutes.max(1);
        let mut job = self
            .get(id)?
            .ok_or_else(|| anyhow::anyhow!("monitor job not found: {id}"))?;
        job.interval_minutes = interval_minutes;
        job.updated_at = Utc::now();
        // Reschedule from now if active
        if matches!(job.status, MonitorJobStatus::Active) {
            let base = job.last_run_at.unwrap_or(job.updated_at);
            job.next_run_at = base + Duration::minutes(interval_minutes as i64);
            if job.next_run_at < Utc::now() {
                job.next_run_at = Utc::now();
            }
        }
        self.update_job(&job)?;
        Ok(job)
    }

    pub fn list_due(&self, now: DateTime<Utc>, limit: usize) -> Result<Vec<MonitorJob>> {
        let mut stmt = self.conn.prepare(
            r#"SELECT id, target, profile, interval_minutes, status, i_am_authorized, note,
                      created_at, updated_at, last_run_at, next_run_at, last_case_id, last_error, run_count
               FROM monitor_jobs
               WHERE status = 'active' AND next_run_at <= ?1
               ORDER BY next_run_at ASC
               LIMIT ?2"#,
        )?;
        let rows = stmt.query_map(params![now.to_rfc3339(), limit as i64], row_to_job)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn update_job(&self, job: &MonitorJob) -> Result<()> {
        self.conn.execute(
            r#"UPDATE monitor_jobs SET
                target = ?2, profile = ?3, interval_minutes = ?4, status = ?5,
                i_am_authorized = ?6, note = ?7, updated_at = ?8, last_run_at = ?9,
                next_run_at = ?10, last_case_id = ?11, last_error = ?12, run_count = ?13
               WHERE id = ?1"#,
            params![
                job.id,
                job.target,
                job.profile,
                job.interval_minutes as i64,
                job.status.as_str(),
                if job.i_am_authorized { 1 } else { 0 },
                job.note,
                job.updated_at.to_rfc3339(),
                job.last_run_at.map(|t| t.to_rfc3339()),
                job.next_run_at.to_rfc3339(),
                job.last_case_id,
                job.last_error,
                job.run_count as i64,
            ],
        )?;
        Ok(())
    }

    pub fn count(&self) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM monitor_jobs", [], |row| row.get(0))?;
        Ok(n.max(0) as usize)
    }
}

fn row_to_job(row: &rusqlite::Row<'_>) -> rusqlite::Result<MonitorJob> {
    let status_raw: String = row.get(4)?;
    let status = MonitorJobStatus::parse(&status_raw).unwrap_or(MonitorJobStatus::Error);
    let auth: i64 = row.get(5)?;
    Ok(MonitorJob {
        id: row.get(0)?,
        target: row.get(1)?,
        profile: row.get(2)?,
        interval_minutes: (row.get::<_, i64>(3)?).max(1) as u64,
        status,
        i_am_authorized: auth != 0,
        note: row.get(6)?,
        created_at: parse_dt(&row.get::<_, String>(7)?),
        updated_at: parse_dt(&row.get::<_, String>(8)?),
        last_run_at: row.get::<_, Option<String>>(9)?.map(|s| parse_dt(&s)),
        next_run_at: parse_dt(&row.get::<_, String>(10)?),
        last_case_id: row.get(11)?,
        last_error: row.get(12)?,
        run_count: (row.get::<_, i64>(13)?).max(0) as u64,
    })
}

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

pub fn default_monitor_db_path() -> PathBuf {
    if let Ok(dir) = std::env::var(ENV_MONITOR_DIR) {
        let p = PathBuf::from(dir);
        if p.extension().is_some() {
            return p;
        }
        return p.join("monitor.db");
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            return parent.join("monitor").join("monitor.db");
        }
    }
    PathBuf::from("monitor").join("monitor.db")
}

/// Build Config from profile name (built-in only for monitor jobs).
pub fn config_for_profile(profile: &str) -> Config {
    ProfileKind::parse(profile)
        .unwrap_or(ProfileKind::Incident)
        .build_config()
}

/// Execute one monitor job: scan → autosave case → diff vs previous → update schedule.
pub fn run_job(store: &MonitorStore, job: &MonitorJob) -> Result<MonitorRunResult> {
    let ran_at = Utc::now();
    if !job.i_am_authorized {
        let mut updated = job.clone();
        updated.last_run_at = Some(ran_at);
        updated.updated_at = ran_at;
        updated.next_run_at = ran_at + Duration::minutes(job.interval_minutes as i64);
        updated.last_error = Some("authorization not acknowledged (i_am_authorized=false)".into());
        updated.status = MonitorJobStatus::Error;
        store.update_job(&updated)?;
        return Ok(MonitorRunResult {
            job_id: job.id.clone(),
            target: job.target.clone(),
            case_id: None,
            previous_case_id: job.last_case_id.clone(),
            open_findings: 0,
            total_findings: 0,
            overall_severity: "Low".into(),
            new_findings: 0,
            removed_findings: 0,
            changed_status: 0,
            duration_secs: 0.0,
            error: updated.last_error.clone(),
            ran_at,
        });
    }

    let config = config_for_profile(&job.profile);
    let profile = ProfileKind::parse(&job.profile);
    let request = ScanRequest {
        targets: vec![job.target.clone()],
        config,
        profile,
        baseline_compare: None,
        baseline_save: None,
        cancel_flag: None,
        authorization_acknowledged: true,
    };

    let scan_result = ScanService::run_blocking(request);
    match scan_result {
        Ok(report) => finalize_success(store, job, report, ran_at),
        Err(e) => {
            let err = format!("{e:#}");
            let mut updated = job.clone();
            updated.last_run_at = Some(ran_at);
            updated.updated_at = ran_at;
            updated.next_run_at = ran_at + Duration::minutes(job.interval_minutes as i64);
            updated.last_error = Some(err.clone());
            updated.run_count = job.run_count.saturating_add(1);
            // Keep active so monitoring continues; surface error on job.
            updated.status = MonitorJobStatus::Active;
            store.update_job(&updated)?;
            Ok(MonitorRunResult {
                job_id: job.id.clone(),
                target: job.target.clone(),
                case_id: None,
                previous_case_id: job.last_case_id.clone(),
                open_findings: 0,
                total_findings: 0,
                overall_severity: "Low".into(),
                new_findings: 0,
                removed_findings: 0,
                changed_status: 0,
                duration_secs: 0.0,
                error: Some(err),
                ran_at,
            })
        }
    }
}

fn finalize_success(
    store: &MonitorStore,
    job: &MonitorJob,
    report: ScanReport,
    ran_at: DateTime<Utc>,
) -> Result<MonitorRunResult> {
    // ScanService already autosaves; re-read latest case for this target if possible.
    let case_store = CaseStore::open_default()?;
    let case_id = find_latest_case_id_for_target(&case_store, &job.target, &report)?;

    // Stamp monitor provenance on the autosaved case so History can show Mon origin.
    if let Some(ref id) = case_id {
        let mon_note = case_store::format_monitor_case_note(&job.id, &job.note);
        if let Ok(Some(rec)) = case_store.get(id) {
            let existing = rec.summary.note.as_deref().unwrap_or("").trim();
            // Do not clobber non-empty analyst notes that are not monitor stamps.
            if existing.is_empty() || case_store::is_monitor_case_note(Some(existing)) {
                if let Err(e) = case_store.set_note(id, &mon_note) {
                    tracing::warn!("failed to stamp monitor case note on {id}: {e}");
                }
            }
        }
    }

    let mut new_findings = 0usize;
    let mut removed_findings = 0usize;
    let mut changed_status = 0usize;
    if let (Some(prev), Some(cur)) = (job.last_case_id.as_deref(), case_id.as_deref()) {
        if let (Ok(Some(left)), Ok(Some(right))) = (case_store.get(prev), case_store.get(cur)) {
            let diff: CaseDiff = case_store::diff_reports(
                &left.summary.id,
                &right.summary.id,
                &left.report,
                &right.report,
            );
            new_findings = diff.added.len();
            removed_findings = diff.removed.len();
            changed_status = diff.changed.len();
        }
    }

    let open_findings = report
        .suspicious_domains
        .iter()
        .filter(|f| matches!(f.status, crate::model::FindingStatus::Open))
        .count();

    let mut updated = job.clone();
    updated.last_run_at = Some(ran_at);
    updated.updated_at = ran_at;
    updated.next_run_at = ran_at + Duration::minutes(job.interval_minutes as i64);
    updated.last_case_id = case_id.clone();
    updated.last_error = None;
    updated.run_count = job.run_count.saturating_add(1);
    updated.status = MonitorJobStatus::Active;
    store.update_job(&updated)?;

    Ok(MonitorRunResult {
        job_id: job.id.clone(),
        target: job.target.clone(),
        case_id,
        previous_case_id: job.last_case_id.clone(),
        open_findings,
        total_findings: report.suspicious_domains.len(),
        overall_severity: format!("{:?}", report.overall_severity),
        new_findings,
        removed_findings,
        changed_status,
        duration_secs: report.duration_secs,
        error: None,
        ran_at,
    })
}

fn find_latest_case_id_for_target(
    store: &CaseStore,
    target: &str,
    report: &ScanReport,
) -> Result<Option<String>> {
    // Prefer newest case whose target matches; fall back to first list entry matching report target.
    let list = store.list(50)?;
    if let Some(s) = list
        .iter()
        .find(|s| s.target == target || s.target == report.target)
    {
        return Ok(Some(s.id.clone()));
    }
    // If multi-target description differs, take newest overall (autosave just wrote).
    Ok(list.first().map(|s| s.id.clone()))
}

/// Run all due jobs once (single tick).
pub fn run_due(store: &MonitorStore, limit: usize) -> Result<MonitorTickSummary> {
    let now = Utc::now();
    let due = store.list_due(now, limit)?;
    let mut results = Vec::new();
    let mut failed = 0usize;
    for job in &due {
        let res = run_job(store, job)?;
        if res.error.is_some() {
            failed += 1;
        }
        results.push(res);
    }
    Ok(MonitorTickSummary {
        schema: MONITOR_SCHEMA.to_string(),
        due_jobs: due.len(),
        ran: results.len(),
        failed,
        results,
    })
}

/// Run a specific job by id regardless of schedule.
pub fn run_once(store: &MonitorStore, id: &str) -> Result<MonitorRunResult> {
    let job = store
        .get(id)?
        .ok_or_else(|| anyhow::anyhow!("monitor job not found: {id}"))?;
    run_job(store, &job)
}

/// Blocking poll loop: tick every `poll_secs` until cancel flag or max_ticks.
pub fn run_loop(
    store: &MonitorStore,
    poll_secs: u64,
    max_ticks: Option<u64>,
    cancel: Option<Arc<AtomicBool>>,
    on_tick: Option<&dyn Fn(&MonitorTickSummary)>,
) -> Result<u64> {
    let poll_secs = poll_secs.max(5);
    let mut ticks = 0u64;
    loop {
        if cancel
            .as_ref()
            .map(|c| c.load(Ordering::Relaxed))
            .unwrap_or(false)
        {
            break;
        }
        let summary = run_due(store, 32)?;
        if let Some(cb) = on_tick {
            cb(&summary);
        }
        ticks += 1;
        if let Some(max) = max_ticks {
            if ticks >= max {
                break;
            }
        }
        // Sleep in small slices for cancel responsiveness
        let slices = (poll_secs * 2).max(1);
        for _ in 0..slices {
            if cancel
                .as_ref()
                .map(|c| c.load(Ordering::Relaxed))
                .unwrap_or(false)
            {
                return Ok(ticks);
            }
            thread::sleep(StdDuration::from_millis(500));
        }
    }
    Ok(ticks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile_dir_for_tests::*;

    // Avoid tempfile crate dependency — use std temp.
    mod tempfile_dir_for_tests {
        use std::path::PathBuf;
        pub fn temp_db() -> PathBuf {
            let mut p = std::env::temp_dir();
            let n = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            p.push(format!("blacklink-mon-test-{n}"));
            std::fs::create_dir_all(&p).ok();
            p.join("monitor.db")
        }
    }

    #[test]
    fn add_list_pause_delete_roundtrip() {
        let path = temp_db();
        let store = MonitorStore::open(&path).unwrap();
        let job = store
            .add(
                "https://monitor.example.com/",
                "quick",
                60,
                true,
                Some("unit"),
                false,
            )
            .unwrap();
        assert!(job.id.starts_with("mon-"));
        assert_eq!(job.interval_minutes, 60);
        assert!(matches!(job.status, MonitorJobStatus::Active));
        assert!(job.next_run_at > job.created_at);

        let list = store.list(10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, job.id);

        let paused = store.set_status(&job.id, MonitorJobStatus::Paused).unwrap();
        assert!(matches!(paused.status, MonitorJobStatus::Paused));

        // Due list empty when paused / future next_run
        let due = store.list_due(Utc::now(), 10).unwrap();
        assert!(due.is_empty());

        assert!(store.delete(&job.id).unwrap());
        assert!(store.get(&job.id).unwrap().is_none());
        let _ = std::fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            let _ = std::fs::remove_dir_all(parent);
        }
    }

    #[test]
    fn due_job_with_past_next_run_is_listed() {
        let path = temp_db();
        let store = MonitorStore::open(&path).unwrap();
        let mut job = store
            .add("https://due.example.com/", "incident", 15, true, None, true)
            .unwrap();
        // Force next_run into the past
        job.next_run_at = Utc::now() - Duration::minutes(1);
        store.update_job(&job).unwrap();
        let due = store.list_due(Utc::now(), 10).unwrap();
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].id, job.id);
        let _ = std::fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            let _ = std::fs::remove_dir_all(parent);
        }
    }

    #[test]
    fn rejects_invalid_target() {
        let path = temp_db();
        let store = MonitorStore::open(&path).unwrap();
        assert!(store
            .add("not-a-url", "quick", 10, true, None, false)
            .is_err());
        let _ = std::fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            let _ = std::fs::remove_dir_all(parent);
        }
    }

    #[test]
    fn monitor_case_note_format_is_stable() {
        let n = case_store::format_monitor_case_note("mon-abc", "");
        assert_eq!(n, "monitor:mon-abc");
        assert!(case_store::is_monitor_case_note(Some(&n)));
        assert_eq!(case_store::monitor_job_id_from_note(Some(&n)), Some("mon-abc"));

        let n2 = case_store::format_monitor_case_note("mon-xyz", " nightly ");
        assert_eq!(n2, "monitor:mon-xyz | nightly");
        assert_eq!(
            case_store::monitor_job_id_from_note(Some(&n2)),
            Some("mon-xyz")
        );
        assert!(!case_store::is_monitor_case_note(Some("analyst note")));
        assert!(!case_store::is_monitor_case_note(None));
    }
}
