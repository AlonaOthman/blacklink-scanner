//! Unit tests for `crate::model` (split from model.rs for file-size / #2135).
//!
//! **No behavior change** — relocate only. Domain types stay in `model.rs`.

use super::*;

#[test]
fn fingerprint_is_stable_and_case_insensitive_for_domain() {
    let a = finding_fingerprint("Evil.Example", &ThreatType::Phishing, "exact:evil.example");
    let b = finding_fingerprint("evil.example", &ThreatType::Phishing, "exact:evil.example");
    assert_eq!(a, b);
    assert_eq!(a.len(), 16);
}

#[test]
fn inventory_groups_external_hosts_and_marks_suspicious() {
    let mut report = ScanReport {
        schema_version: "blacklink.report.v2".into(),
        target: "https://example.com".into(),
        start_time: chrono::Utc::now(),
        end_time: chrono::Utc::now(),
        duration_secs: 1.0,
        total_pages: 1,
        total_links: 3,
        internal_links: 1,
        external_links: 2,
        observed_external_links: vec![
            "https://evil.example/a".into(),
            "https://evil.example/b".into(),
            "https://cdn.example/x.js".into(),
        ],
        observed_package_urls: Vec::new(),
        suspicious_domains: vec![DetectionResult::with_context(
            "evil.example".into(),
            ThreatType::Phishing,
            Severity::High,
            "exact:evil.example".into(),
            "block".into(),
        )],
        overall_severity: Severity::High,
        incident_response: IncidentResponse::from_findings(&[], &[]),
        errors: vec![],
        baseline_diff: None,
        policy_audit: None,
        last_stage: Some(ScanStage::Finished),
        discovery: None,
    };
    report.rebuild_incident_response();
    let inv = report.inventory();
    assert_eq!(inv.external_urls, 3);
    assert_eq!(inv.external_hosts, 2);
    assert_eq!(inv.suspicious_hosts, 1);
    assert_eq!(inv.open_suspicious_hosts, 1);
    let evil = inv
        .hosts
        .iter()
        .find(|h| h.host == "evil.example")
        .expect("evil host");
    assert_eq!(evil.url_count, 2);
    assert_eq!(evil.finding_count, 1);
    assert_eq!(evil.open_finding_count, 1);
    assert!(evil.sample_urls.iter().any(|u| u.contains("evil.example")));
}

#[test]
fn with_context_sets_open_status_and_fingerprint() {
    let f = DetectionResult::with_context(
        "bad.example".into(),
        ThreatType::Malware,
        Severity::High,
        "list:malware".into(),
        "block".into(),
    );
    assert_eq!(f.status, FindingStatus::Open);
    assert!(!f.fingerprint.is_empty());
    assert!(f.is_actionable());
}

#[test]
fn seed_quality_score_rewards_seeded_urls() {
    let weak = DiscoveryStats {
        robots_fetched: false,
        ..DiscoveryStats::default()
    };
    let strong = DiscoveryStats {
        robots_fetched: true,
        robots_sitemap_refs: 2,
        robots_allow_rules: 1,
        robots_disallow_rules: 3,
        sitemaps_fetched: 2,
        sitemap_locs_seen: 50,
        sitemap_urls_enqueued: 25,
        ..DiscoveryStats::default()
    };
    assert!(strong.seed_quality_score() > weak.seed_quality_score());
    assert!(strong.seed_quality_score() >= 60);
    assert!(strong.summary_line().contains("seeded=25"));
}

#[test]
fn triage_false_positive_reduces_open_count() {
    let mut report = ScanReport {
        schema_version: default_report_schema(),
        target: "https://example.com".into(),
        start_time: Utc::now(),
        end_time: Utc::now(),
        duration_secs: 1.0,
        total_pages: 1,
        total_links: 1,
        internal_links: 0,
        external_links: 1,
        observed_external_links: vec![],
        observed_package_urls: vec![],
        suspicious_domains: vec![DetectionResult::with_context(
            "bad.example".into(),
            ThreatType::Scam,
            Severity::High,
            "r1".into(),
            "x".into(),
        )],
        overall_severity: Severity::High,
        incident_response: IncidentResponse::from_findings(&[], &[]),
        errors: vec![],
        baseline_diff: None,
        policy_audit: None,
        last_stage: None,
        discovery: None,
    };
    let fp = report.suspicious_domains[0].fingerprint.clone();
    assert_eq!(report.open_finding_count(), 1);
    assert!(report.set_finding_status(&fp, FindingStatus::FalsePositive));
    assert_eq!(report.open_finding_count(), 0);
    assert_eq!(report.overall_severity, Severity::Low);
}

#[test]
fn apply_finding_triage_updates_status_and_note() {
    let mut report = ScanReport {
        schema_version: "blacklink.report.v2".into(),
        target: "https://example.com".into(),
        start_time: chrono::Utc::now(),
        end_time: chrono::Utc::now(),
        duration_secs: 1.0,
        total_pages: 1,
        total_links: 1,
        internal_links: 0,
        external_links: 1,
        observed_external_links: vec![],
        observed_package_urls: vec![],
        suspicious_domains: vec![DetectionResult::with_context(
            "evil.example".into(),
            ThreatType::Phishing,
            Severity::High,
            "exact:evil.example".into(),
            "block".into(),
        )],
        overall_severity: Severity::High,
        incident_response: IncidentResponse::from_findings(&[], &[]),
        errors: vec![],
        baseline_diff: None,
        policy_audit: None,
        last_stage: Some(ScanStage::Finished),
        discovery: None,
    };
    report.rebuild_incident_response();
    let fp = report.suspicious_domains[0].fingerprint.clone();
    assert!(report.apply_finding_triage(
        &fp,
        Some(FindingStatus::Confirmed),
        Some("ir note".into()),
    ));
    assert_eq!(
        report.suspicious_domains[0].status,
        FindingStatus::Confirmed
    );
    assert_eq!(
        report.suspicious_domains[0].analyst_note.as_deref(),
        Some("ir note")
    );
}

#[test]
fn bulk_apply_finding_triage_updates_multiple() {
    let mut report = ScanReport {
        schema_version: "blacklink.report.v2".into(),
        target: "https://example.com".into(),
        start_time: chrono::Utc::now(),
        end_time: chrono::Utc::now(),
        duration_secs: 1.0,
        total_pages: 1,
        total_links: 2,
        internal_links: 0,
        external_links: 2,
        observed_external_links: vec![],
        observed_package_urls: vec![],
        suspicious_domains: vec![
            DetectionResult::with_context(
                "evil.example".into(),
                ThreatType::Phishing,
                Severity::High,
                "exact:evil.example".into(),
                "block".into(),
            ),
            DetectionResult::with_context(
                "bad.example".into(),
                ThreatType::Malware,
                Severity::Medium,
                "exact:bad.example".into(),
                "block".into(),
            ),
        ],
        overall_severity: Severity::High,
        incident_response: IncidentResponse::from_findings(&[], &[]),
        errors: vec![],
        baseline_diff: None,
        policy_audit: None,
        last_stage: Some(ScanStage::Finished),
        discovery: None,
    };
    report.rebuild_incident_response();
    let fps = report.finding_fingerprints_matching(None, None);
    assert_eq!(fps.len(), 2);
    let n = report.bulk_apply_finding_triage(
        &fps,
        Some(FindingStatus::Suppressed),
        Some("bulk".into()),
    );
    assert_eq!(n, 2);
    assert!(report
        .suspicious_domains
        .iter()
        .all(|f| f.status == FindingStatus::Suppressed));
    assert_eq!(report.open_finding_count(), 0);
}

#[test]
fn collect_iocs_from_filtered_findings_respects_placement_and_status() {
    let mut open_hidden = DetectionResult::with_context(
        "Evil.Example".into(),
        ThreatType::Hidden,
        Severity::High,
        "hidden".into(),
        "review".into(),
    );
    open_hidden.occurrences.push(Occurrence {
        page_url: "https://victim.example/".into(),
        link_url: "https://evil.example/path".into(),
        source_tag: "comment-injection".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: None,
        visible: false,
        verification: None,
    });

    let mut fp_visible = DetectionResult::with_context(
        "noise.example".into(),
        ThreatType::SuspiciousTld,
        Severity::Low,
        "tld".into(),
        "monitor".into(),
    );
    fp_visible.status = FindingStatus::FalsePositive;
    fp_visible.occurrences.push(Occurrence {
        page_url: "https://victim.example/2".into(),
        link_url: "https://noise.example/".into(),
        source_tag: "a".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: None,
        visible: true,
        verification: None,
    });

    let report = ScanReport {
        schema_version: "blacklink.report.v2".into(),
        target: "https://victim.example/".into(),
        start_time: chrono::Utc::now(),
        end_time: chrono::Utc::now(),
        duration_secs: 1.0,
        total_pages: 1,
        total_links: 2,
        internal_links: 0,
        external_links: 2,
        observed_external_links: vec![],
        observed_package_urls: vec![],
        suspicious_domains: vec![open_hidden, fp_visible],
        overall_severity: Severity::High,
        incident_response: IncidentResponse::from_findings(&[], &[]),
        errors: vec![],
        baseline_diff: None,
        policy_audit: None,
        last_stage: Some(ScanStage::Finished),
        discovery: None,
    };

    let all = report.collect_iocs_matching_ex(None, None, false, false, None, None);
    assert_eq!(
        all.domains,
        vec!["evil.example".to_string(), "noise.example".to_string()]
    );
    assert!(all.urls.iter().any(|u| u.contains("evil.example")));

    let open_only = report.collect_iocs_matching_ex(
        Some(&FindingStatus::Open),
        None,
        false,
        false,
        None,
        None,
    );
    assert_eq!(open_only.domains, vec!["evil.example".to_string()]);
    assert_eq!(
        open_only.urls,
        vec!["https://evil.example/path".to_string()]
    );

    let hidden = report.collect_iocs_matching_ex(None, None, true, false, None, None);
    assert_eq!(hidden.domains, vec!["evil.example".to_string()]);

    let inj = report.collect_iocs_matching_ex(None, None, false, true, None, None);
    assert_eq!(inj.domains, vec!["evil.example".to_string()]);

    let high =
        report.collect_iocs_matching_ex(None, None, false, false, Some(&Severity::High), None);
    assert_eq!(high.domains, vec!["evil.example".to_string()]);

    let csv = open_only.to_csv();
    assert!(csv.contains("domain,evil.example"));
    assert!(csv.contains("url,https://evil.example/path"));
    assert!(!open_only.to_text().is_empty());
}

#[test]
fn placement_helpers_detect_hidden_and_injection_occurrences() {
    let mut finding = DetectionResult::with_context(
        "evil.example".into(),
        ThreatType::Hidden,
        Severity::Medium,
        "hidden".into(),
        "review".into(),
    );
    finding.occurrences.push(Occurrence {
        page_url: "https://example.com/".into(),
        link_url: "https://evil.example/".into(),
        source_tag: "comment-injection".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: None,
        visible: false,
        verification: None,
    });
    assert!(finding.has_hidden_occurrence());
    assert!(finding.has_injection_occurrence());
    finding.occurrences[0].visible = true;
    finding.occurrences[0].source_tag = "a".into();
    assert!(!finding.has_hidden_occurrence());
    assert!(!finding.has_injection_occurrence());

    finding.occurrences[0].source_tag = "js-chunk".into();
    assert!(finding.has_injection_occurrence());
    assert!(finding.has_source_tag_containing("chunk"));
    assert!(!finding.has_source_tag_containing("server"));
    assert!(is_injection_source_tag("js-chunk"));
    assert!(is_injection_source_tag("sw-worker"));
    assert!(is_injection_source_tag("base-hijack"));
    assert!(!is_injection_source_tag("a"));
}

#[test]
fn evidence_density_counts_tags_and_pages() {
    let mut finding = DetectionResult::with_context(
        "evil.example".into(),
        ThreatType::Malware,
        Severity::High,
        "exact:evil.example".into(),
        "block".into(),
    );
    finding.occurrences.push(Occurrence {
        page_url: "https://victim.example/a".into(),
        link_url: "https://evil.example/1".into(),
        source_tag: "server-injection".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: Some("echo".into()),
        visible: false,
        verification: None,
    });
    finding.occurrences.push(Occurrence {
        page_url: "https://victim.example/b".into(),
        link_url: "https://evil.example/2".into(),
        source_tag: "server-injection".into(),
        source_file: "bundle.js".into(),
        line_hint: Some(10),
        snippet: None,
        visible: false,
        verification: None,
    });
    finding.occurrences.push(Occurrence {
        page_url: "https://victim.example/a".into(),
        link_url: "https://evil.example/3".into(),
        source_tag: "a".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: None,
        visible: true,
        verification: None,
    });
    let dens = finding.evidence_density();
    assert_eq!(dens.total_occurrences, 3);
    assert_eq!(dens.hidden_count, 2);
    assert_eq!(dens.injection_count, 2);
    assert_eq!(dens.unique_pages, 2);
    assert_eq!(dens.unique_source_files, 1);
    assert_eq!(dens.tag_counts[0].0, "server-injection");
    assert_eq!(dens.tag_counts[0].1, 2);
    assert!(finding
        .evidence_tag_chip_line()
        .contains("server-injection×2"));
    let zh_chips = finding.evidence_tag_chip_line_localized(true);
    assert!(
        zh_chips.contains("服务端注入片段") || zh_chips.contains("×2"),
        "zh chips should localize server-injection: {zh_chips}"
    );
    let ordered = finding.occurrences_for_review();
    assert_eq!(ordered[0].source_tag, "server-injection");

    let tl = finding.evidence_timeline();
    assert_eq!(tl.len(), 3);
    assert_eq!(tl[0].step, 1);
    assert_eq!(tl[0].source_tag, "server-injection");
    assert!(tl[0].is_injection);
    assert!(!tl[0].visible);
    assert_eq!(tl[0].priority_badge(), "I");
    assert_eq!(tl[2].source_tag, "a");
    assert_eq!(tl[2].priority_badge(), "V");
    let line = tl[0].format_line(false);
    assert!(line.contains("[1]"));
    assert!(line.contains("[I]"));
    assert!(line.contains("server-injection"));
    assert!(line.contains("snippet=echo") || line.contains("echo"));
    let lines = finding.format_evidence_timeline_text(false, Some(2));
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("[1]"));
    assert!(DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS >= 3);
    assert!(DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS <= 32);
    let preview = finding.format_evidence_timeline_preview(false);
    assert!(preview.len() <= DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS);
    assert!(!preview.is_empty());
}

#[test]
fn evidence_timeline_orders_injection_before_hidden_before_visible() {
    let mut finding = DetectionResult::with_context(
        "tl.example".into(),
        ThreatType::Malware,
        Severity::Medium,
        "exact:tl.example".into(),
        "block".into(),
    );
    finding.occurrences.push(Occurrence {
        page_url: "https://v/visible".into(),
        link_url: "https://tl.example/v".into(),
        source_tag: "a".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: None,
        visible: true,
        verification: None,
    });
    finding.occurrences.push(Occurrence {
        page_url: "https://v/hidden".into(),
        link_url: "https://tl.example/h".into(),
        source_tag: "iframe".into(),
        source_file: String::new(),
        line_hint: None,
        snippet: Some("display:none".into()),
        visible: false,
        verification: None,
    });
    finding.occurrences.push(Occurrence {
        page_url: "https://v/inject".into(),
        link_url: "https://tl.example/i".into(),
        source_tag: "js-obfuscated".into(),
        source_file: "x.js".into(),
        line_hint: Some(42),
        snippet: Some("eval(atob(".into()),
        visible: false,
        verification: None,
    });
    let tl = finding.evidence_timeline();
    assert_eq!(tl[0].source_tag, "js-obfuscated");
    assert_eq!(tl[0].priority_badge(), "I");
    assert_eq!(tl[1].source_tag, "iframe");
    assert_eq!(tl[1].priority_badge(), "H");
    assert_eq!(tl[2].source_tag, "a");
    assert_eq!(tl[2].priority_badge(), "V");
    let zh_line = tl[0].format_line(true);
    assert!(zh_line.contains("隐藏"), "zh visibility label: {zh_line}");
    assert!(
        zh_line.contains("混淆 JS 还原") || zh_line.contains("js-obfuscated"),
        "zh source_tag should localize: {zh_line}"
    );
    assert!(zh_line.contains("file=x.js:42"));
}
