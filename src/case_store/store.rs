//! SQLite-backed CaseStore CRUD / export / import / compare.
use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};

use crate::model::ScanReport;
use crate::report;

use super::helpers::{parse_dt, severity_from_str, severity_to_str};
use super::pack_io::{diff_reports, path_looks_like_blcase, read_case_pack, write_case_pack};
use super::types::{CaseDiff, CasePack, CaseRecord, CaseSummary, CASE_SCHEMA};

pub struct CaseStore {
    conn: Connection,
    path: PathBuf,
}

impl CaseStore {
    pub fn default_path() -> PathBuf {
        report::default_export_dir("cases").join("cases.db")
    }

    pub fn open_default() -> Result<Self> {
        Self::open(Self::default_path())
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn =
            Connection::open(&path).with_context(|| format!("open case db {}", path.display()))?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA busy_timeout=5000;
            CREATE TABLE IF NOT EXISTS cases (
                id TEXT PRIMARY KEY,
                target TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                duration_secs REAL NOT NULL,
                total_pages INTEGER NOT NULL,
                total_findings INTEGER NOT NULL,
                open_findings INTEGER NOT NULL,
                overall_severity TEXT NOT NULL,
                profile TEXT,
                note TEXT,
                schema_version TEXT NOT NULL,
                report_json TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_cases_created_at ON cases(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_cases_target ON cases(target);
            "#,
        )?;
        Ok(Self { conn, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn save_report(&self, report: &ScanReport, note: Option<&str>) -> Result<CaseSummary> {
        let now = Utc::now();
        // Millisecond stamps can collide under rapid consecutive saves (tests / batch).
        // Prefer nanoseconds when available; fall back to millis + random suffix.
        let id = match now.timestamp_nanos_opt() {
            Some(ns) => format!("case-{ns}"),
            None => format!(
                "case-{}-{:04x}",
                now.format("%Y%m%dT%H%M%S%.3f"),
                (std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.subsec_nanos())
                    .unwrap_or(0)
                    ^ (std::process::id() as u32))
                    & 0xffff
            ),
        };
        // Ensure fingerprints exist before persistence.
        let mut report = report.clone();
        report.ensure_finding_fingerprints();
        report.rebuild_incident_response();

        let summary = CaseSummary {
            id: id.clone(),
            target: report.target.clone(),
            created_at: report.start_time,
            updated_at: now,
            duration_secs: report.duration_secs,
            total_pages: report.total_pages,
            total_findings: report.suspicious_domains.len(),
            open_findings: report.open_finding_count(),
            overall_severity: report.overall_severity.clone(),
            profile: report.policy_audit.as_ref().and_then(|a| a.profile.clone()),
            note: note.map(|s| s.to_string()),
        };

        let report_json = serde_json::to_string(&report)?;
        self.conn.execute(
            r#"
            INSERT INTO cases(
                id, target, created_at, updated_at, duration_secs, total_pages,
                total_findings, open_findings, overall_severity, profile, note,
                schema_version, report_json
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
            "#,
            params![
                summary.id,
                summary.target,
                summary.created_at.to_rfc3339(),
                summary.updated_at.to_rfc3339(),
                summary.duration_secs,
                summary.total_pages as i64,
                summary.total_findings as i64,
                summary.open_findings as i64,
                severity_to_str(&summary.overall_severity),
                summary.profile,
                summary.note,
                CASE_SCHEMA,
                report_json,
            ],
        )?;
        Ok(summary)
    }

    pub fn update_report(&self, id: &str, report: &ScanReport) -> Result<CaseSummary> {
        let mut report = report.clone();
        report.ensure_finding_fingerprints();
        report.rebuild_incident_response();
        let now = Utc::now();
        let report_json = serde_json::to_string(&report)?;
        let profile = report.policy_audit.as_ref().and_then(|a| a.profile.clone());
        let rows = self.conn.execute(
            r#"
            UPDATE cases SET
                target=?2,
                updated_at=?3,
                duration_secs=?4,
                total_pages=?5,
                total_findings=?6,
                open_findings=?7,
                overall_severity=?8,
                profile=?9,
                report_json=?10
            WHERE id=?1
            "#,
            params![
                id,
                report.target,
                now.to_rfc3339(),
                report.duration_secs,
                report.total_pages as i64,
                report.suspicious_domains.len() as i64,
                report.open_finding_count() as i64,
                severity_to_str(&report.overall_severity),
                profile,
                report_json,
            ],
        )?;
        if rows == 0 {
            anyhow::bail!("case not found: {id}");
        }
        self.get_summary(id)?
            .ok_or_else(|| anyhow::anyhow!("case not found after update: {id}"))
    }

    pub fn set_note(&self, id: &str, note: &str) -> Result<()> {
        let rows = self.conn.execute(
            "UPDATE cases SET note=?2, updated_at=?3 WHERE id=?1",
            params![id, note, Utc::now().to_rfc3339()],
        )?;
        if rows == 0 {
            anyhow::bail!("case not found: {id}");
        }
        Ok(())
    }

    pub fn list(&self, limit: usize) -> Result<Vec<CaseSummary>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, target, created_at, updated_at, duration_secs, total_pages,
                   total_findings, open_findings, overall_severity, profile, note
            FROM cases
            ORDER BY created_at DESC
            LIMIT ?1
            "#,
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(CaseSummary {
                id: row.get(0)?,
                target: row.get(1)?,
                created_at: parse_dt(&row.get::<_, String>(2)?),
                updated_at: parse_dt(&row.get::<_, String>(3)?),
                duration_secs: row.get(4)?,
                total_pages: row.get::<_, i64>(5)? as usize,
                total_findings: row.get::<_, i64>(6)? as usize,
                open_findings: row.get::<_, i64>(7)? as usize,
                overall_severity: severity_from_str(&row.get::<_, String>(8)?),
                profile: row.get(9)?,
                note: row.get(10)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn get_summary(&self, id: &str) -> Result<Option<CaseSummary>> {
        self.conn
            .query_row(
                r#"
                SELECT id, target, created_at, updated_at, duration_secs, total_pages,
                       total_findings, open_findings, overall_severity, profile, note
                FROM cases WHERE id=?1
                "#,
                params![id],
                |row| {
                    Ok(CaseSummary {
                        id: row.get(0)?,
                        target: row.get(1)?,
                        created_at: parse_dt(&row.get::<_, String>(2)?),
                        updated_at: parse_dt(&row.get::<_, String>(3)?),
                        duration_secs: row.get(4)?,
                        total_pages: row.get::<_, i64>(5)? as usize,
                        total_findings: row.get::<_, i64>(6)? as usize,
                        open_findings: row.get::<_, i64>(7)? as usize,
                        overall_severity: severity_from_str(&row.get::<_, String>(8)?),
                        profile: row.get(9)?,
                        note: row.get(10)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn get(&self, id: &str) -> Result<Option<CaseRecord>> {
        let row = self
            .conn
            .query_row(
                r#"
                SELECT id, target, created_at, updated_at, duration_secs, total_pages,
                       total_findings, open_findings, overall_severity, profile, note, report_json
                FROM cases WHERE id=?1
                "#,
                params![id],
                |row| {
                    Ok((
                        CaseSummary {
                            id: row.get(0)?,
                            target: row.get(1)?,
                            created_at: parse_dt(&row.get::<_, String>(2)?),
                            updated_at: parse_dt(&row.get::<_, String>(3)?),
                            duration_secs: row.get(4)?,
                            total_pages: row.get::<_, i64>(5)? as usize,
                            total_findings: row.get::<_, i64>(6)? as usize,
                            open_findings: row.get::<_, i64>(7)? as usize,
                            overall_severity: severity_from_str(&row.get::<_, String>(8)?),
                            profile: row.get(9)?,
                            note: row.get(10)?,
                        },
                        row.get::<_, String>(11)?,
                    ))
                },
            )
            .optional()?;

        let Some((summary, report_json)) = row else {
            return Ok(None);
        };
        let report: ScanReport = serde_json::from_str(&report_json)?;
        Ok(Some(CaseRecord { summary, report }))
    }

    pub fn delete(&self, id: &str) -> Result<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM cases WHERE id=?1", params![id])?;
        Ok(rows > 0)
    }

    pub fn export_json(&self, id: &str, path: &Path) -> Result<()> {
        let record = self
            .get(id)?
            .ok_or_else(|| anyhow::anyhow!("case not found: {id}"))?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let json = serde_json::to_string_pretty(&record)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Export a portable `.blcase` package (CasePack envelope + CaseRecord).
    pub fn export_blcase(&self, id: &str, path: &Path) -> Result<()> {
        let record = self
            .get(id)?
            .ok_or_else(|| anyhow::anyhow!("case not found: {id}"))?;
        write_case_pack(&CasePack::from_record(record), path)
    }

    /// Export a case pipeline artifact by path extension (CLI/GUI History parity).
    ///
    /// - `.blcase` → portable case pack
    /// - `.sarif` → SARIF 2.1 report (packAudit)
    /// - `.html` / `.htm` → HTML report
    /// - `.md` / `.markdown` → IR Markdown
    /// - `.json` → legacy CaseRecord JSON
    ///
    /// Returns a short format label for CLI OK messages.
    pub fn export_by_path(&self, id: &str, path: &Path, zh: bool) -> Result<&'static str> {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let format = if path_looks_like_blcase(path) || name.ends_with(".blcase") {
            "blcase"
        } else if name.ends_with(".sarif") {
            "sarif"
        } else if name.ends_with(".html") || name.ends_with(".htm") {
            "html"
        } else if name.ends_with(".md") || name.ends_with(".markdown") {
            "md"
        } else if name.ends_with(".json") {
            "json"
        } else {
            anyhow::bail!(
                "unsupported case export extension for `{}` (use .json|.blcase|.sarif|.html|.md)",
                path.display()
            );
        };
        let (kind, _ctype, body) = self.export_bytes(id, format, zh)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, body)?;
        Ok(kind)
    }

    /// In-memory pipeline export (API + CLI/GUI parity).
    ///
    /// `format`: json | blcase | sarif | html | md | ir
    /// Returns `(kind, content_type, body)`.
    pub fn export_bytes(
        &self,
        id: &str,
        format: &str,
        zh: bool,
    ) -> Result<(&'static str, &'static str, String)> {
        let fmt = format.trim().to_ascii_lowercase();
        // Validate format before DB lookup so API can return 400 vs 404 correctly.
        match fmt.as_str() {
            "sarif" | "html" | "htm" | "md" | "markdown" | "ir" | "json" | "blcase" | "pack" => {}
            other => anyhow::bail!(
                "unsupported case export format `{other}` (use json|blcase|sarif|html|md)"
            ),
        }
        let record = self
            .get(id)?
            .ok_or_else(|| anyhow::anyhow!("case not found: {id}"))?;
        match fmt.as_str() {
            "sarif" => {
                let body = crate::report::sarif::generate(&record.report)?;
                Ok((
                    "sarif",
                    "application/sarif+json; charset=utf-8",
                    body,
                ))
            }
            "html" | "htm" => {
                let body = crate::report::html::generate(&record.report, zh)?;
                Ok(("html", "text/html; charset=utf-8", body))
            }
            "md" | "markdown" | "ir" => {
                let body = crate::report::incident::generate_markdown(&record.report, zh)?;
                Ok(("ir", "text/markdown; charset=utf-8", body))
            }
            "json" => {
                let body = serde_json::to_string_pretty(&record)?;
                Ok(("json", "application/json; charset=utf-8", body))
            }
            "blcase" | "pack" => {
                let pack = CasePack::from_record(record);
                let body = serde_json::to_string_pretty(&pack)?;
                Ok(("blcase", "application/json; charset=utf-8", body))
            }
            other => anyhow::bail!(
                "unsupported case export format `{other}` (use json|blcase|sarif|html|md)"
            ),
        }
    }

    /// Import a `.blcase` or bare CaseRecord JSON into the local case DB (upsert by id).
    /// Returns the saved summary.
    pub fn import_blcase(&self, path: &Path) -> Result<CaseSummary> {
        let pack = read_case_pack(path)?;
        pack.validate()?;
        self.upsert_record(&pack.case)
    }

    /// Upsert a full CaseRecord (used by `.blcase` import).
    pub fn upsert_record(&self, record: &CaseRecord) -> Result<CaseSummary> {
        let summary = &record.summary;
        let report_json =
            serde_json::to_string(&record.report).context("serialize report for case upsert")?;
        let now = Utc::now().to_rfc3339();
        let created = summary.created_at.to_rfc3339();
        let updated = if summary.updated_at.timestamp() > 0 {
            summary.updated_at.to_rfc3339()
        } else {
            now.clone()
        };
        self.conn.execute(
            r#"
            INSERT INTO cases (
                id, target, created_at, updated_at, duration_secs, total_pages,
                total_findings, open_findings, overall_severity, profile, note,
                schema_version, report_json
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
            ON CONFLICT(id) DO UPDATE SET
                target=excluded.target,
                updated_at=excluded.updated_at,
                duration_secs=excluded.duration_secs,
                total_pages=excluded.total_pages,
                total_findings=excluded.total_findings,
                open_findings=excluded.open_findings,
                overall_severity=excluded.overall_severity,
                profile=excluded.profile,
                note=excluded.note,
                schema_version=excluded.schema_version,
                report_json=excluded.report_json
            "#,
            params![
                summary.id,
                summary.target,
                created,
                updated,
                summary.duration_secs,
                summary.total_pages as i64,
                summary.total_findings as i64,
                summary.open_findings as i64,
                severity_to_str(&summary.overall_severity),
                summary.profile,
                summary.note,
                CASE_SCHEMA,
                report_json,
            ],
        )?;
        self.get_summary(&summary.id)?
            .ok_or_else(|| anyhow::anyhow!("case upsert failed to re-read {}", summary.id))
    }

    /// Compare two persisted cases by finding fingerprint.
    pub fn compare(&self, left_id: &str, right_id: &str) -> Result<CaseDiff> {
        let left = self
            .get(left_id)?
            .ok_or_else(|| anyhow::anyhow!("case not found: {left_id}"))?;
        let right = self
            .get(right_id)?
            .ok_or_else(|| anyhow::anyhow!("case not found: {right_id}"))?;
        Ok(diff_reports(
            &left.summary.id,
            &right.summary.id,
            &left.report,
            &right.report,
        ))
    }

    pub fn count(&self) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM cases", [], |row| row.get(0))?;
        Ok(n.max(0) as usize)
    }
}
