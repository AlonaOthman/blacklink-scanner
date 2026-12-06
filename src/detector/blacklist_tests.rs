//! BlacklistStore unit tests (split from blacklist.rs / #2138).
//!
//! **No behavior change** — relocate only.

use super::*;

#[test]
fn parses_dshield_rows_as_cidr_ranges() {
    let row = "45.33.41.0\t45.33.41.255\t24\t572\tAKAMAI-LINODE-AP";
    assert_eq!(
        parse_dshield_block_line(row),
        Some("45.33.41.0/24".to_string())
    );
}

#[test]
fn ignores_invalid_dshield_rows() {
    assert_eq!(parse_dshield_block_line("start end bits"), None);
}

#[test]
fn parses_threatfox_mixed_ioc_rows() {
    let source = RemoteSource {
        name: "abuse.ch ThreatFox recent IOCs".to_string(),
        urls: vec!["https://threatfox.abuse.ch/export/csv/recent/"],
        homepage: "https://threatfox.abuse.ch/",
        authority: "abuse.ch",
        format: SourceFormat::ThreatFoxCsv,
        threat_type: "malware",
        severity: "high",
        description: "Recent malware and payload-delivery IOCs from ThreatFox",
        confidence: 0.86,
        refresh_hint: "frequent",
        retries: None,
        timeout_secs: Some(30),
    };
    let csv = r#"
# "first_seen_utc","ioc_id","ioc_value","ioc_type","threat_type","fk_malware","malware_alias","malware_printable","last_seen_utc","confidence_level","is_compromised","reference","tags","anonymous","reporter"
"2026-07-05 17:37:28","1","bad.example","domain","payload_delivery","x","None","ClearFake","","100","False","None","tag","1","anon"
"2026-07-05 17:37:29","2","https://bad.example/a","url","payload_delivery","x","None","ClearFake","","90","False","None","tag","1","anon"
"2026-07-05 17:37:30","3","203.0.113.7:443","ip:port","botnet_cc","x","None","Bot","","70","False","None","tag","1","anon"
"#;

    let entries = parse_threatfox_csv(csv, &source);

    assert!(entries
        .iter()
        .any(|entry| entry.indicator_type == "domain" && entry.domain == "bad.example"));
    assert!(entries
        .iter()
        .any(|entry| entry.indicator_type == "url" && entry.domain == "https://bad.example/a"));
    assert!(entries
        .iter()
        .any(|entry| entry.indicator_type == "ip" && entry.domain == "203.0.113.7"));
}

#[test]
fn rejects_tampered_package_payload_hash() {
    let mut store = BlacklistStore::new();
    store.insert_entry(BlacklistEntry {
        domain: "bad.example".to_string(),
        indicator_type: "domain".to_string(),
        threat_type: "malware".to_string(),
        severity: "high".to_string(),
        description: "test".to_string(),
        source: "custom".to_string(),
        added_at: Utc::now(),
        expires_at: None,
        confidence: 1.0,
    });

    let json = store.to_enterprise_package_json_with_options(None).unwrap();
    let tampered = json.replace("bad.example", "changed.example");

    assert!(BlacklistStore::parse_package_json(&tampered).is_err());
}

#[test]
fn signed_package_verifies_with_key() {
    use crate::detector::package_sign::PackageVerifyOptions;

    let mut store = BlacklistStore::new();
    store.insert_entry(BlacklistEntry {
        domain: "signed.example".to_string(),
        indicator_type: "domain".to_string(),
        threat_type: "malware".to_string(),
        severity: "high".to_string(),
        description: "signed".to_string(),
        source: "custom".to_string(),
        added_at: Utc::now(),
        expires_at: None,
        confidence: 1.0,
    });

    let key = b"unit-test-signing-key";
    let dir = std::env::temp_dir().join(format!(
        "bltip-sign-{}",
        Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("signed.bltip");
    store
        .export_to_file_with_options(path.to_str().unwrap(), Some(key))
        .unwrap();

    let ok = BlacklistStore::verify_package_file(
        path.to_str().unwrap(),
        &PackageVerifyOptions {
            signing_key: Some(key.to_vec()),
            require_signature: true,
        },
    )
    .unwrap();
    assert!(ok.overall_ok, "{:?}", ok.notes);
    assert_eq!(ok.signature_valid, Some(true));

    let bad = BlacklistStore::verify_package_file(
        path.to_str().unwrap(),
        &PackageVerifyOptions {
            signing_key: Some(b"wrong-key".to_vec()),
            require_signature: true,
        },
    )
    .unwrap();
    assert!(!bad.overall_ok);
    assert_eq!(bad.signature_valid, Some(false));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn require_signature_rejects_unsigned() {
    use crate::detector::package_sign::PackageVerifyOptions;

    let mut store = BlacklistStore::new();
    store.insert_entry(BlacklistEntry {
        domain: "unsigned.example".to_string(),
        indicator_type: "domain".to_string(),
        threat_type: "malware".to_string(),
        severity: "medium".to_string(),
        description: "unsigned".to_string(),
        source: "custom".to_string(),
        added_at: Utc::now(),
        expires_at: None,
        confidence: 0.8,
    });

    let dir = std::env::temp_dir().join(format!(
        "bltip-unsigned-{}",
        Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("unsigned.bltip");
    store.export_to_file(path.to_str().unwrap()).unwrap();

    let report = BlacklistStore::verify_package_file(
        path.to_str().unwrap(),
        &PackageVerifyOptions {
            signing_key: Some(b"k".to_vec()),
            require_signature: true,
        },
    )
    .unwrap();
    assert!(!report.overall_ok);
    assert!(!report.signature_present);

    let imported = BlacklistStore::import_from_file(path.to_str().unwrap()).unwrap();
    assert_eq!(imported.entries.len(), 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn source_health_warns_on_sharp_drop() {
    let source = DataSource {
        name: "unit-test-source".to_string(),
        url: None,
        homepage: None,
        authority: None,
        format: None,
        refresh_hint: None,
        updated_at: Utc::now(),
        entry_count: 100,
        previous_entry_count: Some(500),
        last_error: None,
        last_success_at: Some(Utc::now()),
        consecutive_failures: 0,
    };

    let warning = source_health_warning(&source).unwrap();
    assert!(warning.contains("dropped sharply"));
}

#[test]
fn atomic_package_write_replaces_existing_content() {
    let path = std::env::temp_dir().join(format!(
        "blacklink-atomic-test-{}.bltip",
        Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    let backup = path.with_extension("bltip.bak");

    atomic_write_package(&path, b"old").unwrap();
    atomic_write_package(&path, b"new").unwrap();

    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert!(!backup.exists());

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(backup);
}
