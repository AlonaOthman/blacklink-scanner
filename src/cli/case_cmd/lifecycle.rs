//! Case CLI lifecycle / handoff: triage, list, inventory, export, compare.
use super::helpers::{parse_finding_status, parse_severity};
use super::super::Lang;
use crate::case_store::CaseStore;

pub(super) fn triage(
    store: &CaseStore,
    lang: Lang,
    id: String,
    fingerprint: String,
    status: Option<String>,
    note: Option<String>,
) -> anyhow::Result<()> {

    let Some(mut record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let parsed_status = match status.as_deref() {
        None => None,
        Some(raw) => Some(parse_finding_status(raw)?),
    };
    if parsed_status.is_none() && note.is_none() {
        anyhow::bail!(
            "{}",
            lang.t(
                "请至少指定 --status 或 --note提示",
                "Provide At Least --status Or --note Hint"
            )
        );
    }
    let ok = record.report.apply_finding_triage(
        &fingerprint,
        parsed_status.clone(),
        note.clone(),
    );
    if !ok {
        anyhow::bail!(
            "{}: {}",
            lang.t("未找到发现状态", "Finding Not Found Status"),
            fingerprint
        );
    }
    let summary = store.update_report(&id, &record.report)?;
    println!(
        "[1;32m[OK][0m {} {} -> open={}/{}",
        lang.t("已分诊", "Triaged"),
        fingerprint,
        summary.open_findings,
        summary.total_findings
    );
    if let Some(st) = parsed_status {
        println!("  status={st}");
    }
    if let Some(n) = note {
        println!("  note={n}");
    }
        
    Ok(())
}

pub(super) fn bulk_triage(
    store: &CaseStore,
    lang: Lang,
    id: String,
    status: Option<String>,
    note: Option<String>,
    only_status: Option<String>,
    contains: Option<String>,
    hidden_only: bool,
    injection_only: bool,
    source_tag: Option<String>,
    min_severity: Option<String>,
    from_file: Option<String>,
    fingerprints: Vec<String>,
) -> anyhow::Result<()> {

    let Some(mut record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let parsed_status = match status.as_deref() {
        None => None,
        Some(raw) => Some(parse_finding_status(raw)?),
    };
    let only = match only_status.as_deref() {
        None => None,
        Some(raw) => Some(parse_finding_status(raw)?),
    };
    let min_sev = match min_severity.as_deref() {
        None => None,
        Some(raw) => Some(parse_severity(raw)?),
    };
    if parsed_status.is_none() && note.is_none() {
        anyhow::bail!(
            "{}",
            lang.t(
                "请至少指定 --status 或 --note提示",
                "Provide At Least --status Or --note Hint"
            )
        );
    }

    let mut selectors: Vec<String> = fingerprints;
    if let Some(path) = from_file {
        let content = std::fs::read_to_string(&path)
            .map_err(|e| anyhow::anyhow!("read {}: {e}", path))?;
        for line in content.lines() {
            let line = line.trim().trim_start_matches('\u{feff}');
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            selectors.push(line.to_string());
        }
    }
    if selectors.is_empty() {
        selectors = record.report.finding_fingerprints_matching_ex(
            only.as_ref(),
            contains.as_deref(),
            hidden_only,
            injection_only,
            min_sev.as_ref(),
            source_tag.as_deref(),
        );
    } else if only.is_some()
        || contains
            .as_ref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
        || hidden_only
        || injection_only
        || source_tag
            .as_ref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
        || min_sev.is_some()
    {
        let allowed: std::collections::BTreeSet<String> = record
            .report
            .finding_fingerprints_matching_ex(
                only.as_ref(),
                contains.as_deref(),
                hidden_only,
                injection_only,
                min_sev.as_ref(),
                source_tag.as_deref(),
            )
            .into_iter()
            .collect();
        selectors.retain(|s| {
            allowed.contains(s)
                || record.report.suspicious_domains.iter().any(|f| {
                    (f.fingerprint == *s || f.domain == *s)
                        && only.as_ref().map(|st| &f.status == st).unwrap_or(true)
                })
        });
    }
    if selectors.is_empty() {
        anyhow::bail!(
            "{}",
            lang.t("没有匹配的发现可分诊状态", "No Matching Findings To Triage Status")
        );
    }

    let updated = record.report.bulk_apply_finding_triage(
        &selectors,
        parsed_status.clone(),
        note.clone(),
    );
    store.update_report(&id, &record.report)?;
    println!(
        "\x1b[1;32m[OK]\x1b[0m {}: {} ({})",
        lang.t("批量分诊完成状态", "Bulk Triage Complete Status"),
        updated,
        lang.t("条", "finding(s)")
    );
    if let Some(st) = &parsed_status {
        println!("  {}: {:?}", lang.t("状态", "Status"), st);
    }
    if let Some(n) = note {
        println!("  {}: {}", lang.t("备注", "Note"), n);
    }
        
    Ok(())
}

pub(super) fn status(store: &CaseStore, lang: Lang) -> anyhow::Result<()> {

    println!(
        "{}: {}",
        lang.t("案件库路径", "Case Database Path Label"),
        store.path().display()
    );
    println!("{}: {}", lang.t("案件数量", "Case Count"), store.count()?);
        
    Ok(())
}

pub(super) fn list(
    store: &CaseStore,
    lang: Lang,
    limit: usize,
    monitor_only: bool,
) -> anyhow::Result<()> {

    let rows = store.list(limit)?;
    let rows: Vec<_> = if monitor_only {
        rows.into_iter()
            .filter(|r| r.is_monitor_origin())
            .collect()
    } else {
        rows
    };
    if rows.is_empty() {
        if monitor_only {
            println!(
                "{}",
                lang.t(
                    "暂无监控来源案件（note=monitor:<job_id>）。先 monitor tick 或取消 --monitor-only。",
                    "No monitor-origin cases (note=monitor:<job_id>). Run monitor tick or drop --monitor-only.",
                )
            );
        } else {
            println!("{}", lang.t("暂无历史案件状态。", "No Cases Saved Yet Status."));
        }
        return Ok(());
    }
    println!(
        "{:<28} {:<8} {:>5} {:>5} {:<6} {:<10} {}",
        lang.t("ID", "ID"),
        lang.t("等级", "Severity"),
        lang.t("开放", "Open"),
        lang.t("总数", "Total"),
        lang.t("来源", "Origin"),
        lang.t("配置档", "Profile"),
        lang.t("目标", "Target")
    );
    let mut mon_n = 0usize;
    for row in &rows {
        let origin = if row.is_monitor_origin() {
            mon_n += 1;
            lang.t("监控", "Mon")
        } else {
            lang.t("扫描", "Scan")
        };
        println!(
            "{:<28} {:<8} {:>5} {:>5} {:<6} {:<10} {}",
            row.id,
            format!("{}", row.overall_severity),
            row.open_findings,
            row.total_findings,
            origin,
            row.profile.as_deref().unwrap_or("-"),
            row.target
        );
    }
    if mon_n > 0 {
        println!(
            "{}: {} | note=monitor:<job_id> | GUI History Mon badge parity",
            lang.t("监控来源案件", "Monitor-Origin Cases Count"),
            mon_n
        );
    }
    Ok(())
}

pub(super) fn inventory(
    store: &CaseStore,
    lang: Lang,
    id: String,
    format: String,
    limit: usize,
    suspicious_only: bool,
) -> anyhow::Result<()> {

    let Some(record) = store.get(&id)? else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    };
    let inv = record.report.inventory();
    if format.eq_ignore_ascii_case("json") {
        let hosts: Vec<_> = inv
            .hosts
            .into_iter()
            .filter(|h| !suspicious_only || h.finding_count > 0)
            .take(if limit == 0 { usize::MAX } else { limit })
            .collect();
        let out = serde_json::json!({
            "case_id": record.summary.id,
            "target": record.summary.target,
            "external_urls": inv.external_urls,
            "external_hosts": inv.external_hosts,
            "suspicious_hosts": inv.suspicious_hosts,
            "open_suspicious_hosts": inv.open_suspicious_hosts,
            "hosts": hosts,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!(
            "{}: {} | {}: {}",
            lang.t("案件", "Case"),
            record.summary.id,
            lang.t("目标", "Target"),
            record.summary.target
        );
        println!(
            "{}: {} | {}: {} | {}: {} | {}: {}",
            lang.t("外链URL", "External URLs Count"),
            inv.external_urls,
            lang.t("外链主机", "External Hosts Count"),
            inv.external_hosts,
            lang.t("可疑主机", "Suspicious Hosts Count"),
            inv.suspicious_hosts,
            lang.t("开放可疑", "Open Suspicious Count"),
            inv.open_suspicious_hosts
        );
        let mut printed = 0usize;
        for h in inv
            .hosts
            .iter()
            .filter(|h| !suspicious_only || h.finding_count > 0)
        {
            if limit > 0 && printed >= limit {
                break;
            }
            let sev = h
                .max_severity
                .as_ref()
                .map(|s| format!("{s:?}"))
                .unwrap_or_else(|| "-".into());
            println!(
                "  {host} | urls={urls} | findings={fc} open={open} | sev={sev}",
                host = h.host,
                urls = h.url_count,
                fc = h.finding_count,
                open = h.open_finding_count,
                sev = sev
            );
            if !h.sample_urls.is_empty() {
                for u in h.sample_urls.iter().take(2) {
                    println!("      - {u}");
                }
            }
            printed += 1;
        }
        if printed == 0 {
            println!("{}", lang.t("（无资产条目）", "(no inventory rows)"));
        }
    }
        
    Ok(())
}

pub(super) fn note(store: &CaseStore, lang: Lang, id: String, note: String) -> anyhow::Result<()> {

    store.set_note(&id, &note)?;
    println!(
        "[1;32m[OK][0m {} {} -> {}",
        lang.t("已更新案件备注状态", "Updated Case Note Status"),
        id,
        note
    );
        
    Ok(())
}

pub(super) fn export(store: &CaseStore, lang: Lang, id: String, output: String) -> anyhow::Result<()> {

    let out = std::path::Path::new(&output);
    let zh = matches!(lang, Lang::Zh);
    let kind = store.export_by_path(&id, out, zh)?;
    match kind {
        "blcase" => println!(
            "\x1b[1;32m[OK]\x1b[0m {} {} -> {} ({})",
            lang.t("已导出案件包状态", "Exported Case Pack Status"),
            id,
            output,
            crate::case_store::CASE_PACK_SCHEMA
        ),
        "sarif" => println!(
            "\x1b[1;32m[OK]\x1b[0m {} {} -> {} (SARIF + packAudit)",
            lang.t("已导出案件 SARIF状态", "Exported Case SARIF Status"),
            id,
            output
        ),
        "html" => println!(
            "\x1b[1;32m[OK]\x1b[0m {} {} -> {}",
            lang.t("已导出案件 HTML状态", "Exported Case HTML Status"),
            id,
            output
        ),
        "ir" => println!(
            "\x1b[1;32m[OK]\x1b[0m {} {} -> {}",
            lang.t("已导出案件 IR状态", "Exported Case IR Markdown Status"),
            id,
            output
        ),
        _ => println!(
            "\x1b[1;32m[OK]\x1b[0m {} {} -> {} ({})",
            lang.t("已导出案件状态", "Exported Case Status"),
            id,
            output,
            kind
        ),
    }
        
    Ok(())
}

pub(super) fn export_pack(store: &CaseStore, lang: Lang, id: String, output: String) -> anyhow::Result<()> {

    store.export_blcase(&id, std::path::Path::new(&output))?;
    println!(
        "\x1b[1;32m[OK]\x1b[0m {} {} -> {} ({})",
        lang.t("已导出案件包状态", "Exported Case Pack Status"),
        id,
        output,
        crate::case_store::CASE_PACK_SCHEMA
    );
        
    Ok(())
}

pub(super) fn import_pack(store: &CaseStore, lang: Lang, path: String) -> anyhow::Result<()> {

    let summary = store.import_blcase(std::path::Path::new(&path))?;
    println!(
        "\x1b[1;32m[OK]\x1b[0m {} {} | {}={} | {}={} | {}={}",
        lang.t("已导入案件包状态", "Imported Case Pack Status"),
        summary.id,
        lang.t("目标", "target"),
        summary.target,
        lang.t("发现", "findings"),
        summary.total_findings,
        lang.t("开放", "open"),
        summary.open_findings
    );
    if let Some(note) = summary.note.as_ref() {
        if !note.is_empty() {
            println!("  {}: {}", lang.t("备注", "note"), note);
        }
    }
        
    Ok(())
}

pub(super) fn delete(store: &CaseStore, lang: Lang, id: String) -> anyhow::Result<()> {

    if store.delete(&id)? {
        println!(
            "\x1b[1;32m[OK]\x1b[0m {} {}",
            lang.t("已删除案件状态", "Deleted Case Status"),
            id
        );
    } else {
        anyhow::bail!("{}: {}", lang.t("未找到案件状态", "Case Not Found Status"), id);
    }
        
    Ok(())
}

pub(super) fn compare(
    store: &CaseStore,
    lang: Lang,
    left: String,
    right: String,
    format: String,
) -> anyhow::Result<()> {

    let diff = store.compare(&left, &right)?;
    if format.eq_ignore_ascii_case("json") {
        println!("{}", serde_json::to_string_pretty(&diff)?);
        return Ok(());
    }
    println!(
        "{}: {} -> {}",
        lang.t("案件对比", "Case Compare Heading"),
        diff.left_id,
        diff.right_id
    );
    println!(
        "{}: {} | {}: {}",
        lang.t("左目标", "Left Target Label"),
        diff.left_target,
        lang.t("右目标", "Right Target Label"),
        diff.right_target
    );
    println!(
        "{}: {} | {}: {} | {}: {} | {}: {}",
        lang.t("新增", "Added"),
        diff.added.len(),
        lang.t("消失", "Removed"),
        diff.removed.len(),
        lang.t("变更", "Changed"),
        diff.changed.len(),
        lang.t("未变", "Unchanged"),
        diff.unchanged_count
    );
    if !diff.added.is_empty() {
        println!("\n[{}]", lang.t("新增", "Added"));
        for f in &diff.added {
            println!(
                "  + {} | {} | {:?} | {}",
                f.domain, f.severity, f.status, f.fingerprint
            );
        }
    }
    if !diff.removed.is_empty() {
        println!("\n[{}]", lang.t("消失", "Removed"));
        for f in &diff.removed {
            println!(
                "  - {} | {} | {:?} | {}",
                f.domain, f.severity, f.status, f.fingerprint
            );
        }
    }
    if !diff.changed.is_empty() {
        println!("\n[{}]", lang.t("变更", "Changed"));
        for f in &diff.changed {
            println!(
                "  ~ {} | {}:{:?} -> {}:{:?} | {}",
                f.domain,
                f.left_severity,
                f.left_status,
                f.right_severity,
                f.right_status,
                f.fingerprint
            );
        }
    }
        
    Ok(())
}

