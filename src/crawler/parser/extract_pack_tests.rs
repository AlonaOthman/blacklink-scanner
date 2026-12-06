#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_pack_demo_recovers_declared_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/demo-seo-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load pack");
        assert!(pack.rule_count() >= 3);
        let html = r#"
            <div data-cdn="https://pack-cdn.bad.example/c.js"></div>
            <script>
              var ajaxurl = "https://pack-ajax.bad.example/a";
              var cfg = {"beacon":"https://pack-beacon.bad.example/b"};
            </script>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-cdn.bad.example",
            "pack-ajax.bad.example",
            "pack-beacon.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
        assert!(links.iter().all(|l| l.source_tag == "pack-rule"));
    }

    #[test]
    fn extract_pack_rejects_wrong_schema() {
        let raw = r#"{"schema":"other","rules":[]}"#;
        assert!(CompiledExtractPack::from_str(raw).is_err());
    }

    #[test]
    fn web_compromise_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/web-compromise-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load web-compromise pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <iframe src="https://pack-iframe.bad.example/h.js" style="display:none"></iframe>
            <script src="https://pack-script.bad.example/a.js"></script>
            <meta http-equiv="refresh" content="0;url=https://pack-meta.bad.example/r">
            <script>location.href="https://pack-loc.bad.example/x";</script>
            <link href="https://pack-prefetch.bad.example/p" rel="dns-prefetch">
            {"cdn":"https://pack-cdn.bad.example/c.js"}
            include "https://pack-php.bad.example/i.php";
            siteurl = "https://pack-wp.bad.example/";
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-iframe.bad.example",
            "pack-script.bad.example",
            "pack-meta.bad.example",
            "pack-loc.bad.example",
            "pack-prefetch.bad.example",
            "pack-cdn.bad.example",
            "pack-php.bad.example",
            "pack-wp.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn cms_seo_inject_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/cms-seo-inject-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load cms-seo pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            siteurl = "https://pack-wp-seo.bad.example/";
            wp_enqueue_script('x', "https://pack-enqueue.bad.example/x.js");
            document.write("https://pack-dwrite.bad.example/a.js");
            <a style="display:none" href="https://pack-hidden.bad.example/h">x</a>
            <a href="https://pack-hrefhide.bad.example/y" style="font-size:0">y</a>
            addScriptDeclaration("var u='https://pack-joomla.bad.example/j.js'");
            wp_footer("https://pack-footer.bad.example/f.js");
            atob("YWJjZGVmZ2hpams=") + "https://pack-b64.bad.example/b.js";
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-wp-seo.bad.example",
            "pack-enqueue.bad.example",
            "pack-dwrite.bad.example",
            "pack-hidden.bad.example",
            "pack-hrefhide.bad.example",
            "pack-joomla.bad.example",
            "pack-footer.bad.example",
            "pack-b64.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn supply_chain_script_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/supply-chain-script-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load supply-chain pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <script src="https://pack-script.bad.example/a.js"></script>
            <link rel="modulepreload" href="https://pack-modpreload.bad.example/m.js">
            {"lodash":"https://pack-importmap.bad.example/lodash.js"}
            navigator.serviceWorker.register("https://pack-sw.bad.example/sw.js");
            __webpack_public_path__ = "https://pack-webpack.bad.example/";
            import("https://pack-dynimport.bad.example/chunk.js");
            script.src = "https://pack-dynsrc.bad.example/x.js";
            fetch("https://pack-fetch.bad.example/api.js");
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-script.bad.example",
            "pack-modpreload.bad.example",
            "pack-importmap.bad.example",
            "pack-sw.bad.example",
            "pack-webpack.bad.example",
            "pack-dynimport.bad.example",
            "pack-dynsrc.bad.example",
            "pack-fetch.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn redirect_obfuscation_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/redirect-obfuscation-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load redirect pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <meta http-equiv="refresh" content="0;url=https://pack-meta.bad.example/r">
            <script>location.href="https://pack-loc.bad.example/x";</script>
            <base href="https://pack-base.bad.example/">
            <form action="https://pack-form.bad.example/s"></form>
            <a data-redirect="https://pack-data.bad.example/d">x</a>
            <iframe srcdoc="go https://pack-srcdoc.bad.example/i"></iframe>
            <object data="https://pack-object.bad.example/o"></object>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-meta.bad.example",
            "pack-loc.bad.example",
            "pack-base.bad.example",
            "pack-form.bad.example",
            "pack-data.bad.example",
            "pack-srcdoc.bad.example",
            "pack-object.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn websocket_worker_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/websocket-worker-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load websocket-worker pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            new WebSocket("wss://pack-ws.bad.example/sock");
            new Worker("https://pack-worker.bad.example/w.js");
            new SharedWorker("https://pack-shared.bad.example/sw.js");
            new EventSource("https://pack-sse.bad.example/events");
            importScripts("https://pack-importscripts.bad.example/i.js");
            navigator.sendBeacon("https://pack-beacon.bad.example/b");
            xhr.open("GET", "https://pack-xhr.bad.example/api");
            iceServers: [{ urls: "turn://pack-turn.bad.example:3478" }]
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-ws.bad.example",
            "pack-worker.bad.example",
            "pack-shared.bad.example",
            "pack-sse.bad.example",
            "pack-importscripts.bad.example",
            "pack-beacon.bad.example",
            "pack-xhr.bad.example",
            "pack-turn.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn tracking_beacon_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/tracking-beacon-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load tracking-beacon pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <img width="1" height="1" src="https://pack-pixel.bad.example/p.gif">
            gtag("config", "G-X", {"send_to":"https://pack-gtag.bad.example/g"});
            {"collect":"https://pack-collect.bad.example/c"}
            new Image().src = "https://pack-newimg.bad.example/i";
            <script src="https://www.googletagmanager.com/gtm.js?id=GTM-X"></script>
            <div data-track-url="https://pack-datatrack.bad.example/t"></div>
            <img src="https://pack-pixel2.bad.example/q.gif" height="1" width="1">
            fbq("init", "1", {"agent":"https://pack-fbq.bad.example/f"});
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-pixel.bad.example",
            "pack-gtag.bad.example",
            "pack-collect.bad.example",
            "pack-newimg.bad.example",
            "www.googletagmanager.com",
            "pack-datatrack.bad.example",
            "pack-pixel2.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn mail_phish_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/mail-phish-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load mail-phish pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <form action="https://pack-formlogin.bad.example/s" method="post" id="login"></form>
            <a href="https://pack-verify.bad.example/verify-account">x</a>
            <a href="https://pack-oauth.bad.example/oauth/authorize?x=1">o</a>
            click="https://pack-click.bad.example/r"
            <div data-email-url="https://pack-dataemail.bad.example/m"></div>
            <meta http-equiv="refresh" content="0;url=https://pack-mailmeta.bad.example/r">
            window.open("https://pack-winlogin.bad.example/webmail");
            unsubscribe: "https://pack-unsub.bad.example/u"
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-formlogin.bad.example",
            "pack-verify.bad.example",
            "pack-oauth.bad.example",
            "pack-click.bad.example",
            "pack-dataemail.bad.example",
            "pack-mailmeta.bad.example",
            "pack-winlogin.bad.example",
            "pack-unsub.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn media_embed_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/media-embed-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load media-embed pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <iframe src="https://pack-iframe.bad.example/e"></iframe>
            <video src="https://pack-video.bad.example/v.mp4" poster="https://pack-poster.bad.example/p.jpg"></video>
            <audio src="https://pack-audio.bad.example/a.mp3"></audio>
            <source src="https://pack-source.bad.example/s.mp4">
            <track src="https://pack-track.bad.example/t.vtt">
            <object data="https://pack-object.bad.example/o.swf"></object>
            <embed src="https://pack-embed.bad.example/e.swf">
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-iframe.bad.example",
            "pack-video.bad.example",
            "pack-poster.bad.example",
            "pack-audio.bad.example",
            "pack-source.bad.example",
            "pack-track.bad.example",
            "pack-object.bad.example",
            "pack-embed.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn remote_access_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/remote-access-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load remote-access pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <a href="https://pack-vpn.bad.example/vpn/login">vpn</a>
            <script>var u="https://pack-rdp.bad.example/rdweb/pages";</script>
            {"remote":"https://pack-wg.bad.example/wg-easy/"}
            <a href="https://pack-ssh.bad.example/wetty/">shell</a>
            var z="https://pack-zt.bad.example/headscale/";
            var a="https://pack-desk.bad.example/rustdesk/";
            {"remote_url":"https://pack-json.bad.example/gateway"}
            <iframe src="https://pack-iframe.bad.example/guacamole/"></iframe>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-vpn.bad.example",
            "pack-rdp.bad.example",
            "pack-wg.bad.example",
            "pack-ssh.bad.example",
            "pack-zt.bad.example",
            "pack-desk.bad.example",
            "pack-json.bad.example",
            "pack-iframe.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    #[test]
    fn k8s_service_mesh_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/k8s-service-mesh-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load k8s-service-mesh pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <a href="https://pack-k8s.bad.example/kubernetes-dashboard/">dash</a>
            var a="https://pack-argo.bad.example/api/v1/applications";
            var k="https://pack-kiali.bad.example/kiali/console";
            var l="https://pack-linkerd.bad.example/linkerd/routes";
            var i="https://pack-ing.bad.example/traefik/dashboard";
            var h="https://pack-harbor.bad.example/harbor/projects";
            {"cluster_url":"https://pack-json.bad.example/k8s"}
            <iframe src="https://pack-iframe.bad.example/kubernetes/"></iframe>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-k8s.bad.example",
            "pack-argo.bad.example",
            "pack-kiali.bad.example",
            "pack-linkerd.bad.example",
            "pack-ing.bad.example",
            "pack-harbor.bad.example",
            "pack-json.bad.example",
            "pack-iframe.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

    
    #[test]
    fn message_queue_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/message-queue-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load message-queue pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <a href="https://pack-rmq.bad.example/rabbitmq/#/queues">rmq</a>
            var k="https://pack-kafka.bad.example/kafka-ui/clusters";
            var n="https://pack-nats.bad.example/varz";
            var p="https://pack-pulsar.bad.example/pulsar-manager/";
            var e="https://pack-emqx.bad.example/emqx/dashboard";
            var a="https://pack-amq.bad.example/admin/queues.jsp";
            {"broker_url":"https://pack-json.bad.example/mq"}
            <iframe src="https://pack-iframe.bad.example/flower/"></iframe>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-rmq.bad.example",
            "pack-kafka.bad.example",
            "pack-nats.bad.example",
            "pack-pulsar.bad.example",
            "pack-emqx.bad.example",
            "pack-amq.bad.example",
            "pack-json.bad.example",
            "pack-iframe.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }


    #[test]
    fn secrets_manager_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/secrets-manager-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load secrets-manager pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <a href="https://pack-vault.bad.example/ui/vault/secrets">vault</a>
            var o="https://pack-bao.bad.example/openbao/ui";
            var i="https://pack-inf.bad.example/dashboard/secrets";
            var d="https://pack-dop.bad.example/doppler/workplace/x/projects";
            var a="https://pack-aws.bad.example/secretsmanager/home";
            var k="https://pack-kv.bad.example/keyvault/secrets/app";
            {"vault_addr":"https://pack-json.bad.example/vault"}
            <iframe src="https://pack-iframe.bad.example/ui/vault/"></iframe>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-vault.bad.example",
            "pack-bao.bad.example",
            "pack-inf.bad.example",
            "pack-dop.bad.example",
            "pack-aws.bad.example",
            "pack-kv.bad.example",
            "pack-json.bad.example",
            "pack-iframe.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }


    #[test]
    fn db_admin_sinks_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/db-admin-sinks.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load db-admin pack");
        assert!(pack.rule_count() >= 6);
        let html = r#"
            <a href="https://pack-pma.bad.example/phpmyadmin/index.php">pma</a>
            var a="https://pack-adminer.bad.example/adminer.php";
            var p="https://pack-pg.bad.example/pgadmin/browser/";
            var m="https://pack-mongo.bad.example/mongo-express/";
            var r="https://pack-redis.bad.example/redisinsight/";
            var c="https://pack-cb.bad.example/cloudbeaver/";
            {"db_url":"https://pack-json.bad.example/db"}
            <iframe src="https://pack-iframe.bad.example/phpmyadmin/"></iframe>
        "#;
        let mut links = Vec::new();
        pack.apply(html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-pma.bad.example",
            "pack-adminer.bad.example",
            "pack-pg.bad.example",
            "pack-mongo.bad.example",
            "pack-redis.bad.example",
            "pack-cb.bad.example",
            "pack-json.bad.example",
            "pack-iframe.bad.example",
        ] {
            assert!(joined.contains(host), "missing {host} in {joined}");
        }
    }

#[test]
    fn multi_stack_ir_peels_pack_recovers_hosts() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/multi-stack-ir-peels.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("load multi-stack pack");
        assert!(pack.rule_count() >= 12, "expected multi-stack peels");
        let html = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("examples/fixtures/static/pack-multistack-ir.html"),
        )
        .expect("fixture");
        let mut links = Vec::new();
        pack.apply(&html, "https://www.example.com/", &mut links);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
            .join("\n");
        for host in [
            "pack-loc.bad.example",
            "pack-open.bad.example",
            "pack-feed.bad.example",
            "pack-tele.bad.example",
            "pack-filter.bad.example",
            "pack-enqueue.bad.example",
            "pack-guzzle.bad.example",
            "pack-shd.bad.example",
            "pack-curlarr.bad.example",
            "pack-runtime.bad.example",
            "pack-proc.bad.example",
            "pack-jsoup.bad.example",
            "pack-restassured.bad.example",
            "pack-createhttp.bad.example",
            "pack-baseaddr.bad.example",
            "pack-winhttp.bad.example",
        ] {
            assert!(
                joined.contains(host),
                "multi-stack pack missing {host} in {joined}"
            );
        }
        assert!(links.iter().all(|l| l.source_tag == "pack-rule"));
    }

    #[test]
    fn multi_stack_pack_patterns_compile() {
        let pack_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/extract-packs/multi-stack-ir-peels.json");
        let pack = CompiledExtractPack::load_path(&pack_path).expect("all rules must compile");
        assert!(!pack.id.is_empty());
        assert!(pack.rule_count() > 0);
    }

    #[test]
    fn resolve_extract_pack_path_finds_multi_stack_from_manifest_rel() {
        let rel = RECOMMENDED_MULTI_STACK_PACK;
        let abs = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
        assert!(abs.is_file(), "fixture pack missing: {}", abs.display());
        // Absolute path must resolve.
        let got = resolve_extract_pack_path(abs.to_str().expect("utf8 path"))
            .expect("absolute multi-stack pack");
        assert_eq!(got, abs);
        // Relative from manifest dir (simulates running under repo root).
        let prev = std::env::current_dir().ok();
        let _ = std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"));
        let got_rel =
            resolve_extract_pack_path(rel).expect("relative multi-stack pack from repo root");
        assert!(got_rel.is_file());
        assert_eq!(
            got_rel.file_name(),
            Some(std::ffi::OsStr::new("multi-stack-ir-peels.json"))
        );
        if let Some(p) = prev {
            let _ = std::env::set_current_dir(p);
        }
    }
}
