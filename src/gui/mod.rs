//! Desktop Analyst Workspace shell (egui).
//!
//! Thin shell over `ScanService` / `CaseStore` / monitor + local API helpers.
//! Resource policy: `crate::resource` (F1 discoverability: ~4FPS · ~500ms · ~3s · log Simple120/Full400 · mid-scan ~16 · progress ~8 · free evidence).

mod app;
mod gui_prefs;
mod theme;
mod widgets;

pub use app::run;
