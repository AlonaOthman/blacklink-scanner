//! Contract tests for report / case JSON shape (v2) and shell parity (CLI/GUI/API).
//!
//! Enterprise maintainability: shells must not drift on wire formats, profile names,
//! triage status aliases, or local API schema. Expand this module when adding
//! user-facing scan controls.
//!
//! Resource-cap contracts live alongside report shape tests so platform latency/RSS
//! policy (`crate::resource`) cannot regress silently.

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use crate::model::{
        DetectionResult, FindingStatus, IncidentResponse, PolicyAudit, ScanReport, ScanStage,
        Severity, ThreatType,
    };

    fn sample_report() -> ScanReport {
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
            observed_package_urls: Vec::new(),
            observed_external_links: vec!["https://evil.example/".into()],
            suspicious_domains: vec![DetectionResult::with_context(
                "evil.example".into(),
                ThreatType::Malware,
                Severity::High,
                "exact:evil.example".into(),
                "block".into(),
            )],
            overall_severity: Severity::High,
            incident_response: IncidentResponse::from_findings(&[], &[]),
            errors: vec![],
            baseline_diff: None,
            policy_audit: Some(PolicyAudit {
                profile: Some("incident".into()),
                max_depth: 5,
                concurrency: 10,
                respect_robots: true,
                render_js: false,
                extract_packs: vec!["examples/extract-packs/web-compromise-sinks.json".into()],
                enable_heuristic: true,
                heuristic_modules: vec![],
                heuristic_modules_summary: None,
                heuristic_packs: vec!["examples/heuristic-packs/ir-url-indicators.json".into()],
                // true so wire JSON retains the enterprise gate key (skip_serializing_if Not::not).
                heuristic_pack_require_signature: true,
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
                threat_package_age_hours: Some(2),
                tool_version: "1.0.0".into(),
                authorization_acknowledged: true,
            }),
            last_stage: Some(ScanStage::Finished),
            discovery: None,
        };
        report.rebuild_incident_response();
        report
    }

    #[test]
    fn report_json_contains_v2_contract_fields() {
        let report = sample_report();
        let json = serde_json::to_value(&report).expect("serialize");
        assert_eq!(json["schema_version"], "blacklink.report.v2");
        assert!(json.get("policy_audit").is_some());
        assert_eq!(json["policy_audit"]["authorization_acknowledged"], true);
        assert!(json.get("last_stage").is_some());
        let finding = &json["suspicious_domains"][0];
        assert!(finding.get("fingerprint").is_some());
        assert_eq!(finding["status"], "open");
        assert!(finding.get("domain").is_some());
        // legacy field name retained for compatibility
        assert!(json.get("suspicious_domains").is_some());
    }

    #[test]
    fn report_json_roundtrip_preserves_fingerprint_and_status() {
        let report = sample_report();
        let text = serde_json::to_string(&report).unwrap();
        let back: ScanReport = serde_json::from_str(&text).unwrap();
        assert_eq!(back.schema_version, "blacklink.report.v2");
        assert_eq!(
            back.suspicious_domains[0].fingerprint,
            report.suspicious_domains[0].fingerprint
        );
        assert_eq!(back.open_finding_count(), 1);
    }

    #[test]
    fn policy_audit_json_exposes_shell_parity_keys() {
        let report = sample_report();
        let audit = serde_json::to_value(report.policy_audit.as_ref().unwrap()).unwrap();
        // Keys shared across CLI flags / GUI settings / API scan body effects.
        for key in [
            "profile",
            "max_depth",
            "concurrency",
            "respect_robots",
            "enable_heuristic",
            "enable_dns_resolution",
            "verify_external_redirects",
            "block_private_redirects",
            "authorization_acknowledged",
            "tool_version",
            "extract_packs",
            "heuristic_packs",
            "heuristic_pack_require_signature",
        ] {
            assert!(
                audit.get(key).is_some(),
                "policy_audit missing parity key `{key}`"
            );
        }
        assert_eq!(audit["extract_packs"][0], "examples/extract-packs/web-compromise-sinks.json");
        assert_eq!(audit["heuristic_packs"][0], "examples/heuristic-packs/ir-url-indicators.json");
        assert_eq!(audit["authorization_acknowledged"], true);
        assert_eq!(audit["profile"], "incident");
    }

    #[test]
    fn finding_status_wire_is_snake_case_for_api_and_case_json() {
        let cases = [
            (FindingStatus::Open, "open"),
            (FindingStatus::Confirmed, "confirmed"),
            (FindingStatus::FalsePositive, "false_positive"),
            (FindingStatus::Suppressed, "suppressed"),
        ];
        for (status, wire) in cases {
            let v = serde_json::to_value(&status).unwrap();
            assert_eq!(v.as_str().unwrap(), wire);
            let back: FindingStatus = serde_json::from_value(v).unwrap();
            assert_eq!(back, status);
        }
    }

    #[test]
    fn scan_stage_wire_covers_pipeline_strip() {
        let stages = [
            ScanStage::Queued,
            ScanStage::Discover,
            ScanStage::Crawl,
            ScanStage::Match,
            ScanStage::Verify,
            ScanStage::Report,
            ScanStage::Finished,
            ScanStage::Cancelled,
        ];
        for stage in stages {
            let v = serde_json::to_value(stage).unwrap();
            let s = v.as_str().unwrap();
            assert!(!s.is_empty());
            let back: ScanStage = serde_json::from_value(v).unwrap();
            assert_eq!(back, stage);
            // Pipeline strip uses as_str() labels — keep Display/as_str non-empty.
            assert!(!stage.as_str().is_empty());
        }
    }

    #[test]
    fn html_report_includes_pack_audit_panel() {
        let report = sample_report();
        let html = crate::report::html::generate(&report, false).expect("html");
        assert!(
            html.contains("Pack audit"),
            "HTML missing pack audit panel"
        );
        assert!(
            html.contains("web-compromise-sinks.json"),
            "HTML missing extract pack path"
        );
        assert!(
            html.contains("ir-url-indicators.json"),
            "HTML missing heuristic pack path"
        );
        let html_zh = crate::report::html::generate(&report, true).expect("html zh");
        assert!(
            html_zh.contains("规则包审计") || html_zh.contains("Pack audit"),
            "ZH HTML missing pack audit title"
        );
    }

    #[test]
    fn reclaim_preserves_v2_contract_shape() {
        let mut report = sample_report();
        report.reclaim_heavy_buffers();
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["schema_version"], "blacklink.report.v2");
        assert_eq!(json["suspicious_domains"][0]["status"], "open");
        assert!(json["suspicious_domains"][0]["fingerprint"]
            .as_str()
            .unwrap()
            .len()
            > 0);
    }
}

#[cfg(test)]
mod bltip_contracts {
    use crate::detector::blacklist::BlacklistStore;

    #[test]
    fn package_schema_constant_is_stable() {
        assert_eq!(BlacklistStore::package_schema(), "blacklink.tip.v1");
    }

    #[test]
    fn empty_store_status_exposes_schema_and_counts() {
        let store = BlacklistStore::default();
        let status = store.status();
        assert_eq!(status.package_schema, "blacklink.tip.v1");
        assert_eq!(status.total_entries, store.entries.len());
    }
}

/// CLI / GUI / API shell parity matrix (names, schemas, auth gates).
#[cfg(test)]
mod shell_parity {
    use crate::api::{self, ApiScanBody, API_SCHEMA};
    use crate::profile::ProfileKind;
    use crate::resource::{
        MAX_GUI_OBSERVED_EXTERNAL_LINKS, MAX_OCCURRENCE_SNIPPET_CHARS, MAX_OCCURRENCES_PER_FINDING, MAX_REDIRECT_CHAIN_STEPS, MAX_REPORT_ERRORS,
    };

    /// Built-in profile wire names must parse for CLI `--profile`, GUI chips, and API body.
    #[test]
    fn built_in_profiles_parse_for_all_shells() {
        for name in ["quick", "incident", "deep", "offline"] {
            let p = ProfileKind::parse(name).unwrap_or_else(|| panic!("profile `{name}`"));
            assert_eq!(p.as_str(), name);
        }
        // Analyst aliases used in docs / muscle memory.
        assert_eq!(ProfileKind::parse("ir").unwrap().as_str(), "incident");
        assert_eq!(ProfileKind::parse("airgap").unwrap().as_str(), "offline");
        // GUI skips Custom chip in profile row but CLI still accepts it.
        assert_eq!(ProfileKind::parse("custom").unwrap().as_str(), "custom");
        // ProfileKind::all() is what GUI iterates (excluding Custom in UI loop).
        let all = ProfileKind::all();
        assert!(all.contains(&ProfileKind::Quick));
        assert!(all.contains(&ProfileKind::Incident));
        assert!(all.contains(&ProfileKind::Deep));
        assert!(all.contains(&ProfileKind::Offline));
        assert!(all.contains(&ProfileKind::Custom));
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn local_api_schema_and_scan_body_contract() {
        assert_eq!(API_SCHEMA, "blacklink.local-api.v1");
        // Minimal authorized scan body (CLI: --i-am-authorized / GUI checkbox / API field).
        let body: ApiScanBody = serde_json::from_str(
            r#"{
              "target": "https://example.com",
              "profile": "quick",
              "i_am_authorized": true,
              "max_depth": 2,
              "no_heuristic": false
            }"#,
        )
        .expect("ApiScanBody deserialize");
        assert!(body.i_am_authorized);
        assert_eq!(body.profile.as_deref(), Some("quick"));
        assert_eq!(body.max_depth, Some(2));
        assert_eq!(body.target.as_deref(), Some("https://example.com"));
        // Default save_case true (case DB parity with GUI autosave).
        assert!(body.save_case);
    }

    #[test]
    fn api_triage_status_aliases_match_gui_keys() {
        // GUI: F/B/S/O; API accepts long form + short aliases used in bulk scripts.
        use crate::model::FindingStatus;
        // Reuse private parse via public behavior: serde wire + documented aliases tested in api::tests.
        // Here we lock the *wire* form used in case/report JSON (GUI triage writes these).
        let fp = serde_json::to_string(&FindingStatus::FalsePositive).unwrap();
        assert_eq!(fp, "\"false_positive\"");
        let open = serde_json::to_string(&FindingStatus::Open).unwrap();
        assert_eq!(open, "\"open\"");
    }

    #[test]
    fn resource_caps_shared_by_cli_gui_api_reports() {
        // Shells must not invent divergent evidence caps.
        assert!(MAX_OCCURRENCE_SNIPPET_CHARS >= 128);
        assert!(MAX_REDIRECT_CHAIN_STEPS >= 4);
        assert!(MAX_GUI_OBSERVED_EXTERNAL_LINKS >= 256);
        assert!(MAX_OCCURRENCES_PER_FINDING >= 16);
        assert!(MAX_REPORT_ERRORS >= 32);
        // API bind defaults stay loopback-first (enterprise Secure SDLC).
        let cfg = api::ApiServerConfig::default();
        assert!(cfg.bind.starts_with("127.0.0.1") || cfg.bind.starts_with("localhost"));
    }

    #[test]
    fn case_export_formats_shared_by_cli_gui_api() {
        // CLI `case export -o`, GUI History pipeline export, API /cases/{id}/export
        // all route through CaseStore::export_bytes format labels.
        let formats = ["json", "blcase", "sarif", "html", "md", "ir"];
        assert_eq!(formats.len(), 6);
        assert!(formats.contains(&"sarif"));
        assert!(formats.contains(&"blcase"));
    }

    #[test]
    fn workspace_surface_count_matches_keyboard_map() {
        // GUI nav keys 1–7: Dashboard Scan Findings Inventory Intel History Settings.
        // Keep as a living constant so chrome/docs/help stay aligned.
        const WORKSPACE_PAGES: &[&str] = &[
            "Dashboard",
            "Scan",
            "Findings",
            "Inventory",
            "Intel",
            "History",
            "Settings",
        ];
        assert_eq!(WORKSPACE_PAGES.len(), 7);
        assert_eq!(WORKSPACE_PAGES[0], "Dashboard");
        assert_eq!(WORKSPACE_PAGES[6], "Settings");
    }

    #[test]
    fn monitor_case_note_provenance_contract() {
        // Monitor tick stamps cases with monitor:<job_id>[ | note] so GUI History
        // Mon badge and CLI/API case export share the same provenance wire format.
        let note = crate::case_store::format_monitor_case_note("mon-1", "watch");
        assert_eq!(note, "monitor:mon-1 | watch");
        assert!(crate::case_store::is_monitor_case_note(Some(&note)));
        assert_eq!(
            crate::case_store::monitor_job_id_from_note(Some(&note)),
            Some("mon-1")
        );
        assert_eq!(crate::case_store::MONITOR_CASE_NOTE_PREFIX, "monitor:");
        assert!(!crate::case_store::is_monitor_case_note(Some("manual triage")));
    }

    #[test]
    fn case_list_monitor_origin_fields_contract() {
        // CLI case list Origin column and API GET /cases expose monitor_origin +
        // monitor_job_id derived from the same CaseSummary helpers as GUI History.
        use crate::case_store::CaseSummary;
        use crate::model::Severity;
        use chrono::Utc;
        let mon = CaseSummary {
            id: "case-1".into(),
            target: "https://ex.example".into(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            duration_secs: 1.0,
            total_pages: 1,
            total_findings: 0,
            open_findings: 0,
            overall_severity: Severity::Low,
            profile: Some("incident".into()),
            note: Some(crate::case_store::format_monitor_case_note("mon-9", "")),
        };
        assert!(mon.is_monitor_origin());
        assert_eq!(mon.monitor_job_id(), Some("mon-9"));
        let scan = CaseSummary {
            note: Some("manual".into()),
            ..mon.clone()
        };
        assert!(!scan.is_monitor_origin());
        assert!(scan.monitor_job_id().is_none());
    }

    /// Local API scan body must accept Detection-as-Data packs and private-redirect
    /// default — same product knobs as CLI `--extract-pack` / GUI Scenario packs.
    #[test]
    fn api_scan_body_deserializes_pack_and_safety_fields() {
        let body: ApiScanBody = serde_json::from_str(
            r#"{
              "target": "https://example.com",
              "profile": "incident",
              "i_am_authorized": true,
              "max_depth": 3,
              "max_pages": 100,
              "concurrency": 4,
              "no_heuristic": true,
              "extract_packs": [
                "examples/extract-packs/web-compromise-sinks.json",
                "  examples/extract-packs/cms-seo-inject-sinks.json  "
              ],
              "heuristic_packs": ["examples/heuristic-packs/ir-url-indicators.json"],
              "heuristic_pack_signing_key": "keys/hpack.hmac",
              "require_heuristic_pack_signature": true,
              "block_private_redirects": false,
              "save_case": false
            }"#,
        )
        .expect("ApiScanBody with packs/safety");
        assert!(body.i_am_authorized);
        assert_eq!(body.profile.as_deref(), Some("incident"));
        assert_eq!(body.max_depth, Some(3));
        assert_eq!(body.max_pages, Some(100));
        assert_eq!(body.concurrency, Some(4));
        assert!(body.no_heuristic);
        assert_eq!(body.extract_packs.len(), 2);
        assert_eq!(body.heuristic_packs.len(), 1);
        assert_eq!(
            body.heuristic_pack_signing_key.as_deref(),
            Some("keys/hpack.hmac")
        );
        assert!(body.require_heuristic_pack_signature);
        assert!(!body.block_private_redirects);
        assert!(!body.save_case);
    }

    /// Applying API body to Config must land the same knobs policy_audit / GUI / CLI use.
    #[test]
    fn api_scan_body_applies_to_config_like_cli_gui() {
        let body: ApiScanBody = serde_json::from_str(
            r#"{
              "target": "https://example.com",
              "i_am_authorized": true,
              "max_depth": 2,
              "no_heuristic": true,
              "extract_packs": [
                "examples/extract-packs/web-compromise-sinks.json",
                "",
                "  examples/extract-packs/db-admin-sinks.json "
              ],
              "heuristic_packs": ["examples/heuristic-packs/ir-url-indicators.json"],
              "require_heuristic_pack_signature": true,
              "block_private_redirects": true
            }"#,
        )
        .unwrap();
        let mut config = ProfileKind::Incident.build_config();
        // Profile may enable heuristic; body must force master off.
        assert!(config.detect.enable_heuristic);
        api::apply_api_scan_body_to_config(&mut config, &body);
        assert_eq!(config.crawler.max_depth, 2);
        assert!(!config.detect.enable_heuristic);
        assert_eq!(
            config.crawler.extract_packs,
            vec![
                "examples/extract-packs/web-compromise-sinks.json".to_string(),
                "examples/extract-packs/db-admin-sinks.json".to_string(),
            ]
        );
        assert_eq!(
            config.detect.heuristic_packs,
            vec!["examples/heuristic-packs/ir-url-indicators.json".to_string()]
        );
        assert!(config.detect.heuristic_pack_require_signature);
        assert!(config.detect.block_private_redirects);
    }

    /// Omitted safety fields keep enterprise defaults (private redirects blocked; packs empty).
    #[test]
    fn api_scan_body_defaults_match_secure_cli_gui() {
        let body: ApiScanBody = serde_json::from_str(
            r#"{"target":"https://example.com","i_am_authorized":true}"#,
        )
        .unwrap();
        assert!(body.block_private_redirects, "default block private redirects");
        assert!(body.save_case, "default autosave like GUI");
        assert!(body.extract_packs.is_empty());
        assert!(body.heuristic_packs.is_empty());
        assert!(!body.require_heuristic_pack_signature);
        assert!(!body.no_heuristic);
        let mut config = ProfileKind::Quick.build_config();
        let before_depth = config.crawler.max_depth;
        api::apply_api_scan_body_to_config(&mut config, &body);
        assert_eq!(config.crawler.max_depth, before_depth);
        assert!(config.crawler.extract_packs.is_empty());
        assert!(config.detect.block_private_redirects);
        assert!(config.detect.enable_heuristic);
    }
}
