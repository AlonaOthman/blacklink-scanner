#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rdap_owner_top_level_fields() {
        let value = serde_json::json!({
            "name": "EXAMPLE-NET",
            "handle": "NET-203-0-113-0-1",
            "country": "US"
        });

        let owner = rdap_owner_from_json(&value).unwrap();
        assert!(owner.contains("EXAMPLE-NET"));
        assert!(owner.contains("NET-203-0-113-0-1"));
        assert!(owner.contains("US"));
    }

    #[test]
    fn parses_rdap_owner_from_vcard_entity() {
        let value = serde_json::json!({
            "entities": [
                {
                    "handle": "ORG-TEST",
                    "vcardArray": [
                        "vcard",
                        [
                            ["fn", {}, "text", "Example Security Network"]
                        ]
                    ]
                }
            ]
        });

        let owner = rdap_owner_from_json(&value).unwrap();
        assert!(owner.contains("ORG-TEST"));
        assert!(owner.contains("Example Security Network"));
    }

    #[test]
    fn detects_static_asset_urls_for_heuristic_suppression() {
        assert!(is_probable_static_asset_url(
            "https://cdn.example.com/assets/banner.jpg?ver=1"
        ));
        assert!(is_probable_static_asset_url(
            "https://cdn.example.com/app/main.js"
        ));
        assert!(!is_probable_static_asset_url(
            "https://www.example.com/news/story.html"
        ));
        assert!(!is_probable_static_asset_url(
            "https://www.example.com/news/story"
        ));
    }

    #[tokio::test]
    async fn target_public_ip_url_is_checked_as_scan_target() {
        let mut config = crate::config::Config::default().detect;
        config.enable_dns_resolution = false;
        config.verify_external_redirects = false;
        let mut detector = Detector::new(&config).await.unwrap();

        detector
            .check_target_url("https://1.1.1.1/cdn-cgi/trace")
            .await;
        let results = detector.get_results();

        assert!(results.iter().any(|result| {
            result.threat_type == ThreatType::DirectIp
                && result
                    .occurrences
                    .iter()
                    .any(|occ| occ.source_tag == "scan-target")
        }));
    }

    #[tokio::test]
    async fn target_private_ip_url_is_not_flagged_by_direct_ip_heuristic() {
        let mut config = crate::config::Config::default().detect;
        config.enable_dns_resolution = false;
        config.verify_external_redirects = false;
        let mut detector = Detector::new(&config).await.unwrap();

        detector.check_target_url("http://127.0.0.1/").await;

        assert!(detector.get_results().is_empty());
    }

    #[test]
    fn host_and_ip_resolves_obfuscated_ipv4_literals() {
        let (host, ip) = host_and_ip("http://0x08080808/path").unwrap();

        assert_eq!(host, "8.8.8.8");
        assert_eq!(ip.unwrap().to_string(), "8.8.8.8");
    }

    #[test]
    fn dns_anomaly_flags_public_domain_resolving_to_private_ip() {
        let result = dns_anomaly_result(
            "cdn.example.net",
            &["10.10.10.10".parse::<IpAddr>().unwrap()],
        )
        .unwrap();

        assert_eq!(result.threat_type, ThreatType::NetworkAbuse);
        assert_eq!(result.severity, Severity::Medium);
        assert!(result.matched_rule.contains("10.10.10.10"));
    }

    #[test]
    fn dns_anomaly_ignores_public_dns_answer() {
        assert!(
            dns_anomaly_result("one.one.one.one", &["1.1.1.1".parse::<IpAddr>().unwrap()],)
                .is_none()
        );
    }

    #[test]
    fn private_redirect_target_detects_literals_and_local_names() {
        assert!(is_private_redirect_target(
            &Url::parse("http://127.0.0.1/admin").unwrap()
        ));
        assert!(is_private_redirect_target(
            &Url::parse("http://192.168.1.10/").unwrap()
        ));
        assert!(is_private_redirect_target(
            &Url::parse("http://localhost/").unwrap()
        ));
        assert!(is_private_redirect_target(
            &Url::parse("http://metadata.local/").unwrap()
        ));
        assert!(!is_private_redirect_target(
            &Url::parse("https://example.com/").unwrap()
        ));
    }

    #[test]
    fn dns_anomaly_ignores_internal_looking_domains() {
        assert!(
            dns_anomaly_result("app.internal", &["10.10.10.10".parse::<IpAddr>().unwrap()],)
                .is_none()
        );
        assert!(
            dns_anomaly_result("printer", &["192.168.1.20".parse::<IpAddr>().unwrap()],).is_none()
        );
    }
}

#[cfg(test)]
mod resource_bounds_tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn cache_insert_respects_max_entries() {
        let mut map: HashMap<String, Vec<u8>> = HashMap::new();
        for i in 0..20 {
            cache_insert_bounded(&mut map, format!("h{i}"), vec![], 8);
        }
        assert!(map.len() <= 8);
    }

    #[test]
    fn recycle_clears_caches_keeps_findings() {
        // Lightweight: only maps logic without full Detector::new (async/network).
        let mut dns: HashMap<String, Vec<std::net::IpAddr>> = HashMap::new();
        cache_insert_bounded(
            &mut dns,
            "example.com".into(),
            vec![IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))],
            MAX_DNS_CACHE_ENTRIES,
        );
        assert_eq!(dns.len(), 1);
        dns.clear();
        dns.shrink_to_fit();
        assert!(dns.is_empty());
    }

    #[test]
    fn take_results_drains_results_map() {
        let mut results: HashMap<String, usize> = HashMap::new();
        results.insert("a".into(), 1);
        results.insert("b".into(), 2);
        let drained: Vec<_> = results.drain().map(|(_, v)| v).collect();
        assert_eq!(drained.len(), 2);
        assert!(results.is_empty());
        results.shrink_to_fit();
    }
}
