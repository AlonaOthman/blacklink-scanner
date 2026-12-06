//! SARIF 2.1.0 export for pipeline / code-scanning integrations.
//!
//! Maps BlackLink findings to SARIF results while preserving fingerprint and severity.

use crate::model::{DetectionResult, ScanReport, Severity};
use serde::Serialize;
use serde_json::{json, Value};

const SARIF_VERSION: &str = "2.1.0";
const SARIF_SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";

#[derive(Serialize)]
struct SarifLog {
    #[serde(rename = "$schema")]
    schema: String,
    version: String,
    runs: Vec<SarifRun>,
}

#[derive(Serialize)]
struct SarifRun {
    tool: SarifTool,
    results: Vec<Value>,
    #[serde(rename = "invocations", skip_serializing_if = "Vec::is_empty")]
    invocations: Vec<Value>,
    #[serde(rename = "properties", skip_serializing_if = "Option::is_none")]
    properties: Option<Value>,
}

#[derive(Serialize)]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Serialize)]
struct SarifDriver {
    name: String,
    version: String,
    information_uri: String,
    rules: Vec<Value>,
}

pub fn generate(report: &ScanReport) -> anyhow::Result<String> {
    let tool_version = report
        .policy_audit
        .as_ref()
        .map(|a| a.tool_version.clone())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());

    let mut rules = Vec::new();
    let mut seen_rules = std::collections::BTreeSet::new();
    for finding in &report.suspicious_domains {
        let rule_id = rule_id_for(finding);
        if seen_rules.insert(rule_id.clone()) {
            let mut tags = vec![
                "security".to_string(),
                "blacklink".to_string(),
                finding.threat_type.to_string(),
            ];
            let pack_rule = finding.has_source_tag_containing("pack-rule");
            if pack_rule {
                tags.push("detection-as-data".to_string());
                tags.push("pack-rule".to_string());
            }
            rules.push(json!({
                "id": rule_id,
                "name": finding.matched_rule,
                "shortDescription": { "text": finding.matched_rule },
                "fullDescription": { "text": finding.recommendation },
                "defaultConfiguration": {
                    "level": severity_to_level(&finding.severity)
                },
                "properties": {
                    "threatType": finding.threat_type.to_string(),
                    "packRule": pack_rule,
                    "tags": tags
                }
            }));
        }
    }

    let results = report
        .suspicious_domains
        .iter()
        .map(finding_to_result)
        .collect::<Vec<_>>();

    let pack_audit = pack_audit_value(report);
    let pack_finding_count = report
        .suspicious_domains
        .iter()
        .filter(|f| f.has_source_tag_containing("pack-rule"))
        .count();

    let invocation = json!({
        "executionSuccessful": report.errors.is_empty(),
        "commandLine": format!("blacklink-scanner scan {}", report.target),
        "properties": {
            "target": report.target,
            "durationSecs": report.duration_secs,
            "totalPages": report.total_pages,
            "openFindings": report.open_finding_count(),
            "policyAudit": report.policy_audit,
            "packAudit": pack_audit,
            "packFindingCount": pack_finding_count,
            "discovery": report.discovery,
        }
    });

    let log = SarifLog {
        schema: SARIF_SCHEMA.to_string(),
        version: SARIF_VERSION.to_string(),
        runs: vec![SarifRun {
            tool: SarifTool {
                driver: SarifDriver {
                    name: "BlackLink Scanner".to_string(),
                    version: tool_version,
                    information_uri: "https://github.com/blacklink-scanner".to_string(),
                    rules,
                },
            },
            results,
            invocations: vec![invocation],
            properties: Some(json!({
                "schemaVersion": report.schema_version,
                "overallSeverity": report.overall_severity.to_string(),
                "lastStage": report.last_stage.map(|s| s.as_str().to_string()),
                "discovery": report.discovery,
                "packAudit": pack_audit,
                "packFindingCount": pack_finding_count,
            })),
        }],
    };

    Ok(serde_json::to_string_pretty(&log)?)
}


/// Detection-as-Data pack audit for SARIF run/invocation properties (CLI/GUI/pipeline parity).
fn pack_audit_value(report: &ScanReport) -> Value {
    match report.policy_audit.as_ref() {
        Some(audit) => json!({
            "extractPacks": audit.extract_packs,
            "extractPackCount": audit.extract_packs.len(),
            "heuristicPacks": audit.heuristic_packs,
            "heuristicPackCount": audit.heuristic_packs.len(),
            "heuristicPackRequireSignature": audit.heuristic_pack_require_signature,
            "heuristicPackIntegrity": audit.heuristic_pack_integrity,
        }),
        None => json!({
            "extractPacks": [],
            "extractPackCount": 0,
            "heuristicPacks": [],
            "heuristicPackCount": 0,
            "heuristicPackRequireSignature": false,
            "heuristicPackIntegrity": null,
        }),
    }
}

fn finding_to_result(finding: &DetectionResult) -> Value {
    let level = severity_to_level(&finding.severity);
    let locations: Vec<Value> = finding
        .occurrences
        .iter()
        .map(|occ| {
            json!({
                "physicalLocation": {
                    "artifactLocation": {
                        "uri": occ.page_url,
                    },
                    "region": {
                        "snippet": {
                            "text": occ.snippet.clone().unwrap_or_else(|| occ.link_url.clone())
                        }
                    }
                },
                "logicalLocations": [{
                    "fullyQualifiedName": occ.link_url,
                    "kind": occ.source_tag,
                    "properties": {
                        "visible": occ.visible,
                        "sourceTag": occ.source_tag,
                    }
                }]
            })
        })
        .collect();

    json!({
        "ruleId": rule_id_for(finding),
        "level": level,
        "message": {
            "text": format!(
                "{} ({}) via {} — {}",
                finding.domain,
                finding.threat_type,
                finding.matched_rule,
                finding.recommendation
            )
        },
        "fingerprints": {
            "blacklink/v1": finding.fingerprint
        },
        "properties": {
            "status": format!("{:?}", finding.status).to_ascii_lowercase(),
            "confidence": finding.confidence_score,
            "domain": finding.domain,
            "threatType": finding.threat_type.to_string(),
            "hasHiddenOccurrence": finding.has_hidden_occurrence(),
            "hasInjectionOccurrence": finding.has_injection_occurrence(),
            "packRule": finding.has_source_tag_containing("pack-rule"),
            "recommendedBlocks": finding.recommended_blocks,
            "explanations": finding.explanations,
        },
        "locations": locations,
    })
}

fn rule_id_for(finding: &DetectionResult) -> String {
    let raw = finding.matched_rule.replace([' ', ':', '/', '\\'], "-");
    let truncated: String = raw.chars().take(64).collect();
    if truncated.is_empty() {
        format!(
            "blacklink-{}",
            finding.threat_type.to_string().to_ascii_lowercase()
        )
    } else {
        format!("BL-{}", truncated)
    }
}

fn severity_to_level(severity: &Severity) -> &'static str {
    match severity {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low => "note",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DetectionResult, IncidentResponse, PolicyAudit, ScanStage, ThreatType};
    use chrono::Utc;

    #[test]
    fn sarif_contains_run_and_fingerprint() {
        let mut report = ScanReport {
            schema_version: "blacklink.report.v2".into(),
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
                "evil.example".into(),
                ThreatType::Phishing,
                Severity::High,
                "exact:evil.example".into(),
                "block it".into(),
            )],
            overall_severity: Severity::High,
            incident_response: IncidentResponse::from_findings(&[], &[]),
            errors: vec![],
            baseline_diff: None,
            policy_audit: Some(PolicyAudit {
                profile: Some("incident".into()),
                max_depth: 3,
                concurrency: 5,
                respect_robots: true,
                render_js: false,
                extract_packs: vec![],
                enable_heuristic: true,
                heuristic_modules: vec![],
                heuristic_modules_summary: None,
                heuristic_packs: vec![],
                heuristic_pack_require_signature: false,
                heuristic_pack_integrity: None,
                enable_dns_resolution: true,
                verify_external_redirects: true,
                block_private_redirects: true,
                ignore_static: false,
                follow_redirects: false,
                verify_ssl: false,
                enrich_tls_certs: true,
                allowlist_file: None,
                threat_package_entries: Some(1),
                threat_package_age_hours: Some(1),
                tool_version: "1.0.0".into(),
                authorization_acknowledged: true,
            }),
            last_stage: Some(ScanStage::Finished),
            discovery: Some(crate::model::DiscoveryStats {
                robots_fetched: true,
                robots_allow_rules: 1,
                robots_disallow_rules: 2,
                sitemaps_fetched: 1,
                sitemap_locs_seen: 5,
                sitemap_urls_enqueued: 3,
                sitemap_urls_blocked_robots: 1,
                sitemap_urls_offsite: 0,
                sitemap_urls_skipped: 1,
                robots_sitemap_refs: 1,
                pages_render_attempted: 2,
                pages_render_succeeded: 1,
            }),
        };
        report.rebuild_incident_response();
        let text = generate(&report).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["version"], "2.1.0");
        assert!(
            v["runs"][0]["results"][0]["fingerprints"]["blacklink/v1"]
                .as_str()
                .unwrap()
                .len()
                >= 8
        );
        assert_eq!(v["runs"][0]["results"][0]["level"], "error");
        assert_eq!(
            v["runs"][0]["properties"]["packAudit"]["extractPackCount"],
            0
        );
        assert_eq!(
            v["runs"][0]["results"][0]["properties"]["packRule"],
            false
        );
    }

    #[test]
    fn sarif_includes_pack_audit_and_pack_rule_flag() {
        use crate::model::Occurrence;
        let mut finding = DetectionResult::with_context(
            "pack.bad.example".into(),
            ThreatType::Malware,
            Severity::High,
            "pack:demo-rule".into(),
            "review pack hit".into(),
        );
        finding.occurrences.push(Occurrence {
            page_url: "https://victim.example/a".into(),
            link_url: "https://pack.bad.example/x".into(),
            source_tag: "pack-rule".into(),
            source_file: String::new(),
            line_hint: None,
            snippet: Some("pack hit".into()),
            visible: false,
            verification: None,
        });
        let mut report = ScanReport {
            schema_version: "blacklink.report.v2".into(),
            target: "https://victim.example".into(),
            start_time: Utc::now(),
            end_time: Utc::now(),
            duration_secs: 2.0,
            total_pages: 1,
            total_links: 1,
            internal_links: 0,
            external_links: 1,
            observed_external_links: vec![],
            observed_package_urls: vec![],
            suspicious_domains: vec![finding],
            overall_severity: Severity::High,
            incident_response: IncidentResponse::from_findings(&[], &[]),
            errors: vec![],
            baseline_diff: None,
            policy_audit: Some(PolicyAudit {
                profile: Some("incident".into()),
                max_depth: 3,
                concurrency: 5,
                respect_robots: true,
                render_js: false,
                extract_packs: vec!["examples/extract-packs/demo-seo-sinks.json".into()],
                enable_heuristic: true,
                heuristic_modules: vec![],
                heuristic_modules_summary: None,
                heuristic_packs: vec!["examples/heuristic-packs/ir-url-indicators.json".into()],
                heuristic_pack_require_signature: true,
                heuristic_pack_integrity: Some("signed_ok=1".into()),
                enable_dns_resolution: true,
                verify_external_redirects: true,
                block_private_redirects: true,
                ignore_static: false,
                follow_redirects: false,
                verify_ssl: false,
                enrich_tls_certs: true,
                allowlist_file: None,
                threat_package_entries: Some(1),
                threat_package_age_hours: Some(1),
                tool_version: "1.0.0".into(),
                authorization_acknowledged: true,
            }),
            last_stage: Some(ScanStage::Finished),
            discovery: None,
        };
        report.rebuild_incident_response();
        let text = generate(&report).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        let pack_audit = &v["runs"][0]["properties"]["packAudit"];
        assert_eq!(pack_audit["extractPackCount"], 1);
        assert_eq!(pack_audit["heuristicPackCount"], 1);
        assert_eq!(pack_audit["heuristicPackRequireSignature"], true);
        assert!(
            pack_audit["extractPacks"][0]
                .as_str()
                .unwrap()
                .contains("demo-seo-sinks.json"),
            "missing extract pack path in SARIF packAudit"
        );
        assert_eq!(v["runs"][0]["properties"]["packFindingCount"], 1);
        assert_eq!(
            v["runs"][0]["invocations"][0]["properties"]["packFindingCount"],
            1
        );
        assert_eq!(v["runs"][0]["results"][0]["properties"]["packRule"], true);
        let tags = v["runs"][0]["tool"]["driver"]["rules"][0]["properties"]["tags"]
            .as_array()
            .expect("rule tags");
        assert!(
            tags.iter().any(|t| t.as_str() == Some("pack-rule")),
            "rule tags missing pack-rule"
        );
    }
}
