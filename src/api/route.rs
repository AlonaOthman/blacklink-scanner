//! Request routing for the local loopback API.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use serde_json::json;

use super::http::parse_query;
use super::{ApiHealth, ApiScanBody, ApiTriageBody, SharedState, API_SCHEMA};
use crate::case_store::CaseStore;
use crate::model::{FindingStatus, ScanReport};
use crate::profile::ProfileKind;
use crate::service::{ScanRequest, ScanService};

pub(super) fn route(
    state: &SharedState,
    method: &str,
    path: &str,
    body: &str,
) -> Result<(u16, serde_json::Value)> {
    let (path, query) = match path.split_once('?') {
        Some((p, q)) => (p, q),
        None => (path, ""),
    };
    let query_map = parse_query(query);

    match (method, path) {
        ("GET", "/api/v1/health") | ("GET", "/health") | ("GET", "/") => {
            let cases = CaseStore::open_default()
                .ok()
                .and_then(|s| s.count().ok())
                .unwrap_or(0);
            Ok((
                200,
                json!(ApiHealth {
                    schema: API_SCHEMA.to_string(),
                    ok: true,
                    tool_version: env!("CARGO_PKG_VERSION").to_string(),
                    bind: state.cfg.bind.clone(),
                    auth_required: state
                        .cfg
                        .token
                        .as_ref()
                        .map(|t| !t.trim().is_empty())
                        .unwrap_or(false),
                    cases,
                    uptime_secs: state.started.elapsed().as_secs(),
                }),
            ))
        }
        ("GET", "/api/v1/version") => Ok((
            200,
            json!({
                "ok": true,
                "schema": API_SCHEMA,
                "tool_version": env!("CARGO_PKG_VERSION"),
            }),
        )),
        ("GET", "/api/v1/cases") => {
            let store = CaseStore::open_default()?;
            let list = store.list(100)?;
            let cases: Vec<serde_json::Value> = list
                .iter()
                .map(|s| {
                    json!({
                        "id": s.id,
                        "target": s.target,
                        "created_at": s.created_at,
                        "updated_at": s.updated_at,
                        "duration_secs": s.duration_secs,
                        "total_pages": s.total_pages,
                        "total_findings": s.total_findings,
                        "open_findings": s.open_findings,
                        "overall_severity": s.overall_severity,
                        "profile": s.profile,
                        "note": s.note,
                        "monitor_origin": s.is_monitor_origin(),
                        "monitor_job_id": s.monitor_job_id(),
                    })
                })
                .collect();
            let monitor_origin_count = cases
                .iter()
                .filter(|c| c.get("monitor_origin").and_then(|v| v.as_bool()).unwrap_or(false))
                .count();
            Ok((
                200,
                json!({
                    "ok": true,
                    "count": cases.len(),
                    "monitor_origin_count": monitor_origin_count,
                    "cases": cases,
                }),
            ))
        }
        (m, p) if m == "GET" && p.starts_with("/api/v1/cases/") => {
            let rest = p.trim_start_matches("/api/v1/cases/");
            if rest.is_empty() {
                return Ok((404, json!({"ok": false, "error": "not found"})));
            }
            // Sub-routes: /cases/{id}/findings | /cases/{id}/evidence
            let (id, sub) = match rest.split_once('/') {
                Some((id, sub)) => (id, Some(sub)),
                None => (rest, None),
            };
            if id.is_empty() || id.contains('/') {
                return Ok((404, json!({"ok": false, "error": "not found"})));
            }
            let store = CaseStore::open_default()?;
            let Some(record) = store.get(id)? else {
                return Ok((
                    404,
                    json!({"ok": false, "error": "case not found", "id": id}),
                ));
            };
            match sub {
                None => Ok((
                    200,
                    json!({
                        "ok": true,
                        "case": record,
                    }),
                )),
                Some("findings") | Some("findings/") => {
                    // Query string already stripped in route(); filters via body not available on GET.
                    // Optional: parse from original path is unavailable — use defaults + full list.
                    // Callers can filter client-side; JSON includes evidence_density + timeline.
                    let mut rows: Vec<_> = record.report.suspicious_domains.iter().collect();
                    rows.sort_by(|a, b| {
                        let score = |f: &crate::model::DetectionResult| {
                            (matches!(f.status, FindingStatus::Open) as u8) * 4
                                + (f.has_injection_occurrence() as u8) * 2
                                + (f.has_hidden_occurrence() as u8)
                        };
                        score(b)
                            .cmp(&score(a))
                            .then_with(|| b.severity.cmp(&a.severity))
                            .then_with(|| b.confidence_score.cmp(&a.confidence_score))
                    });
                    let findings: Vec<_> = rows
                        .iter()
                        .map(|f| {
                            let dens = f.evidence_density();
                            json!({
                                "domain": f.domain,
                                "fingerprint": f.fingerprint,
                                "threat_type": f.threat_type,
                                "severity": f.severity,
                                "status": f.status,
                                "confidence": f.confidence_score,
                                "matched_rule": f.matched_rule,
                                "has_hidden_occurrence": f.has_hidden_occurrence(),
                                "has_injection_occurrence": f.has_injection_occurrence(),
                                "evidence_density": {
                                    "total_occurrences": dens.total_occurrences,
                                    "hidden_count": dens.hidden_count,
                                    "injection_count": dens.injection_count,
                                    "unique_pages": dens.unique_pages,
                                    "unique_source_files": dens.unique_source_files,
                                    "chip_line": f.evidence_tag_chip_line(),
                                },
                                "evidence_timeline": f.evidence_timeline().iter().map(|s| json!({
                                    "step": s.step,
                                    "badge": s.priority_badge(),
                                    "source_tag": s.source_tag,
                                    "visible": s.visible,
                                    "is_injection": s.is_injection,
                                    "page_url": s.page_url,
                                    "link_url": s.link_url,
                                    "source_file": s.source_file,
                                    "line_hint": s.line_hint,
                                    "snippet": s.snippet,
                                })).collect::<Vec<_>>(),
                            })
                        })
                        .collect();
                    Ok((
                        200,
                        json!({
                            "ok": true,
                            "case_id": id,
                            "count": findings.len(),
                            "findings": findings,
                        }),
                    ))
                }
                Some(sub) if sub.starts_with("evidence") => {
                    // Prefer ?fingerprint=…; also support /evidence/{fp}
                    let fp_part = sub.trim_start_matches("evidence").trim_start_matches('/');
                    let fp_q = query_map
                        .get("fingerprint")
                        .map(|s| s.to_ascii_lowercase())
                        .filter(|s| !s.is_empty())
                        .or_else(|| {
                            if fp_part.is_empty() {
                                None
                            } else {
                                Some(fp_part.to_ascii_lowercase())
                            }
                        });
                    let mut rows: Vec<_> = record.report.suspicious_domains.iter().collect();
                    rows.sort_by(|a, b| {
                        let score = |f: &crate::model::DetectionResult| {
                            (matches!(f.status, FindingStatus::Open) as u8) * 4
                                + (f.has_injection_occurrence() as u8) * 2
                                + (f.has_hidden_occurrence() as u8)
                        };
                        score(b)
                            .cmp(&score(a))
                            .then_with(|| b.severity.cmp(&a.severity))
                    });
                    let selected = rows.into_iter().find(|f| {
                        if let Some(ref q) = fp_q {
                            let key = if f.fingerprint.is_empty() {
                                f.domain.as_str()
                            } else {
                                f.fingerprint.as_str()
                            };
                            key.to_ascii_lowercase().contains(q.as_str())
                                || f.domain.to_ascii_lowercase().contains(q.as_str())
                        } else {
                            true
                        }
                    });
                    let Some(f) = selected else {
                        return Ok((
                            404,
                            json!({"ok": false, "error": "finding not found", "case_id": id}),
                        ));
                    };
                    let dens = f.evidence_density();
                    let timeline: Vec<_> = f
                        .evidence_timeline()
                        .iter()
                        .map(|s| {
                            json!({
                                "step": s.step,
                                "badge": s.priority_badge(),
                                "priority": s.priority_label(false),
                                "source_tag": s.source_tag,
                                "visible": s.visible,
                                "is_injection": s.is_injection,
                                "page_url": s.page_url,
                                "link_url": s.link_url,
                                "source_file": s.source_file,
                                "line_hint": s.line_hint,
                                "snippet": s.snippet,
                                "line": s.format_line(false),
                            })
                        })
                        .collect();
                    Ok((
                        200,
                        json!({
                            "ok": true,
                            "case_id": id,
                            "domain": f.domain,
                            "fingerprint": f.fingerprint,
                            "threat_type": f.threat_type,
                            "severity": f.severity,
                            "status": f.status,
                            "confidence": f.confidence_score,
                            "matched_rule": f.matched_rule,
                            "evidence_density": {
                                "total_occurrences": dens.total_occurrences,
                                "hidden_count": dens.hidden_count,
                                "injection_count": dens.injection_count,
                                "unique_pages": dens.unique_pages,
                                "unique_source_files": dens.unique_source_files,
                                "chip_line": f.evidence_tag_chip_line(),
                            },
                            "evidence_timeline": timeline,
                            "timeline_total": dens.total_occurrences,
                        }),
                    ))
                }
                Some(other) => Ok((
                    404,
                    json!({"ok": false, "error": "unknown case sub-route", "sub": other}),
                )),
            }
        }
        ("POST", "/api/v1/scan") => {
            let body: ApiScanBody = if body.trim().is_empty() {
                bail!("JSON body required for POST /api/v1/scan");
            } else {
                serde_json::from_str(body).context("parse scan JSON body")?
            };
            let report = run_scan_job(state, body)?;
            Ok((
                200,
                json!({
                    "ok": true,
                    "report": report,
                }),
            ))
        }
        (m, p) if m == "POST" && p.starts_with("/api/v1/cases/") && p.ends_with("/triage") => {
            let mid = p
                .trim_start_matches("/api/v1/cases/")
                .trim_end_matches("/triage")
                .trim_end_matches('/');
            if mid.is_empty() || mid.contains('/') {
                return Ok((404, json!({"ok": false, "error": "not found"})));
            }
            let body: ApiTriageBody = serde_json::from_str(body).context("parse triage JSON")?;
            let store = CaseStore::open_default()?;
            let Some(mut record) = store.get(mid)? else {
                return Ok((
                    404,
                    json!({"ok": false, "error": "case not found", "id": mid}),
                ));
            };
            let status = match body.status.as_deref() {
                None => None,
                Some(raw) => Some(parse_status(raw)?),
            };
            if status.is_none() && body.note.is_none() {
                bail!("provide status and/or note");
            }
            let ok = record.report.apply_finding_triage(
                &body.fingerprint,
                status.clone(),
                body.note.clone(),
            );
            if !ok {
                return Ok((
                    404,
                    json!({
                        "ok": false,
                        "error": "finding not found",
                        "fingerprint": body.fingerprint,
                    }),
                ));
            }
            let summary = store.update_report(mid, &record.report)?;
            Ok((
                200,
                json!({
                    "ok": true,
                    "summary": summary,
                    "status": status.map(|s| format!("{s:?}")),
                }),
            ))
        }
        ("GET", "/api/v1/monitor/jobs") | ("GET", "/api/v1/monitor") => {
            use crate::monitor::MonitorStore;
            let store = MonitorStore::open_default()?;
            let limit = query_map
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(100);
            let jobs = store.list(limit)?;
            Ok((
                200,
                json!({
                    "ok": true,
                    "schema": crate::monitor::MONITOR_SCHEMA,
                    "count": jobs.len(),
                    "path": store.path().display().to_string(),
                    "jobs": jobs,
                }),
            ))
        }
        ("POST", "/api/v1/monitor/jobs") => {
            use crate::monitor::MonitorStore;
            #[derive(Deserialize)]
            struct Body {
                target: String,
                #[serde(default)]
                profile: Option<String>,
                #[serde(default)]
                interval_minutes: Option<u64>,
                #[serde(default)]
                i_am_authorized: bool,
                #[serde(default)]
                note: Option<String>,
                #[serde(default)]
                run_now: bool,
            }
            let body: Body = serde_json::from_str(body).context("parse monitor job JSON")?;
            let store = MonitorStore::open_default()?;
            let job = store.add(
                &body.target,
                body.profile.as_deref().unwrap_or("incident"),
                body.interval_minutes.unwrap_or(60),
                body.i_am_authorized,
                body.note.as_deref(),
                body.run_now,
            )?;
            Ok((200, json!({"ok": true, "job": job})))
        }
        (m, p) if m == "GET" && p.starts_with("/api/v1/monitor/jobs/") => {
            use crate::monitor::MonitorStore;
            let id = p.trim_start_matches("/api/v1/monitor/jobs/");
            if id.is_empty() || id.contains('/') {
                return Ok((404, json!({"ok": false, "error": "not found"})));
            }
            let store = MonitorStore::open_default()?;
            match store.get(id)? {
                Some(job) => Ok((200, json!({"ok": true, "job": job}))),
                None => Ok((
                    404,
                    json!({"ok": false, "error": "job not found", "id": id}),
                )),
            }
        }
        (m, p)
            if m == "POST" && p.starts_with("/api/v1/monitor/jobs/") && p.ends_with("/pause") =>
        {
            use crate::monitor::{MonitorJobStatus, MonitorStore};
            let id = p
                .trim_start_matches("/api/v1/monitor/jobs/")
                .trim_end_matches("/pause")
                .trim_end_matches('/');
            let store = MonitorStore::open_default()?;
            let job = store.set_status(id, MonitorJobStatus::Paused)?;
            Ok((200, json!({"ok": true, "job": job})))
        }
        (m, p)
            if m == "POST" && p.starts_with("/api/v1/monitor/jobs/") && p.ends_with("/resume") =>
        {
            use crate::monitor::{MonitorJobStatus, MonitorStore};
            let id = p
                .trim_start_matches("/api/v1/monitor/jobs/")
                .trim_end_matches("/resume")
                .trim_end_matches('/');
            let store = MonitorStore::open_default()?;
            let job = store.set_status(id, MonitorJobStatus::Active)?;
            Ok((200, json!({"ok": true, "job": job})))
        }
        (m, p) if m == "POST" && p.starts_with("/api/v1/monitor/jobs/") && p.ends_with("/run") => {
            use crate::monitor::{run_once, MonitorStore};
            let id = p
                .trim_start_matches("/api/v1/monitor/jobs/")
                .trim_end_matches("/run")
                .trim_end_matches('/');
            let store = MonitorStore::open_default()?;
            let res = run_once(&store, id)?;
            Ok((200, json!({"ok": true, "result": res})))
        }
        (m, p) if m == "DELETE" && p.starts_with("/api/v1/monitor/jobs/") => {
            use crate::monitor::MonitorStore;
            let id = p.trim_start_matches("/api/v1/monitor/jobs/");
            if id.is_empty() || id.contains('/') {
                return Ok((404, json!({"ok": false, "error": "not found"})));
            }
            let store = MonitorStore::open_default()?;
            let ok = store.delete(id)?;
            if ok {
                Ok((200, json!({"ok": true, "deleted": id})))
            } else {
                Ok((
                    404,
                    json!({"ok": false, "error": "job not found", "id": id}),
                ))
            }
        }
        ("POST", "/api/v1/monitor/tick") => {
            use crate::monitor::{run_due, MonitorStore};
            let limit = query_map
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(32);
            // optional JSON body override
            let limit = if !body.trim().is_empty() {
                #[derive(Deserialize)]
                struct TickBody {
                    #[serde(default)]
                    limit: Option<usize>,
                }
                if let Ok(b) = serde_json::from_str::<TickBody>(body) {
                    b.limit.unwrap_or(limit)
                } else {
                    limit
                }
            } else {
                limit
            };
            let store = MonitorStore::open_default()?;
            let summary = run_due(&store, limit)?;
            Ok((200, json!({"ok": true, "summary": summary})))
        }
        ("OPTIONS", _) => Ok((204, json!({}))),
        _ => Ok((
            404,
            json!({
                "ok": false,
                "error": "not found",
                "method": method,
                "path": path,
            }),
        )),
    }
}

pub(super) fn parse_status(raw: &str) -> Result<FindingStatus> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "open" | "o" => Ok(FindingStatus::Open),
        "confirmed" | "c" | "confirm" => Ok(FindingStatus::Confirmed),
        "false_positive" | "false-positive" | "falsepositive" | "fp" | "f" => {
            Ok(FindingStatus::FalsePositive)
        }
        "suppressed" | "s" | "suppress" => Ok(FindingStatus::Suppressed),
        other => bail!("invalid status `{other}` (open|confirmed|false_positive|suppressed)"),
    }
}

pub(super) fn run_scan_job(state: &SharedState, body: ApiScanBody) -> Result<ScanReport> {
    let _guard = state
        .scan_lock
        .lock()
        .map_err(|_| anyhow::anyhow!("scan lock poisoned"))?;

    if !body.i_am_authorized {
        bail!("i_am_authorized must be true (authorized IR only; recorded in policy_audit)");
    }

    let mut targets = body.targets.clone();
    if let Some(t) = body.target.as_deref() {
        if !t.trim().is_empty() {
            targets.push(t.to_string());
        }
    }
    targets.retain(|t| !t.trim().is_empty());
    if targets.is_empty() {
        bail!("targets (or target) required");
    }

    let profile_name = body
        .profile
        .as_deref()
        .unwrap_or(state.cfg.default_profile.as_str());
    let profile = ProfileKind::parse(profile_name)
        .ok_or_else(|| anyhow::anyhow!("unknown profile `{profile_name}`"))?;
    let mut config = profile.build_config();
    // One apply path for API → Config (CLI/GUI parity; contracts lock this).
    super::apply_api_scan_body_to_config(&mut config, &body);
    let save_case = body.save_case;

    let request = ScanRequest {
        targets,
        config,
        profile: Some(profile),
        baseline_compare: None,
        baseline_save: None,
        cancel_flag: None,
        authorization_acknowledged: true,
    };

    // ScanService::run is async; use a local runtime.
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("create tokio runtime for API scan")?;
    let report = rt.block_on(ScanService::run(request, None))?;

    if save_case {
        let _ = crate::case_store::autosave_report(&report);
    }
    Ok(report)
}


/// GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase&lang=zh|en
///
/// Returns `None` when the path is not an export route (fall through to JSON router).
pub(super) fn try_case_export_route(
    path: &str,
) -> Option<Result<(u16, &'static str, String, &'static str, String)>> {
    let (path_only, query) = match path.split_once('?') {
        Some((p, q)) => (p, q),
        None => (path, ""),
    };
    let prefix = "/api/v1/cases/";
    let Some(rest) = path_only.strip_prefix(prefix) else {
        return None;
    };
    let Some((id, sub)) = rest.split_once('/') else {
        return None;
    };
    let sub = sub.trim_end_matches('/');
    if sub != "export" {
        return None;
    }
    if id.is_empty() || id.contains('/') {
        return Some(Ok((
            404,
            "application/json; charset=utf-8",
            serde_json::to_string(&json!({"ok": false, "error": "not found"})).unwrap_or_default(),
            "json",
            String::new(),
        )));
    }
    let query_map = parse_query(query);
    let fmt = query_map
        .get("format")
        .map(|s| s.as_str())
        .unwrap_or("sarif");
    let zh = matches!(
        query_map.get("lang").map(|s| s.as_str()),
        Some("zh") | Some("zh-cn") | Some("zh_cn")
    );
    Some((|| {
        let store = CaseStore::open_default()?;
        match store.export_bytes(id, fmt, zh) {
            Ok((kind, content_type, body)) => Ok((200, content_type, body, kind, id.to_string())),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("case not found") {
                    let body = serde_json::to_string(&json!({
                        "ok": false,
                        "error": "case not found",
                        "id": id
                    }))?;
                    Ok((
                        404,
                        "application/json; charset=utf-8",
                        body,
                        "json",
                        id.to_string(),
                    ))
                } else if msg.contains("unsupported case export format") {
                    let body = serde_json::to_string(&json!({
                        "ok": false,
                        "error": msg,
                        "hint": "format=json|blcase|sarif|html|md"
                    }))?;
                    Ok((
                        400,
                        "application/json; charset=utf-8",
                        body,
                        "json",
                        id.to_string(),
                    ))
                } else {
                    Err(e)
                }
            }
        }
    })())
}

