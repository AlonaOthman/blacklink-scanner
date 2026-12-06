//! Incident-response Markdown worksheet generator for ticketing handoff.
//!
//! Offline formatter over `ScanReport`; no network.

use crate::model::*;

pub fn generate_markdown(report: &ScanReport, zh: bool) -> anyhow::Result<String> {
    let ir = &report.incident_response;
    let mut md = String::new();

    md.push_str(&format!(
        "# {}\n\n",
        t(
            zh,
            "BlackLink 应急响应工作表",
            "BlackLink Incident Response Worksheet"
        )
    ));
    md.push_str(&format!(
        "## {}\n\n",
        t(zh, "执行摘要", "Executive Summary")
    ));
    md.push_str(&format!(
        "- {}: `{}`\n",
        t(zh, "目标", "Target"),
        report.target
    ));
    md.push_str(&format!(
        "- {}: {} {} {}\n",
        t(zh, "扫描窗口", "Scan window"),
        report.start_time,
        t(zh, "至", "to"),
        report.end_time
    ));
    md.push_str(&format!(
        "- {}: {:.1}s\n",
        t(zh, "耗时", "Duration"),
        report.duration_secs
    ));
    md.push_str(&format!(
        "- {}: {}\n",
        t(zh, "扫描页面", "Pages scanned"),
        report.total_pages
    ));
    md.push_str(&format!(
        "- {}: {} ({} {}, {} {})\n",
        t(zh, "观察到的链接", "Links observed"),
        report.total_links,
        t(zh, "内部", "internal"),
        report.internal_links,
        t(zh, "外部", "external"),
        report.external_links
    ));
    md.push_str(&format!(
        "- {}: {}\n",
        t(zh, "可疑域名", "Suspicious domains"),
        report.suspicious_domains.len()
    ));
    md.push_str(&format!(
        "- {}: {}\n",
        t(zh, "整体严重级别", "Overall severity"),
        severity_name(&report.overall_severity, zh)
    ));
    md.push_str(&format!(
        "- {}: {}\n",
        t(zh, "事件优先级", "Incident priority"),
        priority_name(&ir.priority, zh)
    ));

    if let Some(disc) = &report.discovery {
        md.push_str(&format!(
            "\n## {}\n\n",
            t(zh, "发现/种子质量", "Discovery / seed quality")
        ));
        md.push_str(&format!(
            "- {}: {}\n- robots_fetched: {}\n- robots_rules: allow={} disallow={}\n- sitemaps_fetched: {}\n- sitemap_locs_seen: {}\n- sitemap_urls_enqueued: {}\n- sitemap_urls_blocked_robots: {}\n- sitemap_urls_offsite: {}\n- robots_sitemap_refs: {}\n- render: {}/{}\n\n",
            t(zh, "种子质量分", "Seed quality score"),
            disc.seed_quality_score(),
            disc.robots_fetched,
            disc.robots_allow_rules,
            disc.robots_disallow_rules,
            disc.sitemaps_fetched,
            disc.sitemap_locs_seen,
            disc.sitemap_urls_enqueued,
            disc.sitemap_urls_blocked_robots,
            disc.sitemap_urls_offsite,
            disc.robots_sitemap_refs,
            disc.pages_render_succeeded,
            disc.pages_render_attempted
        ));
    }
    md.push_str(&format!(
        "- {}: {}%\n\n",
        t(zh, "置信度", "Confidence"),
        ir.confidence
    ));
    md.push_str(&format!(
        "- {}: {} ({}: {})\n",
        t(zh, "发现数", "Findings"),
        report.suspicious_domains.len(),
        t(zh, "开放", "open"),
        report.open_finding_count()
    ));
    if let Some(audit) = &report.policy_audit {
        md.push_str(&format!(
            "- {}: profile=`{}` depth={} workers={} robots={} dns={} external_verify={} heuristic={} modules=`{}`\n",
            t(zh, "策略审计", "Policy audit"),
            audit.profile.as_deref().unwrap_or("custom"),
            audit.max_depth,
            audit.concurrency,
            audit.respect_robots,
            audit.enable_dns_resolution,
            audit.verify_external_redirects,
            audit.enable_heuristic,
            audit
                .heuristic_modules_summary
                .as_deref()
                .unwrap_or(if audit.enable_heuristic { "all" } else { "off" })
        ));
        md.push_str(&format!(
            "- {}: extract_packs={} heuristic_packs={} hpack_require_signature={} integrity=`{}`\n",
            t(zh, "规则包审计", "Pack audit"),
            audit.extract_packs.len(),
            audit.heuristic_packs.len(),
            audit.heuristic_pack_require_signature,
            audit
                .heuristic_pack_integrity
                .as_deref()
                .unwrap_or("-")
        ));
        if !audit.extract_packs.is_empty() {
            md.push_str(&format!(
                "  - extract: `{}`\n",
                audit.extract_packs.join("`, `")
            ));
        }
        if !audit.heuristic_packs.is_empty() {
            md.push_str(&format!(
                "  - heuristic: `{}`\n",
                audit.heuristic_packs.join("`, `")
            ));
        }
        md.push_str(&format!(
            "- {}: `{}`\n\n",
            t(zh, "工具版本", "Tool version"),
            audit.tool_version
        ));
    } else {
        md.push('\n');
    }
    md.push_str(&format!(
        "**{}:** {}\n\n",
        t(zh, "结论", "Verdict"),
        verdict_text(&ir.verdict, zh)
    ));

    md.push_str(&format!(
        "## {}\n\n",
        t(zh, "发现分诊表", "Finding triage table")
    ));
    md.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} |\n",
        t(zh, "域名", "Domain"),
        t(zh, "类型", "Type"),
        t(zh, "等级", "Severity"),
        t(zh, "状态", "Status"),
        t(zh, "置信度", "Confidence"),
        t(zh, "指纹", "Fingerprint")
    ));
    md.push_str("|---|---|---|---|---|---|\n");
    if report.suspicious_domains.is_empty() {
        md.push_str(&format!(
            "| {} |  |  |  |  |  |\n\n",
            t(zh, "未发现", "None detected")
        ));
    } else {
        for finding in &report.suspicious_domains {
            md.push_str(&format!(
                "| `{}` | {} | {} | {:?} | {}% | `{}` |\n",
                finding.domain,
                finding.threat_type,
                finding.severity,
                finding.status,
                finding.confidence_score,
                finding.fingerprint
            ));
        }
        md.push('\n');
    }

    md.push_str(&format!("## {}\n\n", t(zh, "指标", "Indicators")));
    md.push_str(&format!("### {}\n\n", t(zh, "域名", "Domains")));
    if ir.ioc_domains.is_empty() {
        md.push_str(&format!("- {}\n", t(zh, "未发现", "None detected")));
    } else {
        for domain in &ir.ioc_domains {
            md.push_str(&format!("- `{}`\n", domain));
        }
    }
    md.push_str("\n### URLs\n\n");
    if ir.ioc_urls.is_empty() {
        md.push_str(&format!("- {}\n", t(zh, "未发现", "None detected")));
    } else {
        for url in &ir.ioc_urls {
            md.push_str(&format!("- `{}`\n", url));
        }
    }

    md.push_str(&format!("\n## {}\n\n", t(zh, "发现项", "Findings")));
    if report.suspicious_domains.is_empty() {
        md.push_str(&format!(
            "- {}\n\n",
            t(
                zh,
                "在本次爬取范围内未发现可疑域名。",
                "No suspicious domains were found in the crawled scope."
            )
        ));
    } else {
        for finding in &report.suspicious_domains {
            md.push_str(&format!(
                "### {} ({}, {})\n\n",
                finding.domain,
                threat_name(&finding.threat_type, zh),
                severity_name(&finding.severity, zh)
            ));
            md.push_str(&format!(
                "- {}: `{}`\n",
                t(zh, "匹配规则", "Matched rule"),
                rule_text(&finding.matched_rule, zh)
            ));
            md.push_str(&format!(
                "- {}: {}\n",
                t(zh, "处置建议", "Recommendation"),
                recommendation_text(&finding.recommendation, zh)
            ));
            md.push_str(&format!(
                "- {}:\n",
                t(zh, "证据时间线", "Evidence timeline")
            ));
            let timeline = finding.evidence_timeline();
            let max_show = 8usize;
            for step in timeline.iter().take(max_show) {
                md.push_str(&format!("  - `{}`\n", step.format_line(zh)));
            }
            if timeline.len() > max_show {
                md.push_str(&format!(
                    "  - ... +{} {}\n",
                    timeline.len() - max_show,
                    t(zh, "更多步骤", "more steps")
                ));
            }
            md.push('\n');
        }
    }

    md.push_str(&format!("## {}\n\n", t(zh, "响应动作", "Response Actions")));
    for action in &ir.immediate_actions {
        md.push_str(&format!("### {}\n\n", phase_text(&action.phase, zh)));
        md.push_str(&format!(
            "- {}: {}\n",
            t(zh, "动作", "Action"),
            action_text(&action.action, zh)
        ));
        md.push_str(&format!(
            "- {}: {}\n",
            t(zh, "建议负责人", "Suggested owner"),
            owner_text(&action.owner_hint, zh)
        ));
        md.push_str(&format!(
            "- {}: {}\n\n",
            t(zh, "证据", "Evidence"),
            evidence_text(&action.evidence_hint, zh)
        ));
    }

    md.push_str(&format!(
        "## {}\n\n",
        t(zh, "需收集的证据", "Evidence To Collect")
    ));
    for item in &ir.evidence_to_collect {
        md.push_str(&format!("- [ ] {}\n", evidence_text(item, zh)));
    }

    md.push_str(&format!(
        "\n## {}\n\n",
        t(zh, "时间线问题", "Timeline Questions")
    ));
    for question in &ir.timeline_questions {
        md.push_str(&format!("- [ ] {}\n", question));
    }

    md.push_str(&format!(
        "\n## {}\n\n",
        t(zh, "恢复检查", "Recovery Checks")
    ));
    for check in &ir.recovery_checks {
        md.push_str(&format!("- [ ] {}\n", check));
    }

    if !report.errors.is_empty() {
        md.push_str(&format!("\n## {}\n\n", t(zh, "爬取错误", "Crawl Errors")));
        for err in &report.errors {
            md.push_str(&format!("- `{}`\n", err));
        }
    }

    md.push_str(&format!(
        "\n## {}\n\n",
        t(zh, "方法参考", "Method References")
    ));
    for reference in &ir.references {
        md.push_str(&format!("- {}\n", reference));
    }

    Ok(md)
}

fn t<'a>(zh: bool, zh_text: &'a str, en_text: &'a str) -> &'a str {
    if zh {
        zh_text
    } else {
        en_text
    }
}

fn threat_name(threat_type: &ThreatType, zh: bool) -> &'static str {
    match (zh, threat_type) {
        (true, ThreatType::Illegal) => "违规/非法内容",
        (true, ThreatType::Phishing) => "钓鱼",
        (true, ThreatType::Malware) => "恶意软件",
        (true, ThreatType::Redirect) => "恶意跳转",
        (true, ThreatType::Scam) => "诈骗",
        (true, ThreatType::SuspiciousTld) => "可疑顶级域",
        (true, ThreatType::DirectIp) => "直连 IP",
        (true, ThreatType::Hidden) => "隐藏链接",
        (true, ThreatType::Obfuscation) => "混淆",
        (true, ThreatType::NetworkAbuse) => "网络滥用",
        (true, ThreatType::Custom) => "人工规则",
        (false, ThreatType::Illegal) => "Illegal",
        (false, ThreatType::Phishing) => "Phishing",
        (false, ThreatType::Malware) => "Malware",
        (false, ThreatType::Redirect) => "Redirect",
        (false, ThreatType::Scam) => "Scam",
        (false, ThreatType::SuspiciousTld) => "Suspicious TLD",
        (false, ThreatType::DirectIp) => "Direct IP",
        (false, ThreatType::Hidden) => "Hidden link",
        (false, ThreatType::Obfuscation) => "Obfuscation",
        (false, ThreatType::NetworkAbuse) => "Network abuse",
        (false, ThreatType::Custom) => "Custom",
    }
}

fn severity_name(severity: &Severity, zh: bool) -> &'static str {
    match (zh, severity) {
        (true, Severity::Low) => "低",
        (true, Severity::Medium) => "中",
        (true, Severity::High) => "高",
        (true, Severity::Critical) => "严重",
        (false, Severity::Low) => "Low",
        (false, Severity::Medium) => "Medium",
        (false, Severity::High) => "High",
        (false, Severity::Critical) => "Critical",
    }
}

fn priority_name(priority: &IncidentPriority, zh: bool) -> &'static str {
    match (zh, priority) {
        (true, IncidentPriority::P1) => "P1 - 高度可能已发生入侵或挂马",
        (true, IncidentPriority::P2) => "P2 - 高风险外链注入",
        (true, IncidentPriority::P3) => "P3 - 可疑暴露",
        (true, IncidentPriority::P4) => "P4 - 暂无紧急发现",
        (false, IncidentPriority::P1) => "P1 - active compromise likely",
        (false, IncidentPriority::P2) => "P2 - high risk external injection",
        (false, IncidentPriority::P3) => "P3 - suspicious exposure",
        (false, IncidentPriority::P4) => "P4 - no immediate finding",
    }
}

fn rule_text(rule: &str, zh: bool) -> String {
    if !zh {
        return rule.to_string();
    }
    if let Some(value) = rule.strip_prefix("Suspicious TLD: ") {
        return format!("可疑顶级域：{}", value);
    }
    if rule == "Direct IP URL" {
        return "直连公网 IP URL".to_string();
    }
    if rule == "Obfuscated IPv4 URL" {
        return "混淆 IPv4 URL".to_string();
    }
    if rule == "URL userinfo host disguise" {
        return "URL userinfo 主机伪装".to_string();
    }
    if let Some(value) = rule.strip_prefix("Resolved IP ") {
        return format!("DNS 解析 IP {}", value);
    }
    if let Some(value) = rule.strip_prefix("DNS resolved to non-public address: ") {
        return format!("DNS 解析到非公网/保留地址：{}", value);
    }
    rule.to_string()
}

fn recommendation_text(recommendation: &str, zh: bool) -> String {
    if !zh {
        return recommendation.to_string();
    }
    if recommendation == "No suspicious external link was detected in the crawled scope. Keep routine monitoring and review crawler errors." {
        return "在本次爬取范围内未发现可疑外链。建议保持例行监控，并复核爬取过程中的错误或覆盖受限页面。".to_string();
    }
    if recommendation == "Suspicious external indicator detected. Validate business ownership and monitor for repeat appearance." {
        return "发现可疑外部指标。建议核验业务归属，并持续监控是否重复出现。".to_string();
    }
    if recommendation.starts_with("Direct public IP link ") {
        return recommendation
            .replace("Direct public IP link ", "发现直连公网 IP 链接 ")
            .replace(
                " detected. Review whether it bypasses domain-based controls or attribution.",
                "。请复核它是否绕过基于域名的管控或归因。",
            );
    }
    if recommendation.starts_with("Domain ")
        && recommendation.contains(" resolved to non-public or reserved address(es): ")
    {
        return recommendation
            .replace("Domain ", "域名 ")
            .replace(
                " resolved to non-public or reserved address(es): ",
                " 解析到非公网或保留地址：",
            )
            .replace(
                ". Review for DNS rebinding, sinkhole, internal pivot, or misconfigured external link before containment.",
                "。处置前请复核是否存在 DNS rebinding、黑洞重定向、内网转跳或外链配置错误。",
            );
    }
    if recommendation.starts_with("Obfuscated IPv4 literal ") {
        return recommendation
            .replace("Obfuscated IPv4 literal ", "混淆 IPv4 写法 ")
            .replace(" resolves to ", " 解析为 ")
            .replace(
                ". Review whether it bypasses hostname-based controls or hides the destination.",
                "。请复核是否绕过基于主机名的管控或隐藏真实落点。",
            );
    }
    if recommendation.starts_with("URL contains userinfo before the host ") {
        return recommendation
            .replace("URL contains userinfo before the host ", "URL 在真实主机前包含 userinfo ")
            .replace(
                ". Browsers connect to the host after '@'; review for phishing or host-disguise abuse.",
                "。浏览器实际连接 '@' 后面的主机；请复核是否为钓鱼或主机伪装滥用。",
            );
    }
    recommendation.to_string()
}

fn verdict_text(verdict: &str, zh: bool) -> String {
    recommendation_text(verdict, zh)
}

fn phase_text(phase: &str, zh: bool) -> String {
    if !zh {
        return phase.to_string();
    }
    match phase {
        "Identify" => "识别".to_string(),
        "Contain" => "遏制".to_string(),
        "Eradicate" => "清除".to_string(),
        "Recover" => "恢复".to_string(),
        "Lessons learned" => "复盘改进".to_string(),
        other => other.to_string(),
    }
}

fn action_text(action: &str, zh: bool) -> String {
    if !zh {
        return action.to_string();
    }
    match action {
        "Confirm the affected URL, source tag, matched rule, and first-seen time from this report." => "确认受影响 URL、来源标签、命中规则和首次发现时间。",
        "Disable or remove the suspicious link, redirect, widget, or compromised template after preserving a copy." => "保留证据副本后，禁用或移除可疑链接、跳转、组件或被篡改模板。",
        "Search the codebase, CMS database, object storage, and scheduled tasks for the same domains and URLs." => "在代码库、CMS 数据库、对象存储和计划任务中检索相同域名与 URL。",
        "Redeploy known-good content, purge CDN/cache, rotate credentials if write access is suspicious, then rescan." => "重新部署可信内容，清理 CDN/缓存；若怀疑写权限泄露则轮换凭据，然后重新扫描。",
        "Document root cause, dwell time, affected assets, detection gap, and a preventive control owner." => "记录根因、驻留时间、受影响资产、检测缺口和预防性控制责任人。",
        other => other,
    }
    .to_string()
}

fn owner_text(owner: &str, zh: bool) -> String {
    if !zh {
        return owner.to_string();
    }
    match owner {
        "Incident commander / web owner" => "应急负责人 / 网站负责人",
        "Web owner / CMS administrator" => "网站负责人 / CMS 管理员",
        "Engineering / platform team" => "研发 / 平台团队",
        "Web owner / CDN operator" => "网站负责人 / CDN 运维",
        "Security lead" => "安全负责人",
        other => other,
    }
    .to_string()
}

fn evidence_text(evidence: &str, zh: bool) -> String {
    if !zh {
        return evidence.to_string();
    }
    match evidence {
        "Scanner finding row and report export" => "扫描器发现行和报告导出",
        "Page source, CMS revision, access logs" => "页面源码、CMS 修订记录、访问日志",
        "Repository search results, DB dump excerpt, object metadata" => {
            "代码仓库检索结果、数据库摘录、对象元数据"
        }
        "Deployment ID, CDN purge ID, credential rotation ticket" => {
            "部署 ID、CDN 清理 ID、凭据轮换工单"
        }
        "Post-incident review record" => "事件复盘记录",
        "Rendered DOM snapshot for affected pages" => "受影响页面的渲染 DOM 快照",
        other => other,
    }
    .to_string()
}
