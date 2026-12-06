//! SQLite scan-state DB for resume/queue recovery (WAL, batched writes).
//!
//! Prevents unbounded in-memory frontier growth across restarts; pairs with resource caps.

use anyhow::Result;
use rusqlite::{params, Connection};
use std::path::Path;

pub struct ScanState {
    conn: Connection,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TaskResume {
    Resume { accumulated_secs: f64 },
    Fresh,
}

impl ScanState {
    pub fn open(path: &str) -> Result<Self> {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let conn = Connection::open(path)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA wal_autocheckpoint=1000;
            PRAGMA busy_timeout=5000;
            "#,
        )?;
        let has_legacy_page_links = conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name='page_links' LIMIT 1",
                [],
                |_| Ok(true),
            )
            .unwrap_or(false);
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS crawl_queue (
                url TEXT PRIMARY KEY,
                depth INTEGER NOT NULL,
                status TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS scan_meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#,
        )?;
        if has_legacy_page_links {
            conn.execute_batch("DROP TABLE IF EXISTS page_links; VACUUM;")?;
        }
        Ok(Self { conn })
    }

    pub fn prepare_task(&self, target: &str, resume_enabled: bool) -> Result<TaskResume> {
        let existing_target = self.get_meta("target")?;
        let existing_status = self.get_meta("status")?;
        let should_resume = resume_enabled
            && existing_target.as_deref() == Some(target)
            && existing_status.as_deref() == Some("running");

        if should_resume {
            self.set_meta("updated_at", &chrono::Utc::now().to_rfc3339())?;
            let accumulated_secs = self
                .get_meta("elapsed_secs")?
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0);
            return Ok(TaskResume::Resume { accumulated_secs });
        }

        self.reset_task_rows()?;
        self.set_meta("target", target)?;
        self.set_meta("status", "running")?;
        self.set_meta("elapsed_secs", "0")?;
        self.set_meta("started_at", &chrono::Utc::now().to_rfc3339())?;
        self.set_meta("updated_at", &chrono::Utc::now().to_rfc3339())?;
        Ok(TaskResume::Fresh)
    }

    pub fn save_elapsed_secs(&self, elapsed_secs: f64) -> Result<()> {
        self.set_meta("elapsed_secs", &format!("{:.3}", elapsed_secs))?;
        self.set_meta("updated_at", &chrono::Utc::now().to_rfc3339())
    }

    pub fn mark_task_completed(&self) -> Result<()> {
        self.set_meta("status", "completed")?;
        self.set_meta("updated_at", &chrono::Utc::now().to_rfc3339())
    }

    pub fn mark_task_cancelled(&self) -> Result<()> {
        self.set_meta("status", "cancelled")?;
        self.set_meta("updated_at", &chrono::Utc::now().to_rfc3339())
    }

    pub fn enqueue_many<I>(&self, urls: I) -> Result<()>
    where
        I: IntoIterator<Item = (String, usize)>,
    {
        let now = chrono::Utc::now().to_rfc3339();
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR IGNORE INTO crawl_queue(url, depth, status, updated_at)
                 VALUES(?1, ?2, 'queued', ?3)",
            )?;
            for (url, depth) in urls {
                stmt.execute(params![url, depth as i64, now])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn mark_visited(&self, url: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO crawl_queue(url, depth, status, updated_at) VALUES(?1, 0, 'visited', ?2)
             ON CONFLICT(url) DO UPDATE SET status='visited', updated_at=excluded.updated_at",
            params![url, chrono::Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn mark_in_progress(&self, url: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO crawl_queue(url, depth, status, updated_at) VALUES(?1, 0, 'in_progress', ?2)
             ON CONFLICT(url) DO UPDATE SET status='in_progress', updated_at=excluded.updated_at",
            params![url, chrono::Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn load_queued(&self) -> Result<Vec<(String, usize)>> {
        let mut stmt = self.conn.prepare(
            "SELECT url, depth FROM crawl_queue WHERE status IN ('queued', 'in_progress') ORDER BY depth ASC, updated_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let url: String = row.get(0)?;
            let depth: i64 = row.get(1)?;
            Ok((url, depth.max(0) as usize))
        })?;

        let mut queued = Vec::new();
        for row in rows {
            queued.push(row?);
        }
        Ok(queued)
    }

    pub fn load_visited(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT url FROM crawl_queue WHERE status='visited'")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;

        let mut visited = Vec::new();
        for row in rows {
            visited.push(row?);
        }
        Ok(visited)
    }

    fn reset_task_rows(&self) -> Result<()> {
        self.conn.execute("DELETE FROM crawl_queue", [])?;
        Ok(())
    }

    fn get_meta(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM scan_meta WHERE key=?1")?;
        let mut rows = stmt.query([key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO scan_meta(key, value) VALUES(?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_queue_and_visited_state() {
        let path = std::env::temp_dir().join(format!(
            "blacklink-state-test-{}.db",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let path_str = path.to_string_lossy().to_string();

        {
            let state = ScanState::open(&path_str).unwrap();
            assert_eq!(
                state.prepare_task("https://example.com", true).unwrap(),
                TaskResume::Fresh
            );
            state
                .enqueue_many([
                    ("https://example.com/a".to_string(), 1),
                    ("https://example.com/b".to_string(), 2),
                    ("https://example.com/c".to_string(), 3),
                ])
                .unwrap();
            state.mark_in_progress("https://example.com/c").unwrap();
            state.mark_visited("https://example.com/a").unwrap();
        }

        let state = ScanState::open(&path_str).unwrap();
        let queued = state.load_queued().unwrap();
        let visited = state.load_visited().unwrap();

        assert_eq!(
            queued,
            vec![
                ("https://example.com/b".to_string(), 2),
                ("https://example.com/c".to_string(), 3)
            ]
        );
        assert_eq!(visited, vec!["https://example.com/a".to_string()]);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn resumes_only_running_matching_task() {
        let path = std::env::temp_dir().join(format!(
            "blacklink-task-test-{}.db",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let path_str = path.to_string_lossy().to_string();

        let state = ScanState::open(&path_str).unwrap();
        assert_eq!(
            state.prepare_task("https://example.com", true).unwrap(),
            TaskResume::Fresh
        );
        state
            .enqueue_many([("https://example.com/a".to_string(), 1)])
            .unwrap();
        state.save_elapsed_secs(12.5).unwrap();
        assert_eq!(
            state.prepare_task("https://example.com", true).unwrap(),
            TaskResume::Resume {
                accumulated_secs: 12.5
            }
        );
        state.mark_task_cancelled().unwrap();
        assert_eq!(
            state.prepare_task("https://example.com", true).unwrap(),
            TaskResume::Fresh
        );
        state
            .enqueue_many([("https://example.com/b".to_string(), 1)])
            .unwrap();
        assert_eq!(
            state.prepare_task("https://other.example", true).unwrap(),
            TaskResume::Fresh
        );
        assert!(state.load_queued().unwrap().is_empty());

        let _ = std::fs::remove_file(path);
    }
}
