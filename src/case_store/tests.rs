//! Case store unit tests.
use super::*;
use chrono::Utc;
use crate::model::{
    DetectionResult, FindingStatus, IncidentResponse, PolicyAudit, ScanReport, ScanStage, Severity,
    ThreatType,
};

fn sample_report() -> ScanReport {
        let mut report = ScanReport {
            schema_version: "blacklink.report.v2".into(),
            target: "https://example.com".into(),
            start_time: Utc::now(),
            end_time: Utc::now(),
            duration_secs: 1.5,
            total_pages: 3,
            total_links: 10,
            internal_links: 7,
            external_links: 3,
            observed_package_urls: Vec::new(),
            observed_external_links: vec!["https://evil.example/".into()],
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
            policy_audit: Some(PolicyAudit {
                profile: Some("incident".into()),
                max_depth: 5,
                concurrency: 20,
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
                threat_package_entries: Some(10),
                threat_package_age_hours: Some(1),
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
    fn export_by_path_pipeline_formats() {
        let path = std::env::temp_dir().join(format!(
            "blacklink-cases-export-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let store = CaseStore::open(&path).unwrap();
        let summary = store.save_report(&sample_report(), Some("export note")).unwrap();
        let dir = std::env::temp_dir().join(format!(
            "blacklink-case-export-out-{}",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let sarif = dir.join("case.sarif");
        let html = dir.join("case.html");
        let md = dir.join("case.md");
        let json = dir.join("case.json");
        let blcase = dir.join("case.blcase");
        assert_eq!(store.export_by_path(&summary.id, &sarif, false).unwrap(), "sarif");
        assert_eq!(store.export_by_path(&summary.id, &html, true).unwrap(), "html");
        assert_eq!(store.export_by_path(&summary.id, &md, false).unwrap(), "ir");
        assert_eq!(store.export_by_path(&summary.id, &json, false).unwrap(), "json");
        assert_eq!(store.export_by_path(&summary.id, &blcase, false).unwrap(), "blcase");
        let sarif_body = std::fs::read_to_string(&sarif).unwrap();
        assert!(sarif_body.contains("version"), "sarif body has version");
        assert!(sarif_body.contains("runs"), "sarif runs");
        let (kind, ctype, mem) = store.export_bytes(&summary.id, "sarif", false).unwrap();
        assert_eq!(kind, "sarif");
        assert!(ctype.contains("sarif"));
        assert!(mem.contains("runs"));
        let (kind, _, pack_body) = store.export_bytes(&summary.id, "blcase", false).unwrap();
        assert_eq!(kind, "blcase");
        assert!(pack_body.contains("blacklink.case-pack") || pack_body.contains(&summary.id));
        let html_body = std::fs::read_to_string(&html).unwrap();
        assert!(html_body.to_ascii_lowercase().contains("html"), "html body");
        let md_body = std::fs::read_to_string(&md).unwrap();
        assert!(!md_body.is_empty(), "md body");
        let json_body = std::fs::read_to_string(&json).unwrap();
        assert!(json_body.contains(&summary.id), "json case id");
        assert!(blcase.is_file(), "blcase file");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_list_get_update_delete_roundtrip() {
        let path = std::env::temp_dir().join(format!(
            "blacklink-cases-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let store = CaseStore::open(&path).unwrap();
        let summary = store
            .save_report(&sample_report(), Some("ir note"))
            .unwrap();
        assert!(summary.id.starts_with("case-"));
        assert_eq!(summary.open_findings, 1);
        assert_eq!(store.count().unwrap(), 1);

        let listed = store.list(10).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, summary.id);

        let mut record = store.get(&summary.id).unwrap().expect("record");
        assert_eq!(record.report.target, "https://example.com");
        let fp = record.report.suspicious_domains[0].fingerprint.clone();
        assert!(record
            .report
            .set_finding_status(&fp, FindingStatus::FalsePositive));
        let updated = store.update_report(&summary.id, &record.report).unwrap();
        assert_eq!(updated.open_findings, 0);

        store
            .export_json(&summary.id, &path.with_extension("json"))
            .unwrap();
        assert!(path.with_extension("json").exists());

        assert!(store.delete(&summary.id).unwrap());
        assert_eq!(store.count().unwrap(), 0);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("json"));
    }

    #[test]
    fn blcase_roundtrip_preserves_findings_and_note() {
        let path = std::env::temp_dir().join(format!(
            "blacklink-cases-blcase-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let pack_path = std::env::temp_dir().join(format!(
            "blacklink-case-{}.blcase",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let store = CaseStore::open(&path).unwrap();
        let mut report = sample_report();
        report.rebuild_incident_response();
        let summary = store.save_report(&report, Some("analyst note")).unwrap();
        store.export_blcase(&summary.id, &pack_path).unwrap();
        assert!(pack_path.exists());
        let raw = std::fs::read_to_string(&pack_path).unwrap();
        assert!(raw.contains(CASE_PACK_SCHEMA));
        assert!(raw.contains(&summary.id));

        // import into a fresh DB
        let path2 = std::env::temp_dir().join(format!(
            "blacklink-cases-blcase-in-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let store2 = CaseStore::open(&path2).unwrap();
        let imported = store2.import_blcase(&pack_path).unwrap();
        assert_eq!(imported.id, summary.id);
        assert_eq!(imported.note.as_deref(), Some("analyst note"));
        let rec = store2.get(&imported.id).unwrap().unwrap();
        assert_eq!(
            rec.report.suspicious_domains.len(),
            report.suspicious_domains.len()
        );
        assert_eq!(
            rec.report.suspicious_domains[0].fingerprint,
            report.suspicious_domains[0].fingerprint
        );

        // re-import is upsert (no duplicate)
        store2.import_blcase(&pack_path).unwrap();
        assert_eq!(store2.count().unwrap(), 1);

        // bare CaseRecord JSON still imports
        let bare = std::env::temp_dir().join(format!(
            "blacklink-case-bare-{}.json",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        store.export_json(&summary.id, &bare).unwrap();
        let path3 = std::env::temp_dir().join(format!(
            "blacklink-cases-bare-in-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let store3 = CaseStore::open(&path3).unwrap();
        let from_bare = store3.import_blcase(&bare).unwrap();
        assert_eq!(from_bare.id, summary.id);

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&path2);
        let _ = std::fs::remove_file(&path3);
        let _ = std::fs::remove_file(&pack_path);
        let _ = std::fs::remove_file(&bare);
    }

    #[test]
    fn compare_detects_added_and_removed() {
        let path = std::env::temp_dir().join(format!(
            "blacklink-cases-diff-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let store = CaseStore::open(&path).unwrap();
        let left = sample_report();
        let mut right = sample_report();
        right.suspicious_domains.push(DetectionResult::with_context(
            "new.evil".into(),
            ThreatType::Malware,
            Severity::Critical,
            "exact:new.evil".into(),
            "block".into(),
        ));
        // remove original from right -> removed, keep only new
        // actually keep both for added only
        let s1 = store.save_report(&left, None).unwrap();
        let s2 = store.save_report(&right, None).unwrap();
        let diff = store.compare(&s1.id, &s2.id).unwrap();
        assert_eq!(diff.added.len(), 1);
        assert_eq!(diff.added[0].domain, "new.evil");
        assert_eq!(diff.removed.len(), 0);
        assert_eq!(diff.unchanged_count, 1);

        // right loses original finding
        right.suspicious_domains = right
            .suspicious_domains
            .into_iter()
            .filter(|f| f.domain == "new.evil")
            .collect();
        right.rebuild_incident_response();
        let s3 = store.save_report(&right, None).unwrap();
        let diff2 = store.compare(&s1.id, &s3.id).unwrap();
        assert_eq!(diff2.added.len(), 1);
        assert_eq!(diff2.removed.len(), 1);
        let _ = std::fs::remove_file(&path);
    }
