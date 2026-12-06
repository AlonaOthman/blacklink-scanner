//! Report exporters (terminal / HTML / JSON / IR Markdown / SARIF).
//!
//! Prefer streaming and default export paths beside the executable; heavy GUI buffers reclaim via `crate::resource` policy.

pub mod html;
pub mod incident;
pub mod json;
pub mod sarif;
pub mod terminal;

use std::path::PathBuf;

pub fn default_export_path(filename: &str) -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(filename)))
        .unwrap_or_else(|| PathBuf::from(filename))
}

pub fn default_export_dir(dirname: &str) -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(dirname)))
        .unwrap_or_else(|| PathBuf::from(dirname))
}
