//! Local loopback HTTP API for internal automation (Phase 5 platformization).
//!
//! Design goals (security-tool / IR first):
//! - Bind **loopback only** by default (`127.0.0.1` / `::1`) — never 0.0.0.0 unless forced
//! - Optional bearer token (`Authorization: Bearer …` or `X-BlackLink-Token`)
//! - Thin shell over `ScanService` + `CaseStore` (same core as CLI/GUI)
//! - Synchronous request handlers for auditability; scan is blocking JSON for MVP
//! - Defensive IR only — no remote code execution, no exploit generation
//! - Resource policy shared via `crate::resource` (GUI F1 / CLI help: ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8)

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};
use std::thread;
use std::time::Duration;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::Config;


mod client;
mod http;
pub(super) mod route; // try_case_export_route used by http intercept... actually http uses route::
#[cfg(test)]
mod tests;

pub use client::fetch_health;


pub const API_SCHEMA: &str = "blacklink.local-api.v1";
pub const DEFAULT_BIND: &str = "127.0.0.1:8787";
pub const ENV_API_TOKEN: &str = "BLACKLINK_API_TOKEN";

#[derive(Debug, Clone)]
pub struct ApiServerConfig {
    /// Host:port. Host must be loopback unless `allow_non_loopback`.
    pub bind: String,
    /// Optional shared secret. Empty = no auth (local trusted host only).
    pub token: Option<String>,
    /// Refuse to bind non-loopback addresses unless true.
    pub allow_non_loopback: bool,
    /// Default scan profile when request omits profile.
    pub default_profile: String,
}

impl Default for ApiServerConfig {
    fn default() -> Self {
        Self {
            bind: DEFAULT_BIND.to_string(),
            token: None,
            allow_non_loopback: false,
            default_profile: "incident".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiHealth {
    pub schema: String,
    pub ok: bool,
    pub tool_version: String,
    pub bind: String,
    pub auth_required: bool,
    pub cases: usize,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApiScanBody {
    /// One or more target URLs.
    #[serde(default)]
    pub targets: Vec<String>,
    /// Single target alias.
    #[serde(default)]
    pub target: Option<String>,
    /// Profile: quick|incident|deep|offline (default server default).
    #[serde(default)]
    pub profile: Option<String>,
    /// Must be true — recorded in policy_audit.authorization_acknowledged.
    #[serde(default)]
    pub i_am_authorized: bool,
    /// Optional max depth override.
    #[serde(default)]
    pub max_depth: Option<usize>,
    #[serde(default)]
    pub max_pages: Option<usize>,
    #[serde(default)]
    pub concurrency: Option<usize>,
    /// Disable heuristics.
    #[serde(default)]
    pub no_heuristic: bool,
    /// Declarative extract-pack paths (CLI `--extract-pack` / GUI Scenario packs / policy_audit.extract_packs).
    #[serde(default)]
    pub extract_packs: Vec<String>,
    /// Declarative heuristic-pack paths (CLI `--heuristic-pack` / GUI / policy_audit.heuristic_packs).
    #[serde(default)]
    pub heuristic_packs: Vec<String>,
    /// Optional HMAC key file for heuristic-pack integrity (CLI `--heuristic-pack-signing-key`).
    #[serde(default)]
    pub heuristic_pack_signing_key: Option<String>,
    /// Require valid HMAC on every heuristic-pack (CLI `--require-heuristic-pack-signature`).
    #[serde(default)]
    pub require_heuristic_pack_signature: bool,
    /// Block following external redirects into private/link-local/loopback (default true; CLI `--allow-private-redirects` inverts).
    #[serde(default = "default_true")]
    pub block_private_redirects: bool,
    /// Autosave to case store (default true).
    #[serde(default = "default_true")]
    pub save_case: bool,
}

fn default_true() -> bool {
    true
}

/// Apply user-facing scan overrides from local API body onto a profile-built `Config`.
///
/// Single source of truth for API → core knobs so CLI/GUI/API stay one product surface
/// (Detection-as-Data packs, heuristic master, private-redirect default).
pub fn apply_api_scan_body_to_config(config: &mut Config, body: &ApiScanBody) {
    if let Some(d) = body.max_depth {
        config.crawler.max_depth = d;
    }
    if let Some(p) = body.max_pages {
        config.crawler.max_pages = p;
    }
    if let Some(c) = body.concurrency {
        config.crawler.concurrency = c;
    }
    if body.no_heuristic {
        config.detect.set_heuristic_master(false);
    }
    let extract_packs: Vec<String> = body
        .extract_packs
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if !extract_packs.is_empty() {
        config.crawler.extract_packs = extract_packs;
    }
    let heuristic_packs: Vec<String> = body
        .heuristic_packs
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if !heuristic_packs.is_empty() {
        config.detect.heuristic_packs = heuristic_packs;
    }
    if let Some(key) = body
        .heuristic_pack_signing_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        config.detect.heuristic_pack_signing_key = Some(key.to_string());
    }
    config.detect.heuristic_pack_require_signature = body.require_heuristic_pack_signature;
    config.detect.block_private_redirects = body.block_private_redirects;
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApiTriageBody {
    pub fingerprint: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub(super) struct SharedState {
    pub(super) cfg: ApiServerConfig,
    pub(super) started: std::time::Instant,
    pub(super) requests: Arc<AtomicU64>,
    pub(super) stop: Arc<AtomicBool>,
    pub(super) scan_lock: Arc<Mutex<()>>,
}

/// Resolve token from explicit value or `BLACKLINK_API_TOKEN`.
pub fn resolve_api_token(explicit: Option<&str>) -> Option<String> {
    if let Some(t) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(t.to_string());
    }
    std::env::var(ENV_API_TOKEN)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn parse_bind_addr(bind: &str, allow_non_loopback: bool) -> Result<SocketAddr> {
    let addr: SocketAddr = bind
        .parse()
        .with_context(|| format!("invalid bind address `{bind}` (expected host:port)"))?;
    if !allow_non_loopback && !addr.ip().is_loopback() {
        bail!(
            "refusing to bind non-loopback address {} (pass --allow-non-loopback only for trusted networks)",
            addr.ip()
        );
    }
    Ok(addr)
}

/// Bind loopback (or allowed) listener without entering the accept loop.
pub fn bind_listener(cfg: &ApiServerConfig) -> Result<TcpListener> {
    let addr = parse_bind_addr(&cfg.bind, cfg.allow_non_loopback)?;
    let listener =
        TcpListener::bind(addr).with_context(|| format!("failed to bind local API on {addr}"))?;
    listener
        .set_nonblocking(false)
        .context("set listener blocking")?;
    Ok(listener)
}

/// Blocking serve loop (runs until stop flag or listener failure).
pub fn serve(cfg: ApiServerConfig) -> Result<()> {
    let listener = bind_listener(&cfg)?;
    serve_listener(listener, cfg)
}

/// Accept-loop on an already-bound listener (enterprise: bind vs accept split for GUI readiness).
pub fn serve_listener(listener: TcpListener, cfg: ApiServerConfig) -> Result<()> {
    let addr = listener.local_addr().unwrap_or_else(|_| {
        parse_bind_addr(&cfg.bind, cfg.allow_non_loopback)
            .unwrap_or_else(|_| SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8787))
    });

    let state = Arc::new(SharedState {
        cfg: cfg.clone(),
        started: std::time::Instant::now(),
        requests: Arc::new(AtomicU64::new(0)),
        stop: Arc::new(AtomicBool::new(false)),
        scan_lock: Arc::new(Mutex::new(())),
    });

    tracing::info!(
        "Local API listening on http://{} (auth={}) schema={}",
        addr,
        if cfg.token.as_ref().map(|t| !t.is_empty()).unwrap_or(false) {
            "required"
        } else {
            "none"
        },
        API_SCHEMA
    );
    eprintln!("\x1b[1;32m[OK]\x1b[0m Local API listening on http://{addr}");
    eprintln!("  schema={API_SCHEMA}");
    eprintln!(
        "  auth={}",
        if cfg.token.as_ref().map(|t| !t.is_empty()).unwrap_or(false) {
            "Bearer / X-BlackLink-Token required"
        } else {
            "disabled (loopback trusted)"
        }
    );
    eprintln!("  GET  /api/v1/health");
    eprintln!("  GET  /api/v1/cases");
    eprintln!("  GET  /api/v1/cases/{{id}}");
    eprintln!("  GET  /api/v1/cases/{{id}}/findings");
    eprintln!("  GET  /api/v1/cases/{{id}}/evidence?fingerprint=");
    eprintln!("  GET  /api/v1/cases/{{id}}/export?format=sarif|html|md|json|blcase");
    eprintln!("  GET  /api/v1/monitor/jobs");
    eprintln!("  POST /api/v1/monitor/jobs");
    eprintln!("  POST /api/v1/monitor/tick");
    eprintln!("  POST /api/v1/scan");
    eprintln!("  POST /api/v1/cases/{{id}}/triage");
    eprintln!("  Ctrl+C to stop");

    // Accept loop. On Windows, blocking accept is interrupted when process exits.
    for conn in listener.incoming() {
        if state.stop.load(Ordering::Relaxed) {
            break;
        }
        match conn {
            Ok(stream) => {
                let st = Arc::clone(&state);
                thread::spawn(move || {
                    if let Err(e) = http::handle_client(stream, st) {
                        tracing::debug!("API connection error: {e:#}");
                    }
                });
            }
            Err(e) => {
                tracing::warn!("API accept error: {e}");
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
    Ok(())
}

