//! Depth #200–239 multi-stack regression (#2132).
//!
//! Split from monolithic `tests_stack.rs` for file-size / maintainability.
//! **No new peels / no new fixtures in this slice** — relocate only.

use super::super::*;
use std::path::PathBuf;

#[test]
fn multi_stack_depth_200_dubbo_mq_grpc_amqp_sw() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-200.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m200-java-dubbo.bad.example",
        "m200-java-dubbo-http.bad.example",
        "m200-java-rocketmq.bad.example",
        "m200-java-rocketmq-c.bad.example",
        "m200-java-pulsar.bad.example",
        "m200-java-pulsar-ssl.bad.example",
        "m200-java-activemq.bad.example",
        "m200-java-kafka-sr.bad.example",
        "m200-java-kafka-sr-prop.bad.example",
        "m200-java-grpc.bad.example",
        "m200-java-grpc-https.bad.example",
        "m200-php-amqp.bad.example",
        "m200-java-rabbit.bad.example",
        "m200-js-sw-register-tpl.bad.example",
        "m200-js-sw-register-self-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_201_seata_sentinel_apm_otel() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-201.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m201-java-seata.bad.example",
        "m201-java-seata-json.bad.example",
        "m201-java-sentinel.bad.example",
        "m201-java-skywalking.bad.example",
        "m201-java-zipkin.bad.example",
        "m201-java-zipkin-async.bad.example",
        "m201-java-jaeger.bad.example",
        "m201-java-otel.bad.example",
        "m201-java-otel-env.bad.example",
        "m201-java-pinpoint.bad.example",
        "m201-php-elastic-apm.bad.example",
        "m201-js-console-error-tpl.bad.example",
        "m201-js-reporterror-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_202_xxljob_elasticjob_flink_crontab() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-202.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m202-java-xxljob.bad.example",
        "m202-java-xxljob-json.bad.example",
        "m202-java-elasticjob.bad.example",
        "m202-java-powerjob.bad.example",
        "m202-java-shardingsphere.bad.example",
        "m202-java-canal.bad.example",
        "m202-java-datax.bad.example",
        "m202-java-flink.bad.example",
        "m202-java-flink-rest.bad.example",
        "m202-php-crontab.bad.example",
        "m202-php-crontab-wget.bad.example",
        "m202-js-queuemicrotask-tpl.bad.example",
        "m202-js-schedulemicrotask-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_203_hutool_forest_swoole_excel() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-203.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m203-java-hutool-get.bad.example",
        "m203-java-hutool-post.bad.example",
        "m203-java-hutool-dl.bad.example",
        "m203-java-hutool-req.bad.example",
        "m203-java-forest-get.bad.example",
        "m203-java-forest-anno.bad.example",
        "m203-java-easyexcel.bad.example",
        "m203-java-poi.bad.example",
        "m203-php-swoole.bad.example",
        "m203-php-workerman.bad.example",
        "m203-java-resty.bad.example",
        "m203-php-guzzle-pool.bad.example",
        "m203-js-idle-tpl.bad.example",
        "m203-js-raf-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_204_justauth_satoken_redisson_wechat() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-204.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m204-java-justauth.bad.example",
        "m204-java-satoken.bad.example",
        "m204-java-satoken-auth.bad.example",
        "m204-java-redisson.bad.example",
        "m204-java-wxjava.bad.example",
        "m204-java-alipay.bad.example",
        "m204-java-alipay-prop.bad.example",
        "m204-php-easywechat.bad.example",
        "m204-java-druid.bad.example",
        "m204-php-socialite.bad.example",
        "m204-js-cookie-tpl.bad.example",
        "m204-js-fetch-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_205_knife4j_sms_webhook_notify() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-205.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m205-java-knife4j.bad.example",
        "m205-java-springdoc.bad.example",
        "m205-java-sba.bad.example",
        "m205-java-aliyun-sms.bad.example",
        "m205-java-tencent-sms.bad.example",
        "m205-php-easysms.bad.example",
        "m205-java-dingtalk.bad.example",
        "m205-java-feishu.bad.example",
        "m205-java-wecom.bad.example",
        "m205-js-postmessage-tpl.bad.example",
        "m205-js-postmessage-obj-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_206_jimureport_magic_jeecg_push_pay() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-206.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m206-java-jimureport.bad.example",
        "m206-java-magicapi.bad.example",
        "m206-java-jeecg.bad.example",
        "m206-java-jpush.bad.example",
        "m206-java-onlyoffice.bad.example",
        "m206-php-yansongda.bad.example",
        "m206-java-flowable.bad.example",
        "m206-java-camunda.bad.example",
        "m206-php-crmeb.bad.example",
        "m206-js-location-href-tpl.bad.example",
        "m206-js-setattr-src-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_207_fastadmin_sofa_rsocket_baas() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-207.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m207-php-fastadmin.bad.example",
        "m207-php-codeigniter.bad.example",
        "m207-php-phalcon.bad.example",
        "m207-java-sofa.bad.example",
        "m207-java-rsocket.bad.example",
        "m207-java-hasura.bad.example",
        "m207-js-supabase.bad.example",
        "m207-js-firebase.bad.example",
        "m207-js-location-eq-tpl.bad.example",
        "m207-js-clients-openwindow-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_208_dcat_ueditor_micronaut_kkfileview() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-208.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m208-php-dcat.bad.example",
        "m208-php-filament.bad.example",
        "m208-php-ueditor.bad.example",
        "m208-php-ueditor-cdn.bad.example",
        "m208-php-kindeditor.bad.example",
        "m208-java-micronaut.bad.example",
        "m208-java-quarkus.bad.example",
        "m208-java-kkfileview.bad.example",
        "m208-java-jersey.bad.example",
        "m208-js-worker-tpl.bad.example",
        "m208-js-audio-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_209_ckeditor_helidon_fastdfs_sentry() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-209.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m209-php-ckeditor.bad.example",
        "m209-php-tinymce.bad.example",
        "m209-java-helidon.bad.example",
        "m209-java-dropwizard.bad.example",
        "m209-java-cxf.bad.example",
        "m209-java-fastdfs.bad.example",
        "m209-js-sentry.bad.example",
        "m209-js-stripe.bad.example",
        "m209-js-video-src-tpl.bad.example",
        "m209-js-srcdoc-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_210_search_auth_gateway_socket_map() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-210.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m210-java-meilisearch.bad.example",
        "m210-java-typesense.bad.example",
        "m210-java-keycloak.bad.example",
        "m210-java-casdoor.bad.example",
        "m210-java-apisix.bad.example",
        "m210-java-grafana.bad.example",
        "m210-java-prometheus.bad.example",
        "m210-java-rabbitmq.bad.example",
        "m210-js-socketio.bad.example",
        "m210-js-baidumap.bad.example",
        "m210-js-matomo.bad.example",
        "m210-js-share-url-tpl.bad.example",
        "m210-js-poster-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_211_jenkins_vault_openai_symfony() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-211.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m211-java-jenkins.bad.example",
        "m211-java-gitlab.bad.example",
        "m211-java-harbor.bad.example",
        "m211-java-nexus.bad.example",
        "m211-java-vault.bad.example",
        "m211-java-twilio.bad.example",
        "m211-java-sendgrid.bad.example",
        "m211-java-openai.bad.example",
        "m211-java-ollama.bad.example",
        "m211-php-symfony.bad.example",
        "m211-java-hibernate.bad.example",
        "m211-js-gtm.bad.example",
        "m211-js-posttask-tpl.bad.example",
        "m211-js-bgimage-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_212_ruoyi_shiro_opensearch_vector() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-212.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m212-java-ruoyi.bad.example",
        "m212-java-shiro.bad.example",
        "m212-java-pac4j.bad.example",
        "m212-java-opensearch.bad.example",
        "m212-java-doris.bad.example",
        "m212-java-starrocks.bad.example",
        "m212-java-emqx.bad.example",
        "m212-java-milvus.bad.example",
        "m212-php-strapi.bad.example",
        "m212-js-directus.bad.example",
        "m212-java-appsmith.bad.example",
        "m212-js-nav-navigate-tpl.bad.example",
        "m212-js-formaction-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_213_portainer_sonar_pay_frp_langfuse() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-213.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m213-java-portainer.bad.example",
        "m213-java-rancher.bad.example",
        "m213-java-sonarqube.bad.example",
        "m213-java-wechatpay.bad.example",
        "m213-java-tdengine.bad.example",
        "m213-java-frp.bad.example",
        "m213-java-nps.bad.example",
        "m213-php-ghost.bad.example",
        "m213-js-hexo.bad.example",
        "m213-java-hazelcast.bad.example",
        "m213-js-langfuse.bad.example",
        "m213-js-launchqueue-tpl.bad.example",
        "m213-js-baseuri-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_214_snailjob_dataease_maxkey_cms() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-214.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m214-java-snailjob.bad.example",
        "m214-java-quartz.bad.example",
        "m214-java-mybatisplus.bad.example",
        "m214-java-dolphin.bad.example",
        "m214-java-airflow.bad.example",
        "m214-java-dataease.bad.example",
        "m214-java-metabase.bad.example",
        "m214-java-maxkey.bad.example",
        "m214-java-authentik.bad.example",
        "m214-java-upyun.bad.example",
        "m214-js-contentful.bad.example",
        "m214-java-nocobase.bad.example",
        "m214-js-css-import.bad.example",
        "m214-js-imagebitmap-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_215_spark_nsq_jira_apm_wiki() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-215.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m215-java-spark.bad.example",
        "m215-java-nsq.bad.example",
        "m215-java-nats.bad.example",
        "m215-java-tailscale.bad.example",
        "m215-java-jira.bad.example",
        "m215-java-confluence.bad.example",
        "m215-java-newrelic.bad.example",
        "m215-java-arangodb.bad.example",
        "m215-php-outline.bad.example",
        "m215-java-bitable.bad.example",
        "m215-js-importmeta-glob-tpl.bad.example",
        "m215-js-reporting-obs-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_216_prefect_ory_clair_storage() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-216.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m216-java-prefect.bad.example",
        "m216-java-dagster.bad.example",
        "m216-java-redash.bad.example",
        "m216-java-hydra.bad.example",
        "m216-java-kratos.bad.example",
        "m216-java-clair.bad.example",
        "m216-java-coap.bad.example",
        "m216-java-wasabi.bad.example",
        "m216-js-linear.bad.example",
        "m216-java-ehcache.bad.example",
        "m216-js-dirpicker-tpl.bad.example",
        "m216-js-css-supports-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_217_flink_oauth2_openresty_yii() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-217.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m217-java-flinkcdc.bad.example",
        "m217-java-jooq.bad.example",
        "m217-java-oauth2.bad.example",
        "m217-java-openresty.bad.example",
        "m217-java-caddy.bad.example",
        "m217-java-activiti.bad.example",
        "m217-php-yii.bad.example",
        "m217-java-hikari.bad.example",
        "m217-js-plausible.bad.example",
        "m217-js-adopted-sheets-tpl.bad.example",
        "m217-js-cssstylesheet-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_218_vector_ai_git_obs_wp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-218.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m218-java-pinecone.bad.example",
        "m218-java-chroma.bad.example",
        "m218-java-langchain.bad.example",
        "m218-java-nexusiq.bad.example",
        "m218-java-gitea.bad.example",
        "m218-java-loki.bad.example",
        "m218-php-wordpress.bad.example",
        "m218-java-shardingsphere.bad.example",
        "m218-js-hotjar.bad.example",
        "m218-js-request-tpl.bad.example",
        "m218-js-url-parse-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_219_pulsar_graph_thinkphp_segment() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-219.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m219-java-pulsar.bad.example",
        "m219-java-clickhouse.bad.example",
        "m219-java-neo4j.bad.example",
        "m219-java-influx.bad.example",
        "m219-php-thinkphp.bad.example",
        "m219-java-xxljob.bad.example",
        "m219-java-sentinel.bad.example",
        "m219-js-segment.bad.example",
        "m219-js-structuredclone-tpl.bad.example",
        "m219-js-queuemicrotask-arrow-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_220_baota_pma_kafka_tidb_zabbix() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-220.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m220-java-baota.bad.example",
        "m220-java-1panel.bad.example",
        "m220-php-phpmyadmin.bad.example",
        "m220-php-adminer.bad.example",
        "m220-java-kafkaui.bad.example",
        "m220-java-akhq.bad.example",
        "m220-java-debezium.bad.example",
        "m220-java-tidb.bad.example",
        "m220-java-nebula.bad.example",
        "m220-java-juicefs.bad.example",
        "m220-java-zabbix.bad.example",
        "m220-js-response-tpl.bad.example",
        "m220-js-cookiestore-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_221_trino_dameng_paas_obs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-221.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m221-java-trino.bad.example",
        "m221-java-presto.bad.example",
        "m221-java-dameng.bad.example",
        "m221-java-kingbase.bad.example",
        "m221-java-cloudbeaver.bad.example",
        "m221-java-rocketmq-console.bad.example",
        "m221-java-victoriametrics.bad.example",
        "m221-java-longhorn.bad.example",
        "m221-java-coolify.bad.example",
        "m221-js-vercel.bad.example",
        "m221-js-scheduler-yield-tpl.bad.example",
        "m221-js-locks-request-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_222_redpanda_cni_profile_neon() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-222.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m222-java-redpanda.bad.example",
        "m222-java-cilium.bad.example",
        "m222-java-calico.bad.example",
        "m222-java-pyroscope.bad.example",
        "m222-java-glitchtip.bad.example",
        "m222-java-neon.bad.example",
        "m222-java-turso.bad.example",
        "m222-java-dgraph.bad.example",
        "m222-java-canal.bad.example",
        "m222-java-flinksql.bad.example",
        "m222-js-withresolvers-tpl.bad.example",
        "m222-js-storageaccess-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_223_typecho_nocodb_temporal_signoz() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-223.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m223-php-typecho.bad.example",
        "m223-php-dedecms.bad.example",
        "m223-java-nocodb.bad.example",
        "m223-java-baserow.bad.example",
        "m223-java-temporal.bad.example",
        "m223-java-openmetadata.bad.example",
        "m223-java-datahub.bad.example",
        "m223-java-signoz.bad.example",
        "m223-java-valkey.bad.example",
        "m223-java-n8n.bad.example",
        "m223-java-betterstack.bad.example",
        "m223-java-checkly.bad.example",
        "m223-js-viewtransition-tpl.bad.example",
        "m223-js-credstore-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_224_discuz_pocketbase_collab_render() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-224.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m224-php-discuz.bad.example",
        "m224-php-phpwind.bad.example",
        "m224-java-pocketbase.bad.example",
        "m224-java-appwrite.bad.example",
        "m224-java-vaultwarden.bad.example",
        "m224-java-paperless.bad.example",
        "m224-java-bookstack.bad.example",
        "m224-java-mattermost.bad.example",
        "m224-java-gotenberg.bad.example",
        "m224-php-listmonk.bad.example",
        "m224-java-discord.bad.example",
        "api.telegram.org",
        "m224-js-prerender-tpl.bad.example",
        "m224-js-cssreg-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_225_ecshop_flags_analytics_replay() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-225.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m225-php-ecshop.bad.example",
        "m225-php-opencart.bad.example",
        "m225-php-magento.bad.example",
        "m225-java-dokploy.bad.example",
        "m225-java-traefik.bad.example",
        "m225-java-unleash.bad.example",
        "m225-java-posthog.bad.example",
        "m225-java-sentryrelay.bad.example",
        "m225-java-umami.bad.example",
        "m225-java-openreplay.bad.example",
        "m225-js-perfobs-tpl.bad.example",
        "m225-js-elementtiming-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_226_joomla_shopware_rtc_erp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-226.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m226-php-joomla.bad.example",
        "m226-php-drupal.bad.example",
        "m226-java-shopware.bad.example",
        "m226-java-medusa.bad.example",
        "m226-java-formbricks.bad.example",
        "m226-java-jitsi.bad.example",
        "m226-java-livekit.bad.example",
        "m226-java-centrifugo.bad.example",
        "m226-java-chatwoot.bad.example",
        "m226-java-erpnext.bad.example",
        "m226-php-craft.bad.example",
        "m226-php-kirby.bad.example",
        "m226-js-traverseto-tpl.bad.example",
        "m226-js-csshighlights-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_227_typo3_payload_crm_cal() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-227.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m227-php-typo3.bad.example",
        "m227-php-contao.bad.example",
        "m227-php-woocommerce.bad.example",
        "m227-java-payload.bad.example",
        "m227-java-storyblok.bad.example",
        "m227-java-twenty.bad.example",
        "m227-java-plane.bad.example",
        "m227-java-calcom.bad.example",
        "m227-java-docuseal.bad.example",
        "m227-java-freshdesk.bad.example",
        "m227-js-fragment-tpl.bad.example",
        "m227-js-paintworklet-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_228_cn_oa_erp_crm_ci() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-228.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m228-java-weaver.bad.example",
        "m228-java-seeyon.bad.example",
        "m228-java-tongda.bad.example",
        "m228-java-landray.bad.example",
        "m228-java-yongyou.bad.example",
        "m228-java-kingdee.bad.example",
        "m228-java-finereport.bad.example",
        "m228-java-suitecrm.bad.example",
        "m228-java-woodpecker.bad.example",
        "m228-java-pagerduty.bad.example",
        "m228-js-importmeta-tpl.bad.example",
        "m228-js-layoutworklet-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_229_cn_net_cloud_k8s() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-229.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m229-java-fanwei.bad.example",
        "m229-java-ruijie.bad.example",
        "m229-java-sangfor.bad.example",
        "m229-java-h3c.bad.example",
        "m229-java-huaweicloud.bad.example",
        "m229-java-zstack.bad.example",
        "m229-java-rancher.bad.example",
        "m229-java-k3s.bad.example",
        "m229-js-timeline-tpl.bad.example",
        "m229-js-animworklet-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_230_cn_sec_edge_admin() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-230.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m230-java-qianxin.bad.example",
        "m230-java-nsfocus.bad.example",
        "m230-java-topsec.bad.example",
        "m230-java-hillstone.bad.example",
        "m230-java-nginxui.bad.example",
        "m230-java-caddy.bad.example",
        "m230-java-apisix.bad.example",
        "m230-java-traefikhub.bad.example",
        "m230-js-storageaccess-tpl.bad.example",
        "m230-js-trustedtypes-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_231_cn_sec_siem_intel_waf() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-231.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m231-java-dbapp.bad.example",
        "m231-java-venustech.bad.example",
        "m231-java-threatbook.bad.example",
        "m231-java-wazuh.bad.example",
        "m231-java-suricata.bad.example",
        "m231-java-misp.bad.example",
        "m231-java-opencti.bad.example",
        "m231-java-thehive.bad.example",
        "m231-java-safeline.bad.example",
        "m231-js-scriptsupports-tpl.bad.example",
        "m231-js-docappend-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_232_policy_supplychain_iac() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-232.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m232-java-falco.bad.example",
        "m232-java-kyverno.bad.example",
        "m232-java-opa.bad.example",
        "m232-java-opal.bad.example",
        "m232-java-cosign.bad.example",
        "m232-java-crossplane.bad.example",
        "m232-java-spacelift.bad.example",
        "m232-java-atlantis.bad.example",
        "m232-java-terragrunt.bad.example",
        "m232-js-docprepend-tpl.bad.example",
        "m232-js-elementbefore-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_233_git_delivery_gateway() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-233.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m233-java-forgejo.bad.example",
        "m233-java-flagger.bad.example",
        "m233-java-argorollouts.bad.example",
        "m233-java-keel.bad.example",
        "m233-java-contour.bad.example",
        "m233-java-emissary.bad.example",
        "m233-java-gloo.bad.example",
        "m233-java-waypoint.bad.example",
        "m233-js-elementafter-tpl.bad.example",
        "m233-js-replacechildren-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_234_serverless_edge_portal() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-234.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m234-java-tekton.bad.example",
        "m234-java-knative.bad.example",
        "m234-java-dapr.bad.example",
        "m234-java-keda.bad.example",
        "m234-java-certmanager.bad.example",
        "m234-java-externaldns.bad.example",
        "m234-java-crowdsec.bad.example",
        "m234-java-backstage.bad.example",
        "m234-js-sethtmlunsafe-tpl.bad.example",
        "m234-js-parsehtmlunsafe-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_235_ztna_remote_access() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-235.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m235-java-headscale.bad.example",
        "m235-java-netbird.bad.example",
        "m235-java-zerotier.bad.example",
        "m235-java-teleport.bad.example",
        "m235-java-boundary.bad.example",
        "m235-java-guacamole.bad.example",
        "m235-java-rustdesk.bad.example",
        "m235-java-firezone.bad.example",
        "m235-js-showpopover-tpl.bad.example",
        "m235-js-hidepopover-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_236_code_review_appsec() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-236.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m236-java-sourcegraph.bad.example",
        "m236-java-gerrit.bad.example",
        "m236-java-phabricator.bad.example",
        "m236-java-reviewboard.bad.example",
        "m236-java-defectdojo.bad.example",
        "m236-java-dependencytrack.bad.example",
        "m236-java-checkmarx.bad.example",
        "m236-java-opengrok.bad.example",
        "m236-js-movebefore-tpl.bad.example",
        "m236-js-requestsubmit-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_237_backup_hci_storage() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-237.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m237-java-velero.bad.example",
        "m237-java-kopia.bad.example",
        "m237-java-restic.bad.example",
        "m237-java-duplicati.bad.example",
        "m237-java-proxmox.bad.example",
        "m237-java-harvester.bad.example",
        "m237-java-openebs.bad.example",
        "m237-java-mayastor.bad.example",
        "m237-js-reportvalidity-tpl.bad.example",
        "m237-js-setcustomvalidity-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_238_mlops_feature_store() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-238.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m238-java-kubeflow.bad.example",
        "m238-java-mlflow.bad.example",
        "m238-java-seldon.bad.example",
        "m238-java-bentoml.bad.example",
        "m238-java-clearml.bad.example",
        "m238-java-labelstudio.bad.example",
        "m238-java-feast.bad.example",
        "m238-java-dvc.bad.example",
        "m238-js-checkvalidity-tpl.bad.example",
        "m238-js-scrollintoviewifneeded-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_239_analytics_notebook_orch() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-239.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m239-java-pinot.bad.example",
        "m239-java-questdb.bad.example",
        "m239-java-dolphindb.bad.example",
        "m239-java-hue.bad.example",
        "m239-java-zeppelin.bad.example",
        "m239-java-jupyterhub.bad.example",
        "m239-java-kestra.bad.example",
        "m239-java-mage.bad.example",
        "m239-js-showopenfilepicker-tpl.bad.example",
        "m239-js-showsavefilepicker-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}
