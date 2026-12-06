//! BlackLink Scanner core library.
//!
//! Modular layout (enterprise maintainability):
//! - `service` — scan orchestration (CLI/GUI/API call this, never re-implement crawl/detect)
//! - `crawler` — spider + parser peels
//! - `detector` — threat package, heuristics, enrich, bounded caches + recycle
//! - `resource` — shared footprint caps and recycle helpers (GUI F1 / CLI help: ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence)
//! - `report` / `case_store` / `baseline` / `allowlist` — IR product surfaces
//! - `api` / `monitor` / `gui` / `cli` — shells with parity rules
//!
//! Secure development defaults: defensive IR only, loopback API default,
//! authorization acknowledgment, RAII cleanup, no host hardening side-effects.

pub mod allowlist;
pub mod api;
pub mod baseline;
pub mod case_store;
pub mod cli;
pub mod config;
pub mod contracts;
pub mod crawler;
pub mod detector;
pub mod enterprise_source;
pub mod gui;
pub mod i18n;
pub mod labels;
pub mod model;
pub mod monitor;
pub mod profile;
pub mod report;
pub mod resource;
pub mod scan_state;
pub mod service;
