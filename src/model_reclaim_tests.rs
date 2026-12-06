//! Reclaim / evidence-weight tests for `ScanReport` (split from model.rs / #2135).
//!
//! **No behavior change** — relocate only.

use super::*;
use crate::resource::MAX_OCCURRENCE_SNIPPET_CHARS;

#[test]
fn reclaim_heavy_buffers_truncates_snippet_and_observed() {
    let mut finding = DetectionResult::with_context(
        "evil.example".into(),
        ThreatType::Malware,
        Severity::High,
        "test".into(),
        "block".into(),
    );
    for i in 0..80 {
        finding.occurrences.push(Occurrence {
            page_url: format!("https://v/{i}"),
            link_url: "https://evil.example/x".into(),
            source_tag: "server-injection".into(),
            source_file: String::new(),
            line_hint: None,
            snippet: Some("A".repeat(MAX_OCCURRENCE_SNIPPET_CHARS + 200)),
            visible: false,
            verification: Some(LinkVerification {
                redirect_chain: (0..40).map(|j| format!("https://hop{j}/")).collect(),
                ..Default::default()
            }),
        });
    }
    finding.explanations = (0..30).map(|i| format!("explanation-{i}")).collect();
    finding.recommended_blocks = (0..30).map(|i| format!("block-{i}")).collect();
    finding.recommendation = "R".repeat(crate::resource::MAX_FINDING_TEXT_CHARS + 50);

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
        observed_external_links: (0..3_000)
            .map(|i| format!("https://x{i}.example/"))
            .collect(),
        observed_package_urls: vec![],
        suspicious_domains: vec![finding],
        overall_severity: Severity::High,
        incident_response: IncidentResponse::from_findings(&[], &[]),
        errors: (0..400).map(|i| format!("err-{i}")).collect(),
        baseline_diff: None,
        policy_audit: None,
        last_stage: Some(ScanStage::Finished),
        discovery: None,
    };
    let before = report.retained_evidence_weight();
    assert!(before.occurrences > crate::resource::MAX_OCCURRENCES_PER_FINDING);
    report.reclaim_heavy_buffers();
    let after = report.retained_evidence_weight();
    assert!(
        report.observed_external_links.len()
            <= crate::resource::MAX_GUI_OBSERVED_EXTERNAL_LINKS
    );
    assert!(after.occurrences <= crate::resource::MAX_OCCURRENCES_PER_FINDING);
    assert!(after.errors <= crate::resource::MAX_REPORT_ERRORS);
    assert!(after.snippet_chars <= before.snippet_chars);
    let snip = report.suspicious_domains[0].occurrences[0]
        .snippet
        .as_ref()
        .unwrap();
    assert!(snip.chars().count() <= MAX_OCCURRENCE_SNIPPET_CHARS);
    let chain = &report.suspicious_domains[0].occurrences[0]
        .verification
        .as_ref()
        .unwrap()
        .redirect_chain;
    assert!(chain.len() <= crate::resource::MAX_REDIRECT_CHAIN_STEPS);
    assert!(
        report.suspicious_domains[0].explanations.len()
            <= crate::resource::MAX_FINDING_EXPLANATIONS
    );
    assert!(
        report.suspicious_domains[0].recommendation.chars().count()
            <= crate::resource::MAX_FINDING_TEXT_CHARS
    );
    assert_eq!(report.suspicious_domains.len(), 1);
    assert!(!report.suspicious_domains[0].fingerprint.is_empty());
    assert_eq!(report.schema_version, "blacklink.report.v2");
}
