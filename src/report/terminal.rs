//! Terminal table report (comfy-table) for CLI scan output.
//!
//! Keep console dense but scannable; full evidence remains in JSON/HTML/SARIF exports.

use crate::model::*;
use comfy_table::{presets::UTF8_FULL, *};

pub fn print(report: &ScanReport, zh: bool) {
    println!();
    println!(
        "{}",
        if zh {
            "================ BlackLink Scanner 扫描结果 ================"
        } else {
            "================ BlackLink Scanner Scan Result ============="
        }
    );
    println!("{}: {}", t(zh, "目标", "Target"), report.target);
    println!(
        "{}: {:.1}s",
        t(zh, "耗时", "Duration"),
        report.duration_secs
    );
    println!(
        "{}: {}",
        t(zh, "扫描页面", "Pages scanned"),
        report.total_pages
    );
    println!(
        "{}: {} ({}: {} / {}: {})",
        t(zh, "发现链接", "Links found"),
        report.total_links,
        t(zh, "内部", "internal"),
        report.internal_links,
        t(zh, "外部", "external"),
        report.external_links
    );
    if !report.observed_package_urls.is_empty() {
        println!(
            "{}: {} | {}",
            t(zh, "安装包 URL", "Package URLs"),
            report.observed_package_urls.len(),
            report
                .observed_package_urls
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ; ")
        );
        if report.observed_package_urls.len() > 5 {
            println!(
                "  ... +{} {}",
                report.observed_package_urls.len() - 5,
                t(zh, "更多", "more")
            );
        }
    }
    println!(
        "{}: {} ({}: {})",
        t(zh, "发现数", "Findings"),
        report.suspicious_domains.len(),
        t(zh, "开放", "open"),
        report.open_finding_count()
    );
    println!(
        "{}: {}",
        t(zh, "整体严重级别", "Overall severity"),
        severity_name(&report.overall_severity, zh)
    );
    if let Some(stage) = &report.last_stage {
        println!(
            "{}: {}",
            t(zh, "管道阶段", "Pipeline stage"),
            stage.as_str()
        );
    }
    if let Some(audit) = &report.policy_audit {
        println!(
            "{}: profile={} depth={} workers={} robots={} dns={} verify={} heuristic={} modules={} extract_packs={} heuristic_packs={} hpack_req_sig={} hpack_integrity={} pkg_entries={:?}",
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
                .unwrap_or(if audit.enable_heuristic { "all" } else { "off" }),
            audit.extract_packs.len(),
            audit.heuristic_packs.len(),
            audit.heuristic_pack_require_signature,
            audit
                .heuristic_pack_integrity
                .as_deref()
                .unwrap_or("-"),
            audit.threat_package_entries
        );
    }
    if let Some(disc) = &report.discovery {
        println!(
            "{}: score={} | robots={} rules=A{}/D{} | sitemaps={} locs={} | seeded={} blocked={} offsite={} | robots_sitemaps={} | render={}/{}",
            t(zh, "发现指标", "Discovery"),
            disc.seed_quality_score(),
            if disc.robots_fetched {
                t(zh, "是", "yes")
            } else {
                t(zh, "否", "no")
            },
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
        );
    }
    let hidden_n = report
        .suspicious_domains
        .iter()
        .filter(|f| f.has_hidden_occurrence())
        .count();
    let inject_n = report
        .suspicious_domains
        .iter()
        .filter(|f| f.has_injection_occurrence())
        .count();
    println!(
        "{}: {} | {}: {}",
        t(zh, "含隐藏位置", "With hidden placement"),
        hidden_n,
        t(zh, "含注入/混淆", "With injection/obfuscation"),
        inject_n
    );
    println!("===========================================================");

    if report.suspicious_domains.is_empty() {
        println!();
        println!(
            "{}",
            t(
                zh,
                "[OK] 未发现可疑域名。",
                "[OK] No suspicious domains found."
            )
        );
    } else {
        print_findings(report, zh);
    }

    if let Some(diff) = &report.baseline_diff {
        print_baseline(diff, zh);
    }

    print_incident_response(report, zh);
    print_errors(report, zh);
    println!();
}

fn print_findings(report: &ScanReport, zh: bool) {
    println!();
    println!("{}", t(zh, "可疑域名详情", "Suspicious domain details"));

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("#").add_attribute(Attribute::Bold),
            Cell::new(t(zh, "域名", "Domain")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "类型", "Type")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "等级", "Severity")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "状态", "Status")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "置信度", "Confidence")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "次数", "Count")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "位置", "Place")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "匹配规则", "Matched rule")).add_attribute(Attribute::Bold),
            Cell::new(t(zh, "指纹", "Fingerprint")).add_attribute(Attribute::Bold),
        ]);

    for (i, result) in report.suspicious_domains.iter().enumerate() {
        let severity_style = match result.severity {
            Severity::Critical | Severity::High => Color::Red,
            Severity::Medium => Color::Yellow,
            Severity::Low => Color::Green,
        };
        let status_style = match result.status {
            FindingStatus::Open => Color::Yellow,
            FindingStatus::Confirmed => Color::Red,
            FindingStatus::FalsePositive | FindingStatus::Suppressed => Color::Green,
        };

        table.add_row(vec![
            Cell::new(i + 1),
            Cell::new(&result.domain).fg(Color::Red),
            Cell::new(threat_name(&result.threat_type, zh)),
            Cell::new(severity_name(&result.severity, zh)).fg(severity_style),
            Cell::new(status_name(&result.status, zh)).fg(status_style),
            Cell::new(format!("{}%", result.confidence_score)),
            Cell::new(result.occurrences.len()),
            Cell::new({
                let mut p = String::new();
                if result.has_hidden_occurrence() {
                    p.push_str(if zh { "隐" } else { "H" });
                }
                if result.has_injection_occurrence() {
                    if !p.is_empty() {
                        p.push('+');
                    }
                    p.push_str(if zh { "注" } else { "I" });
                }
                if p.is_empty() {
                    p.push('-');
                }
                p
            }),
            Cell::new(rule_text(&result.matched_rule, zh)),
            Cell::new(&result.fingerprint),
        ]);
    }

    println!("{}", table);

    for result in &report.suspicious_domains {
        println!();
        println!(
            "[!] {} ({})",
            result.domain,
            threat_name(&result.threat_type, zh)
        );
        println!(
            "    {}: {}",
            t(zh, "建议", "Recommendation"),
            recommendation_text(&result.recommendation, zh)
        );
        if !result.explanations.is_empty() {
            println!("    {}:", t(zh, "命中原因", "Why"));
            for explanation in &result.explanations {
                println!("      - {}", explanation_text(explanation, zh));
            }
        }
        if !result.recommended_blocks.is_empty() {
            println!(
                "    {}: {}",
                t(zh, "建议封禁", "Suggested blocks"),
                result.recommended_blocks.join(", ")
            );
        }
        {
            let dens = result.evidence_density();
            println!(
                "    {}: occ={} hidden={} inject={} pages={} | {}",
                t(zh, "证据密度", "Evidence density"),
                dens.total_occurrences,
                dens.hidden_count,
                dens.injection_count,
                dens.unique_pages,
                result.evidence_tag_chip_line_localized(zh)
            );
        }
        println!("    {}:", t(zh, "证据时间线", "Evidence timeline"));
        let timeline = result.evidence_timeline();
        let max_show = crate::model::DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS;
        for step in timeline.iter().take(max_show) {
            println!("      {}", step.format_line(zh));
            if let Some(occ) = result.occurrences.iter().find(|o| {
                o.page_url == step.page_url
                    && o.link_url == step.link_url
                    && o.source_tag == step.source_tag
            }) {
                if let Some(verification) = &occ.verification {
                    print_verification(verification, zh);
                }
            }
        }
        if timeline.len() > max_show {
            println!(
                "      ... +{} {} (case evidence --limit 0)",
                timeline.len() - max_show,
                t(zh, "更多步骤", "more steps")
            );
        }
    }
}

fn print_verification(verification: &LinkVerification, zh: bool) {
    let mut parts = Vec::new();
    if let Some(status) = verification.http_status {
        parts.push(format!("HTTP {}", status));
    }
    if let Some(final_url) = &verification.final_url {
        parts.push(format!("{}: {}", t(zh, "最终 URL", "Final URL"), final_url));
    }
    if let Some(content_type) = &verification.content_type {
        parts.push(format!("Content-Type: {}", content_type));
    }
    if let Some(title) = &verification.title {
        parts.push(format!("{}: {}", t(zh, "标题", "Title"), title));
    }
    if !verification.resolved_ips.is_empty() {
        parts.push(format!(
            "{}: {}",
            t(zh, "解析 IP", "Resolved IPs"),
            verification.resolved_ips.join(", ")
        ));
    }
    if let Some(owner) = &verification.network_owner {
        parts.push(format!("{}: {}", t(zh, "网络归属", "Network owner"), owner));
    }
    if let Some(cdn) = &verification.cdn_provider {
        parts.push(format!("CDN: {}", cdn));
    }
    let tls = verification.tls_chip_line();
    if !tls.is_empty() {
        parts.push(format!("{}: {}", t(zh, "TLS证书", "TLS cert"), tls));
    }
    if !parts.is_empty() {
        println!(
            "        {}: {}",
            t(zh, "验证", "Verification"),
            parts.join(" | ")
        );
    }
    if verification.redirect_chain.len() > 1 {
        println!("        {}:", t(zh, "跳转链", "Redirect chain"));
        for (idx, hop) in verification.redirect_chain.iter().enumerate() {
            println!("          {}. {}", idx + 1, hop);
        }
    }
}

fn print_baseline(diff: &BaselineDiff, zh: bool) {
    println!();
    println!("{}", t(zh, "基线对比", "Baseline comparison"));
    println!(
        "  {}: {} ({})",
        t(zh, "基线", "Baseline"),
        diff.baseline_path,
        diff.baseline_generated_at
    );
    println!(
        "  {}: {} | {}: {} | {}: {} | {}: {}",
        t(zh, "新增外链", "New external links"),
        diff.new_external_links.len(),
        t(zh, "移除外链", "Removed external links"),
        diff.removed_external_links.len(),
        t(zh, "新增可疑域名", "New suspicious domains"),
        diff.new_suspicious_domains.len(),
        t(zh, "移除可疑域名", "Removed suspicious domains"),
        diff.removed_suspicious_domains.len()
    );
    for link in diff.new_external_links.iter().take(20) {
        println!("    + {}", link);
    }
    if diff.new_external_links.len() > 20 {
        println!(
            "    ... {} {}",
            t(zh, "还有", "and"),
            diff.new_external_links.len() - 20
        );
    }
    for domain in diff.new_suspicious_domains.iter().take(20) {
        println!("    ! {}", domain);
    }
}

fn print_incident_response(report: &ScanReport, zh: bool) {
    println!();
    println!("{}", t(zh, "应急响应建议", "Incident response guidance"));
    println!(
        "  {}: {} | {}: {}%",
        t(zh, "优先级", "Priority"),
        priority_name(&report.incident_response.priority, zh),
        t(zh, "置信度", "Confidence"),
        report.incident_response.confidence
    );
    println!(
        "  {}: {}",
        t(zh, "结论", "Verdict"),
        verdict_text(&report.incident_response.verdict, zh)
    );
    println!("  {}:", t(zh, "立即动作", "Immediate actions"));
    for action in report.incident_response.immediate_actions.iter().take(5) {
        println!(
            "    - [{}] {}",
            phase_name(&action.phase, zh),
            action_text(&action.action, zh)
        );
    }
    if !report.incident_response.ioc_domains.is_empty() {
        println!(
            "  IOC {}: {}",
            t(zh, "域名", "domains"),
            report.incident_response.ioc_domains.join(", ")
        );
    }
}

fn print_errors(report: &ScanReport, zh: bool) {
    if report.errors.is_empty() {
        return;
    }

    println!();
    println!(
        "[WARN] {} {} {}",
        t(zh, "爬取过程中遇到", "Crawler encountered"),
        report.errors.len(),
        t(zh, "个问题", "issue(s)")
    );
    for err in &report.errors {
        println!("  - {}", err);
    }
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

fn status_name(status: &FindingStatus, zh: bool) -> &'static str {
    match (zh, status) {
        (true, FindingStatus::Open) => "开放",
        (true, FindingStatus::Confirmed) => "已确认",
        (true, FindingStatus::FalsePositive) => "误报",
        (true, FindingStatus::Suppressed) => "已抑制",
        (false, FindingStatus::Open) => "Open",
        (false, FindingStatus::Confirmed) => "Confirmed",
        (false, FindingStatus::FalsePositive) => "FalsePositive",
        (false, FindingStatus::Suppressed) => "Suppressed",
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

fn source_tag_name(source_tag: &str, zh: bool) -> String {
    crate::labels::source_tag_name(source_tag, zh)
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
    if rule == "Long domain label" {
        return "主域名标签过长".to_string();
    }
    if rule == "High-entropy domain label" {
        return "高熵域名标签".to_string();
    }
    if let Some(value) = rule.strip_prefix("Suspicious port: ") {
        return format!("可疑端口：{}", value);
    }
    if rule == "Heavy percent encoding" {
        return "大量百分号编码".to_string();
    }
    if rule == "Base64-like encoded content" {
        return "类 Base64 编码内容".to_string();
    }
    if rule == "URL userinfo host disguise" {
        return "URL userinfo 主机伪装".to_string();
    }
    if let Some(value) = rule.strip_prefix("Suspicious keyword: ") {
        return format!("可疑关键词：{}", value);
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
    if recommendation.starts_with("External redirect reached ") {
        return recommendation
            .replace("External redirect reached ", "外部跳转到达 ")
            .replace(
                ". Review the full redirect chain before containment. Original finding: ",
                "。处置前请复核完整跳转链。原始建议：",
            );
    }
    recommendation.to_string()
}

fn explanation_text(explanation: &str, zh: bool) -> String {
    if !zh {
        return explanation.to_string();
    }
    if let Some(value) = explanation.strip_prefix("Matched rule: ") {
        return format!("命中规则：{}", rule_text(value, true));
    }
    if let Some(value) = explanation.strip_prefix("Evidence source: ") {
        return format!("证据来源：{}", source_tag_name(value, true));
    }
    match explanation {
        "Exact URL matched threat intelligence." => "精确 URL 命中威胁情报。".to_string(),
        "Domain matched threat intelligence." => "域名命中威胁情报。".to_string(),
        "Resolved IP matched threat intelligence." => "DNS 解析 IP 命中威胁情报。".to_string(),
        "DNS resolved to a non-public or reserved address; analyst validation is recommended." => {
            "DNS 解析结果包含非公网或保留地址，建议结合站点业务和 DNS 配置复核。".to_string()
        }
        "Resolved IP fell inside a malicious or abusive CIDR range." => {
            "DNS 解析 IP 落入恶意或滥用 CIDR 网段。".to_string()
        }
        "Heuristic signal; analyst validation is recommended." => {
            "启发式风险信号，建议分析员复核。".to_string()
        }
        "The malicious indicator was reached through an external redirect chain." => {
            "恶意指标是通过外部跳转链到达的。".to_string()
        }
        "The malicious indicator was embedded in a redirect parameter." => {
            "恶意指标嵌入在跳转参数中。".to_string()
        }
        "The link was extracted from non-visible or script/style context." => {
            "链接来自不可见内容或脚本/样式上下文。".to_string()
        }
        "The indicator was found in an uncommon hidden container used for link concealment." => {
            "指标出现在非常见隐藏容器中，常见于隐蔽链接放置。".to_string()
        }
        "The indicator was discovered through client-side JavaScript analysis." => {
            "指标通过客户端 JavaScript 分析发现。".to_string()
        }
        "The indicator appeared in a browser-composed GET form destination." => {
            "指标出现在浏览器组合后的 GET 表单目标中。".to_string()
        }
        other => other.to_string(),
    }
}

fn verdict_text(verdict: &str, zh: bool) -> String {
    recommendation_text(verdict, zh)
}

fn phase_name(phase: &str, zh: bool) -> String {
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
