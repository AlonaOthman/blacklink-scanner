//! Lightweight GUI preference persistence (welcome wizard + simple mode).
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuiPrefs {
    /// User has dismissed the first-run welcome wizard.
    #[serde(default)]
    pub welcome_seen: bool,
    /// Guided simple mode (progressive disclosure).
    #[serde(default = "default_true")]
    pub ui_simple: bool,
    /// Log side panel visibility.
    #[serde(default)]
    pub show_log_panel: bool,
    /// After scan with open findings, jump to Findings (guided simple).
    #[serde(default = "default_true")]
    pub post_scan_jump_findings: bool,
    /// UI language: "zh" | "en" (default zh).
    #[serde(default = "default_lang_zh")]
    pub language: String,
}

fn default_lang_zh() -> String {
    "zh".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for GuiPrefs {
    fn default() -> Self {
        Self {
            welcome_seen: false,
            ui_simple: true,
            show_log_panel: false,
            post_scan_jump_findings: true,
            language: "zh".to_string(),
        }
    }
}

pub fn prefs_path() -> PathBuf {
    crate::report::default_export_dir("cases").join("gui-prefs.json")
}

pub fn load_prefs() -> GuiPrefs {
    let path = prefs_path();
    match std::fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => GuiPrefs::default(),
    }
}

pub fn save_prefs(prefs: &GuiPrefs) {
    let path = prefs_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(raw) = serde_json::to_string_pretty(prefs) {
        let _ = std::fs::write(path, raw);
    }
}
