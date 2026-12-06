#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ThreatType;
    use std::path::Path;
    use std::io::Write;

    #[test]
    fn demo_pack_matches_contains_and_host_suffix() {
        let raw = r#"{
          "schema": "blacklink.heuristic-pack.v1",
          "id": "unit-demo",
          "rules": [
            {"id": "kw-casino", "match": "contains", "pattern": "casino", "threat_type": "illegal", "severity": "high"},
            {"id": "suf-top", "match": "host_suffix", "pattern": "bad.example", "threat_type": "suspicious", "severity": "medium"}
          ]
        }"#;
        let pack = CompiledHeuristicPack::from_str(raw).unwrap();
        let a = pack
            .check_url("https://cdn.example.com/path/casino-promo")
            .expect("contains");
        assert!(a.matched_rule.contains("kw-casino"));
        assert_eq!(a.threat_type, ThreatType::Illegal);

        let b = pack.check_url("https://seo.bad.example/x").expect("suffix");
        assert!(b.matched_rule.contains("suf-top"));
        assert_eq!(b.domain, "seo.bad.example");
    }

    #[test]
    fn pack_set_loads_example_file() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/demo-seo-keywords.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(!set.is_empty());
        assert!(set.rule_count() >= 2);
        let hit = set
            .check_url("https://cdn.example.com/wallet-connect/drain")
            .expect("demo pack should hit");
        assert!(hit.matched_rule.contains("heuristic-pack:"));
        assert!(
            hit.matched_rule.contains("regex-wallet-drain") || hit.matched_rule.contains("wallet")
        );
    }

    #[test]
    fn ir_url_indicators_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/ir-url-indicators.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let shell = set
            .check_url("https://evil.example/wp-content/uploads/x.php")
            .expect("shell path should hit");
        assert!(shell.matched_rule.contains("path-shell-drop"));
        let phish = set
            .check_url("https://cdn.example/login-verify/session")
            .expect("lure path should hit");
        assert!(
            phish.matched_rule.contains("lure-account-verify")
                || phish.matched_rule.contains("login")
        );
        let demo = set
            .check_url("https://a.evil.top/path")
            .expect("demo host_suffix should hit");
        assert!(demo.matched_rule.contains("abused-demo-suffix") || demo.matched_rule.contains("evil.top"));
    }

    #[test]
    fn malware_delivery_paths_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/malware-delivery-paths.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let drop = set
            .check_url("https://cdn.evil.example/uploads/payload.exe")
            .expect("upload exe should hit");
        assert!(drop.matched_rule.contains("exe-zip-under-upload"));
        let browser = set
            .check_url("https://update.evil.example/chrome-update/setup")
            .expect("browser update lure should hit");
        assert!(browser.matched_rule.contains("fake-browser-update"));
        let shell = set
            .check_url("https://x.example/c99.php")
            .expect("webshell name should hit");
        assert!(shell.matched_rule.contains("php-webshell-name"));
        let dbl = set
            .check_url("https://files.example/invoice.pdf.exe")
            .expect("double extension should hit");
        assert!(dbl.matched_rule.contains("double-extension"));
    }

    #[test]
    fn oa_erp_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/oa-erp-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let seeyon = set
            .check_url("https://oa.evil.example/seeyon/main.do")
            .expect("seeyon path should hit");
        assert!(seeyon.matched_rule.contains("seeyon-a8-path"));
        let pma = set
            .check_url("https://db.evil.example/phpmyadmin/")
            .expect("phpmyadmin should hit");
        assert!(pma.matched_rule.contains("phpmyadmin-path"));
        let admin = set
            .check_url("https://x.example/admin/login.php")
            .expect("admin login should hit");
        assert!(admin.matched_rule.contains("admin-console-login"));
        let k8s = set
            .check_url("https://k.example/kubernetes-dashboard/")
            .expect("k8s dashboard should hit");
        assert!(k8s.matched_rule.contains("kubernetes-dashboard"));
    }

    #[test]
    fn cloud_console_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/cloud-console-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let aws = set
            .check_url("https://console.aws.amazon.com/ec2/home")
            .expect("aws console should hit");
        assert!(aws.matched_rule.contains("aws-console-path"));
        let graf = set
            .check_url("https://mon.evil.example/grafana/")
            .expect("grafana should hit");
        assert!(graf.matched_rule.contains("grafana-prom-path"));
        let nacos = set
            .check_url("https://cfg.evil.example/nacos/")
            .expect("nacos should hit");
        assert!(nacos.matched_rule.contains("nacos-apollo-config"));
        let minio = set
            .check_url("https://obj.evil.example:9001/")
            .expect("minio console should hit");
        assert!(minio.matched_rule.contains("minio-s3-console"));
    }

    #[test]
    fn dev_debug_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/dev-debug-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let sw = set
            .check_url("https://api.evil.example/swagger-ui/")
            .expect("swagger should hit");
        assert!(sw.matched_rule.contains("swagger-openapi-ui"));
        let act = set
            .check_url("https://app.evil.example/actuator/health")
            .expect("actuator should hit");
        assert!(act.matched_rule.contains("spring-actuator"));
        let git = set
            .check_url("https://leak.evil.example/.git/config")
            .expect("git leak should hit");
        assert!(git.matched_rule.contains("git-env-leak"));
        let mq = set
            .check_url("https://mq.evil.example:15672/")
            .expect("rabbitmq should hit");
        assert!(mq.matched_rule.contains("rabbitmq-mgmt"));
    }

    #[test]
    fn ci_cd_registry_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/ci-cd-registry-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let harbor = set
            .check_url("https://reg.evil.example/harbor/")
            .expect("harbor should hit");
        assert!(harbor.matched_rule.contains("harbor-registry"));
        let nexus = set
            .check_url("https://repo.evil.example/nexus/")
            .expect("nexus should hit");
        assert!(nexus.matched_rule.contains("nexus-repository"));
        let argo = set
            .check_url("https://cd.evil.example/argocd/")
            .expect("argocd should hit");
        assert!(argo.matched_rule.contains("argocd-path"));
        let sonar = set
            .check_url("https://code.evil.example/sonarqube/")
            .expect("sonar should hit");
        assert!(sonar.matched_rule.contains("sonarqube-path"));
    }

    #[test]
    fn secret_config_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/secret-config-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let envp = set
            .check_url("https://leak.evil.example/.env")
            .expect("dotenv should hit");
        assert!(envp.matched_rule.contains("dotenv-file"));
        let ssh = set
            .check_url("https://leak.evil.example/id_rsa")
            .expect("ssh key should hit");
        assert!(ssh.matched_rule.contains("ssh-key-path"));
        let wp = set
            .check_url("https://cms.evil.example/wp-config.php.bak")
            .expect("wp-config should hit");
        assert!(wp.matched_rule.contains("wp-config-backup"));
        let sql = set
            .check_url("https://db.evil.example/dump.sql")
            .expect("sql dump should hit");
        assert!(sql.matched_rule.contains("sql-dump-path"));
    }

    #[test]
    fn identity_sso_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/identity-sso-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let kc = set
            .check_url("https://sso.evil.example/auth/realms/demo")
            .expect("keycloak should hit");
        assert!(kc.matched_rule.contains("keycloak-path"));
        let saml = set
            .check_url("https://idp.evil.example/saml/acs")
            .expect("saml should hit");
        assert!(saml.matched_rule.contains("saml-acs"));
        let oidc = set
            .check_url("https://id.evil.example/.well-known/openid-configuration")
            .expect("oidc should hit");
        assert!(oidc.matched_rule.contains("oidc-discovery"));
        let ldap = set
            .check_url("https://dir.evil.example/phpldapadmin/")
            .expect("ldap admin should hit");
        assert!(ldap.matched_rule.contains("ldap-admin-ui"));
    }


    #[test]
    fn backup_storage_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/backup-storage-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let nas = set
            .check_url("https://store.evil.example/truenas/")
            .expect("nas should hit");
        assert!(nas.matched_rule.contains("nas-admin-path"));
        let minio = set
            .check_url("https://obj.evil.example/minio/")
            .expect("minio should hit");
        assert!(minio.matched_rule.contains("minio-s3-console"));
        let bak = set
            .check_url("https://bk.evil.example/veeam/")
            .expect("backup appliance should hit");
        assert!(bak.matched_rule.contains("backup-appliance-path"));
        let dump = set
            .check_url("https://files.evil.example/backups/db.sql.gz")
            .expect("snapshot export should hit");
        assert!(dump.matched_rule.contains("snapshot-export-path"));
    }


    #[test]
    fn observability_ui_exposure_pack_loads_and_hits() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/observability-ui-exposure.json");
        let set = HeuristicPackSet::load_paths(&[pack_path.display().to_string()])
            .expect("load observability pack");
        assert!(set.rule_count() >= 6);
        assert!(set.pack_ids().iter().any(|id| id == "observability-ui-exposure"));
        let prom = set
            .check_url("https://metrics.evil.example/prometheus/graph")
            .expect("prometheus should hit");
        assert!(prom.matched_rule.contains("prometheus-path"));
        let graf = set
            .check_url("https://dash.evil.example/grafana/d/abc123")
            .expect("grafana should hit");
        assert!(graf.matched_rule.contains("grafana-path"));
        let kib = set
            .check_url("https://logs.evil.example/app/kibana/discover")
            .expect("kibana should hit");
        assert!(kib.matched_rule.contains("kibana-elastic-path"));
        let am = set
            .check_url("https://alert.evil.example/alertmanager/#/alerts")
            .expect("alertmanager should hit");
        assert!(am.matched_rule.contains("alertmanager-path"));
    }


    #[test]
    fn mq_broker_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/mq-broker-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let rmq = set
            .check_url("https://mq.evil.example/rabbitmq/")
            .expect("rabbitmq should hit");
        assert!(rmq.matched_rule.contains("rabbitmq-mgmt-path"));
        let kafka = set
            .check_url("https://stream.evil.example/kafka-ui/")
            .expect("kafka should hit");
        assert!(kafka.matched_rule.contains("kafka-ui-path"));
        let nats = set
            .check_url("https://bus.evil.example/varz")
            .expect("nats should hit");
        assert!(nats.matched_rule.contains("nats-monitor-path"));
        let flower = set
            .check_url("https://jobs.evil.example/flower/")
            .expect("flower should hit");
        assert!(flower.matched_rule.contains("celery-flower-path"));
    }


    #[test]
    fn vault_secrets_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/vault-secrets-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let vault = set
            .check_url("https://sec.evil.example/ui/vault/secrets")
            .expect("vault should hit");
        assert!(vault.matched_rule.contains("hashicorp-vault-path"));
        let inf = set
            .check_url("https://cfg.evil.example/infisical/")
            .expect("infisical should hit");
        assert!(inf.matched_rule.contains("infisical-path"));
        let aws = set
            .check_url("https://console.aws.amazon.com/secretsmanager/home")
            .expect("aws should hit");
        assert!(aws.matched_rule.contains("aws-secretsmanager-path"));
        let kv = set
            .check_url("https://app.vault.azure.net/secrets/demo")
            .expect("keyvault should hit");
        assert!(kv.matched_rule.contains("azure-keyvault-path"));
    }

    
    #[test]
    fn db_console_exposure_pack_loads_and_hits() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/heuristic-packs/db-console-exposure.json");
        let set = HeuristicPackSet::load_paths(&[path.display().to_string()]).unwrap();
        assert!(set.rule_count() >= 6);
        let pma = set
            .check_url("https://db.evil.example/phpmyadmin/")
            .expect("phpmyadmin should hit");
        assert!(pma.matched_rule.contains("phpmyadmin-path"));
        let adm = set
            .check_url("https://db.evil.example/adminer.php")
            .expect("adminer should hit");
        assert!(adm.matched_rule.contains("adminer-path"));
        let redis = set
            .check_url("https://cache.evil.example/redisinsight/")
            .expect("redis should hit");
        assert!(redis.matched_rule.contains("redis-ui-path"));
        let cb = set
            .check_url("https://sql.evil.example/cloudbeaver/")
            .expect("cloudbeaver should hit");
        assert!(cb.matched_rule.contains("cloudbeaver-path"));
    }

#[test]
    fn rejects_bad_schema() {
        let raw = r#"{"schema":"nope","id":"x","rules":[]}"#;
        assert!(CompiledHeuristicPack::from_str(raw).is_err());
    }

    #[test]
    fn sign_and_verify_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "bl-hpack-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("in.json");
        let signed = dir.join("signed.json");
        let raw = r#"{
          "schema": "blacklink.heuristic-pack.v1",
          "id": "signed-demo",
          "description": "unit",
          "rules": [
            {"id": "kw", "match": "contains", "pattern": "evilmarker", "threat_type": "scam", "severity": "high"}
          ]
        }"#;
        std::fs::write(&input, raw).unwrap();
        let key = b"unit-hpack-secret";
        sign_heuristic_pack_file(&input, &signed, Some(key)).unwrap();

        let opts_ok = HeuristicPackLoadOptions {
            signing_key: Some(key.to_vec()),
            require_signature: true,
        };
        let set =
            HeuristicPackSet::load_paths_with_options(&[signed.display().to_string()], &opts_ok)
                .unwrap();
        assert_eq!(set.pack_ids(), vec!["signed-demo".to_string()]);
        assert!(set.check_url("https://x/evilmarker").is_some());

        let report = verify_heuristic_pack_file(&signed, &opts_ok).unwrap();
        assert!(report.overall_ok);
        assert_eq!(report.signature_valid, Some(true));
        assert!(report.payload_hash_ok);

        // Tamper rules after signing.
        let mut tampered: HeuristicPackFile =
            serde_json::from_str(&std::fs::read_to_string(&signed).unwrap()).unwrap();
        tampered.rules[0].pattern = "other".into();
        let tampered_path = dir.join("tampered.json");
        std::fs::write(
            &tampered_path,
            serde_json::to_string_pretty(&tampered).unwrap(),
        )
        .unwrap();
        let bad = HeuristicPackSet::load_paths_with_options(
            &[tampered_path.display().to_string()],
            &opts_ok,
        );
        assert!(bad.is_err());

        // require_signature rejects unsigned.
        let opts_req = HeuristicPackLoadOptions {
            signing_key: Some(key.to_vec()),
            require_signature: true,
        };
        assert!(HeuristicPackSet::load_paths_with_options(
            &[input.display().to_string()],
            &opts_req
        )
        .is_err());

        // Soft mode still loads unsigned.
        assert!(HeuristicPackSet::load_paths_with_options(
            &[input.display().to_string()],
            &HeuristicPackLoadOptions::default()
        )
        .is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_key_fails_when_signature_present() {
        let dir = std::env::temp_dir().join(format!(
            "bl-hpack-wrong-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(1)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("in.json");
        let signed = dir.join("signed.json");
        let mut f = std::fs::File::create(&input).unwrap();
        write!(
            f,
            r#"{{"schema":"blacklink.heuristic-pack.v1","id":"x","rules":[{{"id":"a","match":"contains","pattern":"z","threat_type":"custom","severity":"low"}}]}}"#
        )
        .unwrap();
        sign_heuristic_pack_file(&input, &signed, Some(b"correct-key")).unwrap();
        let opts = HeuristicPackLoadOptions {
            signing_key: Some(b"wrong-key".to_vec()),
            require_signature: false,
        };
        assert!(
            HeuristicPackSet::load_paths_with_options(&[signed.display().to_string()], &opts)
                .is_err()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
