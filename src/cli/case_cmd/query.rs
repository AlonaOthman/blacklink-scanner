//! Case CLI query surfaces: findings / evidence / iocs / show.
use super::helpers::{parse_finding_status, parse_severity};
use super::super::Lang;
use crate::case_store::CaseStore;

pub(super) fn findings(
    store: &CaseStore,
    lang: Lang,
    id: String,
    format: String,
    only_status: Option<String>,
    contains: Option<String>,
    hidden_only: bool,
    injection_only: bool,
    source_tag: Option<String>,
    min_severity: Option<String>,
    limit: usize,
    timeline: bool,
    timeline_limit: usize,
) -> anyhow::Result<()> {

    let Some(record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let only = match only_status.as_deref() {
        None => None,
        Some(raw) => Some(parse_finding_status(raw)?),
    };
    let min_sev = match min_severity.as_deref() {
        None => None,
        Some(raw) => Some(parse_severity(raw)?),
    };
    let fps = record.report.finding_fingerprints_matching_ex(
        only.as_ref(),
        contains.as_deref(),
        hidden_only,
        injection_only,
        min_sev.as_ref(),
        source_tag.as_deref(),
    );
    let fps_set: std::collections::BTreeSet<_> = fps.into_iter().collect();
    let mut rows: Vec<&crate::model::DetectionResult> = record
        .report
        .suspicious_domains
        .iter()
        .filter(|f| {
            let key = if f.fingerprint.is_empty() {
                f.domain.as_str()
            } else {
                f.fingerprint.as_str()
            };
            fps_set.contains(key)
        })
        .collect();
    rows.sort_by(|a, b| {
        let score = |f: &crate::model::DetectionResult| {
            (matches!(f.status, crate::model::FindingStatus::Open) as u8) * 4
                + (f.has_injection_occurrence() as u8) * 2
                + (f.has_hidden_occurrence() as u8)
        };
        score(b)
            .cmp(&score(a))
            .then_with(|| b.severity.cmp(&a.severity))
            .then_with(|| b.confidence_score.cmp(&a.confidence_score))
    });
    // Duty priority order (open + injection/hidden first); optional limit for text.
    if format.eq_ignore_ascii_case("json") {
        let payload: Vec<_> = rows
            .iter()
            .map(|f| {
                let dens = f.evidence_density();
                serde_json::json!({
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
                        "tag_counts": dens.tag_counts.iter().map(|(t,n)| serde_json::json!({"tag": t, "count": n})).collect::<Vec<_>>(),
                        "primary_tags": dens.primary_tags,
                        "chip_line": f.evidence_tag_chip_line(),
                    },
                    "occurrences": f.occurrences.iter().map(|o| serde_json::json!({
                        "page_url": o.page_url,
                        "link_url": o.link_url,
                        "source_tag": o.source_tag,
                        "visible": o.visible,
                        "snippet": o.snippet,
                        "source_file": o.source_file,
                        "line_hint": o.line_hint,
                    })).collect::<Vec<_>>(),
                    "evidence_timeline": f.evidence_timeline().iter().map(|s| serde_json::json!({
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
                        "line": s.format_line(matches!(lang, Lang::Zh)),
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else {
        println!(
            "{}: {} | {}: {} | filters: hidden_only={} injection_only={} source_tag={:?} contains={:?}",
            lang.t("案件", "Case"),
            id,
            lang.t("匹配", "Matched"),
            rows.len(),
            hidden_only,
            injection_only,
            source_tag,
            contains
        );
        for (i, f) in rows.into_iter().take(limit).enumerate() {
            let badges = format!(
                "{}{}",
                if f.has_hidden_occurrence() { "H" } else { "-" },
                if f.has_injection_occurrence() {
                    "I"
                } else {
                    "-"
                }
            );
            println!(
                "[{}] [{}] {} | {} | {} | {} | {}%",
                i + 1,
                badges,
                f.domain,
                f.threat_type,
                f.severity,
                f.status,
                f.confidence_score
            );
            println!("    fp={} rule={}", f.fingerprint, f.matched_rule);
            {
                let dens = f.evidence_density();
                println!(
                    "    {}={} hidden={} inject={} pages={} files={} tags={}",
                    lang.t("证据密度", "evidence"),
                    dens.total_occurrences,
                    dens.hidden_count,
                    dens.injection_count,
                    dens.unique_pages,
                    dens.unique_source_files,
                    f.evidence_tag_chip_line_localized(matches!(lang, Lang::Zh))
                );
            }
            // Evidence timeline (review-ordered): compact by default, full with --timeline.
            let zh = matches!(lang, Lang::Zh);
            let max_steps = if timeline {
                if timeline_limit == 0 {
                    None
                } else {
                    Some(timeline_limit)
                }
            } else {
                Some(3.min(if timeline_limit == 0 {
                    3
                } else {
                    timeline_limit
                }))
            };
            let lines = f.format_evidence_timeline_text(zh, max_steps);
            if !lines.is_empty() {
                println!("    {}:", lang.t("证据时间线", "evidence timeline"));
                for line in &lines {
                    println!("      {line}");
                }
                let shown = lines.len();
                let total = f.occurrences.len();
                if shown < total {
                    println!(
                        "      ... +{} {} (case evidence --fingerprint {} --limit 0)",
                        total - shown,
                        lang.t("更多步骤", "more steps"),
                        if f.fingerprint.is_empty() {
                            f.domain.as_str()
                        } else {
                            f.fingerprint.as_str()
                        }
                    );
                }
            }
        }
    }
        
    Ok(())
}

pub(super) fn evidence(
    store: &CaseStore,
    lang: Lang,
    id: String,
    fingerprint: Option<String>,
    contains: Option<String>,
    format: String,
    limit: usize,
    hidden_only: bool,
    injection_only: bool,
    source_tag: Option<String>,
) -> anyhow::Result<()> {

    let Some(record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let fp_q = fingerprint
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    let contains_q = contains
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    let tag_q = source_tag
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    let mut rows: Vec<&crate::model::DetectionResult> = record
        .report
        .suspicious_domains
        .iter()
        .filter(|f| {
            if hidden_only && !f.has_hidden_occurrence() {
                return false;
            }
            if injection_only && !f.has_injection_occurrence() {
                return false;
            }
            if let Some(ref t) = tag_q {
                if !f.has_source_tag_containing(t) {
                    return false;
                }
            }
            if let Some(ref q) = fp_q {
                let key = if f.fingerprint.is_empty() {
                    f.domain.as_str()
                } else {
                    f.fingerprint.as_str()
                };
                if !(key.to_ascii_lowercase().contains(q.as_str())
                    || f.domain.to_ascii_lowercase().contains(q.as_str()))
                {
                    return false;
                }
            }
            if let Some(ref q) = contains_q {
                let hay = format!(
                    "{} {} {} {}",
                    f.domain, f.fingerprint, f.matched_rule, f.threat_type
                )
                .to_ascii_lowercase();
                if !hay.contains(q.as_str()) {
                    return false;
                }
            }
            true
        })
        .collect();

    rows.sort_by(|a, b| {
        let score = |f: &crate::model::DetectionResult| {
            (matches!(f.status, crate::model::FindingStatus::Open) as u8) * 4
                + (f.has_injection_occurrence() as u8) * 2
                + (f.has_hidden_occurrence() as u8)
        };
        score(b)
            .cmp(&score(a))
            .then_with(|| b.severity.cmp(&a.severity))
            .then_with(|| b.confidence_score.cmp(&a.confidence_score))
    });

    let Some(f) = rows.first().copied() else {
        anyhow::bail!("{}: {}", lang.t("未匹配到发现状态", "No Matching Finding Status"), id);
    };
    let zh = matches!(lang, Lang::Zh);
    let max_steps = if limit == 0 { None } else { Some(limit) };
    let timeline = f.evidence_timeline();
    let dens = f.evidence_density();

    if format.eq_ignore_ascii_case("json") {
        let steps: Vec<_> = timeline
            .iter()
            .take(max_steps.unwrap_or(timeline.len()))
            .map(|s| {
                serde_json::json!({
                    "step": s.step,
                    "badge": s.priority_badge(),
                    "priority": s.priority_label(zh),
                    "source_tag": s.source_tag,
                    "visible": s.visible,
                    "is_injection": s.is_injection,
                    "page_url": s.page_url,
                    "link_url": s.link_url,
                    "source_file": s.source_file,
                    "line_hint": s.line_hint,
                    "snippet": s.snippet,
                    "line": s.format_line(zh),
                })
            })
            .collect();
        let payload = serde_json::json!({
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
            "evidence_timeline": steps,
            "timeline_total": timeline.len(),
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else {
        println!(
            "{}: {} | {} | {} | {}% | fp={}",
            lang.t("证据时间线", "Evidence Timeline Heading"),
            f.domain,
            f.severity,
            f.status,
            f.confidence_score,
            f.fingerprint
        );
        println!(
            "  {}={} hidden={} inject={} pages={} files={} tags={}",
            lang.t("证据密度", "evidence"),
            dens.total_occurrences,
            dens.hidden_count,
            dens.injection_count,
            dens.unique_pages,
            dens.unique_source_files,
            f.evidence_tag_chip_line_localized(matches!(lang, Lang::Zh))
        );
        println!(
            "  {} (I={} H={} V={}):",
            lang.t(
                "时间线顺序: 注入 → 隐藏 → 可见",
                "order: injection → hidden → visible"
            ),
            dens.injection_count,
            dens.hidden_count,
            dens.total_occurrences.saturating_sub(dens.hidden_count),
        );
        let lines = f.format_evidence_timeline_text(zh, max_steps);
        for line in &lines {
            println!("  {line}");
        }
        let shown = lines.len();
        if shown < timeline.len() {
            println!(
                "  ... +{} {} (--limit 0 for all)",
                timeline.len() - shown,
                lang.t("更多步骤", "more steps")
            );
        }
    }
        
    Ok(())
}

pub(super) fn iocs(
    store: &CaseStore,
    lang: Lang,
    id: String,
    format: String,
    only_status: Option<String>,
    contains: Option<String>,
    hidden_only: bool,
    injection_only: bool,
    source_tag: Option<String>,
    min_severity: Option<String>,
    output: Option<String>,
) -> anyhow::Result<()> {

    let Some(record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let only = match only_status.as_deref() {
        None => None,
        Some(raw) => Some(parse_finding_status(raw)?),
    };
    let min_sev = match min_severity.as_deref() {
        None => None,
        Some(raw) => Some(parse_severity(raw)?),
    };
    let iocs = record.report.collect_iocs_matching_ex(
        only.as_ref(),
        contains.as_deref(),
        hidden_only,
        injection_only,
        min_sev.as_ref(),
        source_tag.as_deref(),
    );
    let body = match format.to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&serde_json::json!({
            "case_id": id,
            "filters": {
                "only_status": only_status,
                "contains": contains,
                "hidden_only": hidden_only,
                "injection_only": injection_only,
                "source_tag": source_tag,
                "min_severity": min_severity,
            },
            "domain_count": iocs.domains.len(),
            "url_count": iocs.urls.len(),
            "domains": iocs.domains,
            "urls": iocs.urls,
            "fingerprints": iocs.fingerprints,
        }))?,
        "csv" => iocs.to_csv(),
        "domains" => iocs.domains_text(),
        "urls" => iocs.urls_text(),
        _ => {
            let mut text = format!(
                "{}: {} | domains={} urls={} | filters: hidden_only={} injection_only={} source_tag={:?} contains={:?} min_severity={:?} only_status={:?}\n",
                lang.t("案件", "Case"),
                id,
                iocs.domains.len(),
                iocs.urls.len(),
                hidden_only,
                injection_only,
                source_tag,
                contains,
                min_severity,
                only_status
            );
            text.push_str(&iocs.to_text());
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text
        }
    };
    if let Some(path) = output {
        std::fs::write(&path, &body)?;
        println!(
            "{}: {} (domains={} urls={})",
            lang.t("IOC 已导出状态", "IOCs Exported Status"),
            path,
            iocs.domains.len(),
            iocs.urls.len()
        );
    } else {
        print!("{body}");
        if !body.ends_with('\n') {
            println!();
        }
    }
        
    Ok(())
}

pub(super) fn show(
    store: &CaseStore,
    lang: Lang,
    id: String,
) -> anyhow::Result<()> {

    let Some(record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let s = &record.summary;
    let r = &record.report;
    println!("{}: {}", lang.t("案件", "Case"), s.id);
    println!("{}: {}", lang.t("目标", "Target"), s.target);
    println!(
        "{}: {} | {}: {:.1}s | {}: {}",
        lang.t("严重级别", "Severity"),
        s.overall_severity,
        lang.t("耗时", "Duration"),
        s.duration_secs,
        lang.t("页面", "Pages"),
        s.total_pages
    );
    println!(
        "{}: {} / {} | {}: {}",
        lang.t("发现", "Findings"),
        s.open_findings,
        s.total_findings,
        lang.t("配置档", "Profile"),
        s.profile.as_deref().unwrap_or("-")
    );
    if let Some(note) = &s.note {
        println!("{}: {}", lang.t("备注", "Note"), note);
    }
    if let Some(audit) = &r.policy_audit {
        println!(
            "{}: depth={} workers={} dns={} verify={}",
            lang.t("策略审计", "Policy Audit Heading"),
            audit.max_depth,
            audit.concurrency,
            audit.enable_dns_resolution,
            audit.verify_external_redirects
        );
    }
    println!();
    let hidden_n = r
        .suspicious_domains
        .iter()
        .filter(|f| f.has_hidden_occurrence())
        .count();
    let inject_n = r
        .suspicious_domains
        .iter()
        .filter(|f| f.has_injection_occurrence())
        .count();
    println!(
        "{}: {} | {}: {} | CLI: case findings {} --hidden-only",
        lang.t("含隐藏位置", "Hidden Placement Label"),
        hidden_n,
        lang.t("含注入/混淆", "Injection/Obfuscation Label"),
        inject_n,
        id
    );
    for (i, f) in r.suspicious_domains.iter().enumerate() {
        let badges = format!(
            "{}{}",
            if f.has_hidden_occurrence() { "H" } else { "-" },
            if f.has_injection_occurrence() {
                "I"
            } else {
                "-"
            }
        );
        println!(
            "[{}] [{}] {} | {} | {} | {} | {}%",
            i + 1,
            badges,
            f.domain,
            f.threat_type,
            f.severity,
            f.status,
            f.confidence_score
        );
        println!("    fp={}", f.fingerprint);
    }
        
    Ok(())
}

