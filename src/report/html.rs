//! HTML scan report exporter (IR panel, discovery, pack audit sections).
//!
//! Streaming-friendly string build; heavy GUI buffers reclaim separately via `crate::resource`.

use crate::model::*;

#[path = "html_pack_audit.rs"]
mod pack_audit;
#[path = "html_discovery.rs"]
mod discovery;
#[path = "html_labels.rs"]
mod labels;
use labels::*;
pub(super) use labels::{html_escape, t};
pub fn generate(report: &ScanReport, zh: bool) -> anyhow::Result<String> {
    let severity_class = match report.overall_severity {
        Severity::Critical | Severity::High => "danger",
        Severity::Medium => "warning",
        Severity::Low => "success",
    };

    let suspicious_rows = report
        .suspicious_domains
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let severity_class = match d.severity {
                Severity::Critical | Severity::High => "danger",
                Severity::Medium => "warning",
                Severity::Low => "success",
            };

            let dens = d.evidence_density();
            let dens_label = format!(
                "{}: occ={} H={} I={} pages={} | {}",
                t(zh, "证据密度", "Evidence density"),
                dens.total_occurrences,
                dens.hidden_count,
                dens.injection_count,
                dens.unique_pages,
                html_escape(&d.evidence_tag_chip_line_localized(zh))
            );
            let timeline_html = {
                let steps = d.evidence_timeline();
                let max_show = crate::model::DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS;
                let mut rows: Vec<String> = steps
                    .iter()
                    .take(max_show)
                    .map(|s| {
                        format!(
                            "<li><code>{}</code></li>",
                            html_escape(&s.format_line(zh))
                        )
                    })
                    .collect();
                if steps.len() > max_show {
                    rows.push(format!(
                        "<li>... +{} {}</li>",
                        steps.len() - max_show,
                        html_escape(t(zh, "更多步骤", "more steps"))
                    ));
                }
                if rows.is_empty() {
                    String::new()
                } else {
                    format!(
                        "<div class=\"timeline\"><strong>{}</strong><ol>{}</ol></div>",
                        html_escape(t(zh, "证据时间线", "Evidence timeline")),
                        rows.join("")
                    )
                }
            };
            let occurrences_html = d
                .occurrences_for_review()
                .into_iter()
                .map(|o| {
                    let verification = verification_html(o.verification.as_ref(), zh);
                    let vis = if o.visible {
                        t(zh, "可见", "Visible")
                    } else {
                        t(zh, "隐藏", "Hidden")
                    };
                    format!(
                        "<tr><td>{}</td><td><code>&lt;{}&gt;</code> <span class=\"badge {}\">{}</span></td><td>{}<div class=\"verification\">{}</div></td></tr>",
                        html_escape(&o.page_url),
                        html_escape(&source_tag_name(&o.source_tag, zh)),
                        if o.visible { "badge-ok" } else { "badge-hidden" },
                        html_escape(vis),
                        html_escape(&o.link_url),
                        verification
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            let explanations_html = if d.explanations.is_empty() {
                format!("<li>{}</li>", t(zh, "未记录结构化解释", "No structured explanation recorded"))
            } else {
                d.explanations
                    .iter()
                    .map(|item| format!("<li>{}</li>", html_escape(&explanation_text(item, zh))))
                    .collect::<Vec<_>>()
                    .join("")
            };
            let blocks_html = if d.recommended_blocks.is_empty() {
                format!("<li>{}</li>", t(zh, "无", "None"))
            } else {
                d.recommended_blocks
                    .iter()
                    .map(|item| format!("<li><code>{}</code></li>", html_escape(item)))
                    .collect::<Vec<_>>()
                    .join("")
            };

            format!(
                r#"
                <div class="card {severity_class}">
                    <div class="card-header" onclick="this.parentElement.classList.toggle('expanded')">
                        <span class="badge">#{index}</span>
                        <span class="domain">{domain}</span>
                        <span class="threat-type">{threat_type}</span>
                        <span class="severity {severity_class}">{severity}</span>
                        <span class="count">{count_text}</span>
                        {placement_badges}
                        <span class="toggle">v</span>
                    </div>
                    <div class="card-body">
                        <p class="recommendation">{recommendation}</p>
                        <p class="rule">{rule_label}: {rule}</p>
                        <p class="rule">{confidence_label}: {confidence}%</p>
                        <h4>{why_label}</h4>
                        <ul>{explanations}</ul>
                        <h4>{blocks_label}</h4>
                        <ul>{blocks}</ul>
                        <p class="evidence-density">{dens_label}</p>
                        {timeline_html}
                        <h4>{occurrences_label}</h4>
                        <table class="occurrences">
                            <thead><tr><th>{page_label}</th><th>{tag_label}</th><th>{link_label}</th></tr></thead>
                            <tbody>{occurrences}</tbody>
                        </table>
                    </div>
                </div>
                "#,
                index = i + 1,
                domain = html_escape(&d.domain),
                threat_type = threat_name(&d.threat_type, zh),
                severity = severity_name(&d.severity, zh),
                severity_class = severity_class,
                count_text = if zh {
                    format!("{} 次出现", d.occurrences.len())
                } else {
                    format!("{} occurrence(s)", d.occurrences.len())
                },
                                placement_badges = {
                    let mut badges = String::new();
                    if d.has_hidden_occurrence() {
                        badges.push_str(&format!(
                            "<span class=\"badge badge-hidden\">{}</span> ",
                            t(zh, "隐藏", "Hidden")
                        ));
                    }
                    if d.has_injection_occurrence() {
                        badges.push_str(&format!(
                            "<span class=\"badge\" style=\"background:#5b2c6f;color:#f5eef8\">{}</span> ",
                            t(zh, "注入", "Inject")
                        ));
                    }
                    badges
                },
recommendation = html_escape(&recommendation_text(&d.recommendation, zh)),
                rule_label = t(zh, "匹配规则", "Matched rule"),
                rule = html_escape(&rule_text(&d.matched_rule, zh)),
                confidence_label = t(zh, "置信度", "Confidence score"),
                confidence = d.confidence_score,
                why_label = t(zh, "命中原因", "Why This Matched"),
                explanations = explanations_html,
                blocks_label = t(zh, "建议封禁", "Suggested Blocks"),
                blocks = blocks_html,
                dens_label = dens_label,
                timeline_html = timeline_html,
                occurrences_label = t(zh, "出现位置", "Occurrences"),
                page_label = t(zh, "页面", "Page"),
                tag_label = t(zh, "标签", "Tag"),
                link_label = t(zh, "链接", "Link"),
                occurrences = occurrences_html,
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let ir_actions = report
        .incident_response
        .immediate_actions
        .iter()
        .map(|a| {
            format!(
                r#"<li><strong>{}</strong>: {}<br><small>{}: {} | {}: {}</small></li>"#,
                html_escape(&phase_text(&a.phase, zh)),
                html_escape(&action_text(&a.action, zh)),
                t(zh, "建议负责人", "Owner"),
                html_escape(&owner_text(&a.owner_hint, zh)),
                t(zh, "证据", "Evidence"),
                html_escape(&evidence_text(&a.evidence_hint, zh))
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let evidence_items = report
        .incident_response
        .evidence_to_collect
        .iter()
        .map(|item| format!("<li>{}</li>", html_escape(&evidence_text(item, zh))))
        .collect::<Vec<_>>()
        .join("");

    let ioc_domains = if report.incident_response.ioc_domains.is_empty() {
        format!("<li>{}</li>", t(zh, "未发现", "None detected"))
    } else {
        report
            .incident_response
            .ioc_domains
            .iter()
            .map(|domain| format!("<li><code>{}</code></li>", html_escape(domain)))
            .collect::<Vec<_>>()
            .join("")
    };

    let empty_state = if report.suspicious_domains.is_empty() {
        if zh {
            "<p class=\"empty\">在本次爬取范围内未发现可疑域名。</p>"
        } else {
            "<p class=\"empty\">No suspicious domains were detected in the crawled scope.</p>"
        }
    } else {
        ""
    };

    let baseline_panel = if let Some(diff) = &report.baseline_diff {
        let new_links = diff
            .new_external_links
            .iter()
            .take(25)
            .map(|link| format!("<li><code>{}</code></li>", html_escape(link)))
            .collect::<Vec<_>>()
            .join("");
        let new_suspicious = diff
            .new_suspicious_domains
            .iter()
            .take(25)
            .map(|domain| format!("<li><code>{}</code></li>", html_escape(domain)))
            .collect::<Vec<_>>()
            .join("");

        format!(
            r#"
        <div class="ir-panel baseline-panel">
            <h2>{baseline_title}</h2>
            <p><strong>{baseline_label}:</strong> {baseline_path} | <strong>{generated_label}:</strong> {baseline_generated_at}</p>
            <div class="ir-grid">
                <div>
                    <h3>{change_summary_label}</h3>
                    <ul>
                        <li>{new_external_label}: {new_external_count}</li>
                        <li>{removed_external_label}: {removed_external_count}</li>
                        <li>{new_suspicious_label}: {new_suspicious_count}</li>
                        <li>{removed_suspicious_label}: {removed_suspicious_count}</li>
                    </ul>
                </div>
                <div>
                    <h3>{new_external_label}</h3>
                    <ul>{new_links}</ul>
                </div>
                <div>
                    <h3>{new_suspicious_label}</h3>
                    <ul>{new_suspicious}</ul>
                </div>
            </div>
        </div>
        "#,
            baseline_path = diff.baseline_path,
            baseline_generated_at = diff.baseline_generated_at,
            baseline_title = t(zh, "基线对比", "Baseline Comparison"),
            baseline_label = t(zh, "基线", "Baseline"),
            generated_label = t(zh, "生成时间", "Generated"),
            change_summary_label = t(zh, "变化摘要", "Change Summary"),
            new_external_label = t(zh, "新增外链", "New External Links"),
            removed_external_label = t(zh, "移除外链", "Removed External Links"),
            new_suspicious_label = t(zh, "新增可疑域名", "New Suspicious Domains"),
            removed_suspicious_label = t(zh, "移除可疑域名", "Removed Suspicious Domains"),
            new_external_count = diff.new_external_links.len(),
            removed_external_count = diff.removed_external_links.len(),
            new_suspicious_count = diff.new_suspicious_domains.len(),
            removed_suspicious_count = diff.removed_suspicious_domains.len(),
            new_links = if new_links.is_empty() {
                format!("<li>{}</li>", t(zh, "无", "None"))
            } else {
                new_links
            },
            new_suspicious = if new_suspicious.is_empty() {
                format!("<li>{}</li>", t(zh, "无", "None"))
            } else {
                new_suspicious
            },
        )
    } else {
        String::new()
    };

    let pack_audit_panel = pack_audit::pack_audit_panel(report, zh);

    let discovery_panel = discovery::discovery_panel(report, zh);

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="{html_lang}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{page_title} - {target}</title>
    <style>
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
            background: #0d1117;
            color: #c9d1d9;
            line-height: 1.6;
            padding: 20px;
        }}
        .container {{ max-width: 1200px; margin: 0 auto; }}
        .header {{
            text-align: center;
            padding: 30px;
            background: linear-gradient(135deg, #161b22, #21262d);
            border-radius: 8px;
            margin-bottom: 30px;
            border: 1px solid #30363d;
        }}
        .header h1 {{ font-size: 2em; color: #58a6ff; margin-bottom: 10px; }}
        .header .subtitle {{ color: #8b949e; }}
        .summary {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
            gap: 15px;
            margin-bottom: 30px;
        }}
        .stat-card {{
            background: #161b22;
            border: 1px solid #30363d;
            border-radius: 8px;
            padding: 20px;
            text-align: center;
        }}
        .stat-card .value {{ font-size: 2em; font-weight: bold; color: #58a6ff; }}
        .stat-card .label {{ color: #8b949e; font-size: 0.9em; }}
        .stat-card.danger .value {{ color: #f85149; }}
        .stat-card.warning .value {{ color: #d29922; }}
        .stat-card.success .value {{ color: #3fb950; }}
        .results {{ margin-bottom: 30px; }}
        .results h2 {{
            font-size: 1.5em;
            margin-bottom: 20px;
            padding-bottom: 10px;
            border-bottom: 1px solid #30363d;
        }}
        .card {{
            background: #161b22;
            border: 1px solid #30363d;
            border-radius: 8px;
            margin-bottom: 10px;
            overflow: hidden;
        }}
        .card.danger {{ border-left: 4px solid #f85149; }}
        .card.warning {{ border-left: 4px solid #d29922; }}
        .card.success {{ border-left: 4px solid #3fb950; }}
        .card-header {{
            padding: 15px 20px;
            cursor: pointer;
            display: flex;
            align-items: center;
            gap: 15px;
            transition: background 0.2s;
        }}
        .card-header:hover {{ background: #21262d; }}
        .badge {{
            background: #30363d;
            padding: 2px 8px;
            border-radius: 4px;
            font-size: 0.85em;
            font-weight: bold;
        }}
        .domain {{ font-weight: bold; font-size: 1.1em; }}
        .threat-type {{
            background: #21262d;
            padding: 2px 8px;
            border-radius: 4px;
            font-size: 0.85em;
        }}
        .severity {{
            padding: 2px 8px;
            border-radius: 4px;
            font-size: 0.85em;
            font-weight: bold;
        }}
        .severity.danger {{ background: #f8514933; color: #f85149; }}
        .severity.warning {{ background: #d2992233; color: #d29922; }}
        .severity.success {{ background: #3fb95033; color: #3fb950; }}
        .count {{ color: #8b949e; margin-left: auto; }}
        .toggle {{ color: #8b949e; }}
        .card-body {{
            display: none;
            padding: 20px;
            border-top: 1px solid #30363d;
        }}
        .card.expanded .card-body {{ display: block; }}
        .recommendation {{
            background: #1c2128;
            padding: 10px 15px;
            border-radius: 6px;
            margin-bottom: 10px;
            border-left: 3px solid #58a6ff;
        }}
        .rule {{ color: #8b949e; margin-bottom: 15px; }}
        .verification {{
            color: #8b949e;
            font-size: 0.9em;
            margin-top: 6px;
        }}
        .verification ol {{ margin: 6px 0 0 18px; }}
        table {{ width: 100%; border-collapse: collapse; }}
        th, td {{
            padding: 10px;
            text-align: left;
            border-bottom: 1px solid #21262d;
            vertical-align: top;
            word-break: break-word;
        }}
        th {{ color: #8b949e; font-weight: normal; }}
        code {{
            background: #21262d;
            padding: 2px 6px;
            border-radius: 3px;
            font-size: 0.9em;
        }}
        .footer {{
            text-align: center;
            color: #8b949e;
            padding: 20px;
            font-size: 0.85em;
        }}
        .ir-panel {{
            background: #161b22;
            border: 1px solid #30363d;
            border-left: 4px solid #58a6ff;
            border-radius: 8px;
            padding: 20px;
            margin-bottom: 30px;
        }}
        .ir-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
            gap: 20px;
            margin-top: 16px;
        }}
        .ir-panel ul {{ padding-left: 20px; }}
        .ir-panel li {{ margin-bottom: 8px; }}
        .ir-panel small {{ color: #8b949e; }}
        .baseline-panel {{ border-left-color: #d29922; }}
        .discovery-panel {{ border-left-color: #58a6ff; }}
        .badge {{ display:inline-block; padding:1px 6px; border-radius:10px; font-size:12px; margin-left:6px; }}
        .badge-ok {{ background:#1f6f3a; color:#d1f5dc; }}
        .badge-hidden {{ background:#6b3a12; color:#ffd9b0; }}
        .evidence-density {{ color: #9ecbff; font-size: 0.92em; margin: 6px 0; }}
        .empty {{
            background: #161b22;
            border: 1px solid #30363d;
            border-radius: 8px;
            padding: 20px;
            color: #8b949e;
        }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>{page_title}</h1>
            <p class="subtitle">{subtitle}</p>
            <p class="subtitle">{target_label}: {target}</p>
        </div>

        <div class="summary">
            <div class="stat-card">
                <div class="value">{total_pages}</div>
                <div class="label">{pages_scanned_label}</div>
            </div>
            <div class="stat-card">
                <div class="value">{total_links}</div>
                <div class="label">{links_found_label}</div>
            </div>
            <div class="stat-card">
                <div class="value">{internal_links}</div>
                <div class="label">{internal_links_label}</div>
            </div>
            <div class="stat-card">
                <div class="value">{external_links}</div>
                <div class="label">{external_links_label}</div>
            </div>
            <div class="stat-card {severity_class}">
                <div class="value">{suspicious_count}</div>
                <div class="label">{suspicious_domains_label}</div>
            </div>
            <div class="stat-card warning">
                <div class="value">{hidden_placement_count}</div>
                <div class="label">{hidden_placement_label}</div>
            </div>
            <div class="stat-card warning">
                <div class="value">{injection_placement_count}</div>
                <div class="label">{injection_placement_label}</div>
            </div>
            <div class="stat-card {severity_class}">
                <div class="value">{overall_severity}</div>
                <div class="label">{overall_severity_label}</div>
            </div>
        </div>

        {baseline_panel}

        {discovery_panel}

        {pack_audit_panel}

        <div class="ir-panel">
            <h2>{ir_title}</h2>
            <p><strong>{priority_label}:</strong> {ir_priority} | <strong>{confidence_label}:</strong> {ir_confidence}%</p>
            <p>{ir_verdict}</p>
            <div class="ir-grid">
                <div>
                    <h3>{actions_label}</h3>
                    <ul>{ir_actions}</ul>
                </div>
                <div>
                    <h3>{evidence_label}</h3>
                    <ul>{evidence_items}</ul>
                </div>
                <div>
                    <h3>{ioc_domains_label}</h3>
                    <ul>{ioc_domains}</ul>
                </div>
            </div>
        </div>

        <div class="results">
            <h2>{details_label}</h2>
            {empty_state}
            {suspicious_rows}
        </div>

        <div class="footer">
            <p>{generated_label}: {end_time} | {duration_label}: {duration:.1}s</p>
            <p>BlackLink Scanner v1.0 | {tool_label}</p>
        </div>
    </div>
</body>
</html>"#,
        target = report.target,
        html_lang = t(zh, "zh-CN", "en"),
        page_title = t(zh, "BlackLink Scanner 报告", "BlackLink Scanner Report"),
        subtitle = t(
            zh,
            "网络安全应急响应黑链检测",
            "Web security incident-response link scan"
        ),
        target_label = t(zh, "目标", "Target"),
        total_pages = report.total_pages,
        total_links = report.total_links,
        internal_links = report.internal_links,
        external_links = report.external_links,
        suspicious_count = report.suspicious_domains.len(),
        hidden_placement_count = report
            .suspicious_domains
            .iter()
            .filter(|f| f.has_hidden_occurrence())
            .count(),
        injection_placement_count = report
            .suspicious_domains
            .iter()
            .filter(|f| f.has_injection_occurrence())
            .count(),
        hidden_placement_label = t(zh, "含隐藏位置", "Hidden placement"),
        injection_placement_label = t(zh, "含注入/混淆", "Injection/obfuscation"),
        overall_severity = severity_name(&report.overall_severity, zh),
        pages_scanned_label = t(zh, "扫描页面", "Pages Scanned"),
        links_found_label = t(zh, "发现链接", "Links Found"),
        internal_links_label = t(zh, "内部链接", "Internal Links"),
        external_links_label = t(zh, "外部链接", "External Links"),
        suspicious_domains_label = t(zh, "可疑域名", "Suspicious Domains"),
        overall_severity_label = t(zh, "整体严重级别", "Overall Severity"),
        ir_title = t(zh, "应急响应", "Incident Response"),
        priority_label = t(zh, "优先级", "Priority"),
        confidence_label = t(zh, "置信度", "Confidence"),
        ir_priority = priority_name(&report.incident_response.priority, zh),
        ir_confidence = report.incident_response.confidence,
        ir_verdict = html_escape(&verdict_text(&report.incident_response.verdict, zh)),
        actions_label = t(zh, "动作", "Actions"),
        evidence_label = t(zh, "证据", "Evidence"),
        ioc_domains_label = t(zh, "IOC 域名", "IOC Domains"),
        details_label = t(zh, "可疑域名详情", "Suspicious Domain Details"),
        ir_actions = ir_actions,
        evidence_items = evidence_items,
        ioc_domains = ioc_domains,
        severity_class = severity_class,
        baseline_panel = baseline_panel,
        discovery_panel = discovery_panel,
        pack_audit_panel = pack_audit_panel,
        empty_state = empty_state,
        suspicious_rows = suspicious_rows,
        generated_label = t(zh, "生成时间", "Generated"),
        duration_label = t(zh, "耗时", "Duration"),
        tool_label = t(
            zh,
            "网络安全应急响应工具",
            "Web security incident-response tool"
        ),
        end_time = report.end_time.format("%Y-%m-%d %H:%M:%S"),
        duration = report.duration_secs,
    );

    Ok(html)
}
