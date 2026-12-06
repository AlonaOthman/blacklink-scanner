//! Multi-stack IR depth peels — depth2 band C subsegment (#2139).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_c` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// Java Dubbo/RocketMQ/Pulsar/ActiveMQ/Kafka SR/gRPC/Rabbit + PHP AMQP - budgeted #200.
pub(in super::super::super) fn peel_php_java_js_depth_200_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("dubbo://")
            || low.contains("pulsar://")
            || low.contains("pulsar+ssl://")
            || low.contains("amqp://")
            || low.contains("amqps://")
            || low.contains("tcp://")
            || low.contains("ssl://")
            || low.contains("dns://");
        has_scheme
            && (low.contains("dubbo://")
                || low.contains("referenceconfig")
                || low.contains("dubbobootstrap")
                || low.contains("serviceconfig")
                || low.contains("defaultmqproducer")
                || low.contains("defaultmqpushconsumer")
                || low.contains("setnamesrvaddr")
                || low.contains("pulsarclient")
                || low.contains("activemqconnectionfactory")
                || low.contains("brokerurl")
                || low.contains("schema.registry.url")
                || low.contains("schemaregistryclient")
                || low.contains("managedchannelbuilder")
                || low.contains("amqpstreamconnection")
                || low.contains("amqpsslconnection")
                || low.contains("cachingconnectionfactory")
                || low.contains("rabbittemplate"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_DUBBO_URL,
        &*re_cache::JAVA_ROCKETMQ_NS,
        &*re_cache::JAVA_PULSAR_CLIENT,
        &*re_cache::JAVA_ACTIVEMQ_BROKER,
        &*re_cache::JAVA_KAFKA_SCHEMA_REGISTRY,
        &*re_cache::JAVA_GRPC_CHANNEL,
        &*re_cache::PHP_AMQP_STOMP,
        &*re_cache::JAVA_RABBIT_TEMPLATE,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("dubbo://")
                        || u.starts_with("pulsar://")
                        || u.starts_with("pulsar+ssl://")
                        || u.starts_with("amqp://")
                        || u.starts_with("amqps://")
                        || u.starts_with("tcp://")
                        || u.starts_with("ssl://")
                        || u.starts_with("nio://")
                        || u.starts_with("failover:")
                        || u.starts_with("dns://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Java Seata/Sentinel/SkyWalking/Zipkin/Jaeger/OTel/Pinpoint + PHP Elastic APM - budgeted #201.
pub(in super::super::super) fn peel_php_java_js_depth_201_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("seata")
                || low.contains("globaltransactionscanner")
                || low.contains("sentinel")
                || low.contains("csp.sentinel")
                || low.contains("skywalking")
                || low.contains("collector.backend_service")
                || low.contains("zipkin")
                || low.contains("jaeger")
                || low.contains("jaeger_endpoint")
                || low.contains("otlphttpspanexporter")
                || low.contains("otlpgrpcspanexporter")
                || low.contains("otel_exporter_otlp_endpoint")
                || low.contains("otlp.endpoint")
                || low.contains("pinpoint")
                || low.contains("profiler.collector")
                || low.contains("elasticapm")
                || low.contains("elastic_apm")
                || low.contains("elastic_apm_server_url"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SEATA_SERVER,
        &*re_cache::JAVA_SENTINEL_DASHBOARD,
        &*re_cache::JAVA_SKYWALKING_OAP,
        &*re_cache::JAVA_ZIPKIN_ENDPOINT,
        &*re_cache::JAVA_JAEGER_ENDPOINT,
        &*re_cache::JAVA_OTEL_ENDPOINT,
        &*re_cache::JAVA_PINPOINT_COLLECTOR,
        &*re_cache::PHP_ELASTIC_APM,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Java XXL-JOB/ElasticJob/PowerJob/ShardingSphere/Canal/DataX/Flink + PHP crontab - budgeted #202.
pub(in super::super::super) fn peel_php_java_js_depth_202_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("zookeeper://")
            || low.contains("jdbc:");
        has_scheme
            && (low.contains("xxl.job")
                || low.contains("xxljob")
                || low.contains("elasticjob")
                || low.contains("zookeeperregistrycenter")
                || low.contains("powerjob")
                || low.contains("shardingsphere")
                || low.contains("mode.repository")
                || low.contains("canalconnector")
                || low.contains("canalconnectors")
                || low.contains("datax")
                || low.contains("jobcontainer")
                || low.contains("rest.address")
                || low.contains("jobmanager.rpc")
                || low.contains("restclusterclient")
                || low.contains("crontab")
                || low.contains("cronexpression"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_XXL_JOB_ADMIN,
        &*re_cache::JAVA_ELASTIC_JOB,
        &*re_cache::JAVA_POWERJOB_SERVER,
        &*re_cache::JAVA_SHARDINGSPHERE,
        &*re_cache::JAVA_CANAL_CONNECTOR,
        &*re_cache::JAVA_DATAX_JOB,
        &*re_cache::JAVA_FLINK_JOBMANAGER,
        &*re_cache::PHP_CRONTAB_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("zookeeper://")
                        || u.starts_with("jdbc:")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Java Hutool/Forest/EasyExcel/POI/Resty + PHP Swoole/Workerman/Guzzle Pool - budgeted #203.
pub(in super::super::super) fn peel_php_java_js_depth_203_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("httputil.")
                || low.contains("httprequest.get")
                || low.contains("httprequest.post")
                || low.contains("httprequest.put")
                || low.contains("httprequest.delete")
                || low.contains("forest.get")
                || low.contains("forest.post")
                || low.contains("@get(")
                || low.contains("@post(")
                || low.contains("easyexcel.")
                || low.contains("workbookfactory.create")
                || low.contains("swoole\\coroutine\\http\\client")
                || low.contains("co\\http\\client")
                || low.contains("workerman\\http\\client")
                || low.contains("resty.get")
                || low.contains("resty.post")
                || low.contains("guzzlehttp\\pool")
                || low.contains("pool::batch")
                || low.contains("eachpromise"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_HUTOOL_HTTP,
        &*re_cache::JAVA_FOREST_HTTP,
        &*re_cache::JAVA_EASYEXCEL_URL,
        &*re_cache::JAVA_POI_WORKBOOK_URL,
        &*re_cache::PHP_SWOOLE_HTTP_CLIENT,
        &*re_cache::PHP_WORKORMAN_HTTP,
        &*re_cache::JAVA_RESTY_HTTP,
        &*re_cache::PHP_GUZZLE_POOL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Java JustAuth/Sa-Token/Redisson/WxJava/Alipay/Druid + PHP EasyWeChat/Socialite - budgeted #204.
pub(in super::super::super) fn peel_php_java_js_depth_204_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("redis://")
            || low.contains("rediss://");
        has_scheme
            && (low.contains("justauth")
                || low.contains("authrequest")
                || low.contains("authconfig")
                || low.contains("sa-token.sso")
                || low.contains("redisson")
                || low.contains("singleserverconfig")
                || low.contains("usesingleserver")
                || low.contains(".setaddress(")
                || low.contains("wxmpservice")
                || low.contains("wxmaservice")
                || low.contains("wxpayservice")
                || low.contains("api.weixin.qq.com")
                || low.contains("alipayclient")
                || low.contains("defaultalipayclient")
                || low.contains("gatewayurl")
                || low.contains("easywechat")
                || low.contains("officialaccount")
                || low.contains("druiddatasource")
                || low.contains("statviewservlet")
                || low.contains("socialite")
                || low.contains("socialitemanager"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_JUSTAUTH_URL,
        &*re_cache::JAVA_SATOKEN_SSO,
        &*re_cache::JAVA_REDISSON_ADDR,
        &*re_cache::JAVA_WXJAVA_MP,
        &*re_cache::JAVA_ALIPAY_GATEWAY,
        &*re_cache::PHP_EASYWECHAT,
        &*re_cache::JAVA_DRUID_STAT,
        &*re_cache::PHP_SOCIALITE,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("redis://")
                        || u.starts_with("rediss://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Java Knife4j/Actuator/SMS/DingTalk/Feishu/WeCom + PHP EasySms - budgeted #205.
pub(in super::super::super) fn peel_php_java_js_depth_205_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("knife4j")
                || low.contains("springdoc")
                || low.contains("swagger-ui")
                || low.contains("groupedopenapi")
                || low.contains("springbootadmin")
                || low.contains("spring.boot.admin")
                || low.contains("management.endpoints")
                || low.contains("defaultacsclient")
                || low.contains("dysmsapi")
                || low.contains("iacsclient")
                || low.contains("smsclient")
                || low.contains("tencentcloudapi")
                || low.contains("easysms")
                || low.contains("overtrue\\easysms")
                || low.contains("dingtalk")
                || low.contains("oapi.dingtalk.com")
                || low.contains("feishu")
                || low.contains("larksuite")
                || low.contains("open.feishu.cn")
                || low.contains("qyapi.weixin.qq.com")
                || low.contains("wxcpservice")
                || low.contains("wecom"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_KNIFE4J_SWAGGER,
        &*re_cache::JAVA_ACTUATOR_ADMIN,
        &*re_cache::JAVA_ALIYUN_SMS,
        &*re_cache::JAVA_TENCENT_SMS,
        &*re_cache::PHP_EASY_SMS,
        &*re_cache::JAVA_DINGTALK_WEBHOOK,
        &*re_cache::JAVA_FEISHU_WEBHOOK,
        &*re_cache::JAVA_WECOM_WEBHOOK,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Java JimuReport/MagicAPI/Jeecg/JPush/OnlyOffice/Flowable + PHP Yansongda/CRMEB - budgeted #206.
pub(in super::super::super) fn peel_php_java_js_depth_206_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("jimureport")
                || low.contains("jmreport")
                || low.contains("ureport")
                || low.contains("magic-api")
                || low.contains("magicapi")
                || low.contains("magicconfiguration")
                || low.contains("jeecg")
                || low.contains("domainurl")
                || low.contains("window._config")
                || low.contains("jpush")
                || low.contains("getui")
                || low.contains("umeng")
                || low.contains("api.jpush.cn")
                || low.contains("onlyoffice")
                || low.contains("documentserver")
                || low.contains("collabora")
                || low.contains("wopisrc")
                || low.contains("yansongda")
                || low.contains("pay::config")
                || low.contains("notify_url")
                || low.contains("flowable")
                || low.contains("camunda")
                || low.contains("processengine")
                || low.contains("crmeb")
                || low.contains("shopxo")
                || low.contains("vue_app_base_api")
                || low.contains("vue_app_api_base_url"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_JIMUREPORT_URL,
        &*re_cache::JAVA_MAGIC_API_URL,
        &*re_cache::JAVA_JEECG_DOMAIN,
        &*re_cache::JAVA_JPUSH_PUSH,
        &*re_cache::JAVA_ONLYOFFICE_DS,
        &*re_cache::PHP_YANSONGDA_PAY,
        &*re_cache::JAVA_FLOWABLE_REST,
        &*re_cache::PHP_CRMEB_API,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP FastAdmin/CodeIgniter/Phalcon + Java SOFA/RSocket + Hasura/Supabase/Firebase - budgeted #207.
pub(in super::super::super) fn peel_php_java_js_depth_207_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("fastadmin")
                || low.contains("__cdn__")
                || low.contains("cdnurl")
                || low.contains("codeigniter")
                || low.contains("ci_controller")
                || low.contains("phalcon\\http")
                || low.contains("phalcon\\mvc")
                || low.contains("sofarpc")
                || low.contains("sofaboot")
                || low.contains("boltclient")
                || low.contains("sofa.rpc")
                || low.contains("rsocket")
                || low.contains("rsocketrequester")
                || low.contains("spring.rsocket")
                || low.contains("hasura")
                || low.contains("graphql_endpoint")
                || low.contains("/v1/graphql")
                || low.contains("supabase")
                || low.contains("createclient")
                || low.contains("firebase")
                || low.contains("databaseurl")
                || low.contains("initializeapp"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_FASTADMIN_URL,
        &*re_cache::PHP_CODEIGNITER_CURL,
        &*re_cache::PHP_PHALCON_HTTP,
        &*re_cache::JAVA_SOFA_RPC,
        &*re_cache::JAVA_RSOCKET_SETUP,
        &*re_cache::JAVA_HASURA_GRAPHQL,
        &*re_cache::JS_SUPABASE_URL,
        &*re_cache::JS_FIREBASE_DB,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP Dcat/Filament/UEditor/KindEditor + Java Micronaut/Quarkus/KKFileView/Jersey - budgeted #208.
pub(in super::super::super) fn peel_php_java_js_depth_208_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("dcat")
                || low.contains("dcat-admin")
                || low.contains("admin_asset")
                || low.contains("filament")
                || low.contains("ueditor")
                || low.contains("serverurl")
                || low.contains("imageurlprefix")
                || low.contains("kindeditor")
                || low.contains("uploadjson")
                || low.contains("filemanagerjson")
                || low.contains("micronaut")
                || low.contains("@client")
                || low.contains("quarkus")
                || low.contains("registerrestclient")
                || low.contains("restclientbuilder")
                || low.contains("kkfileview")
                || low.contains("file-online-preview")
                || low.contains("filepreview")
                || low.contains("jerseyclient")
                || low.contains("clientbuilder")
                || low.contains("javax.ws.rs.client")
                || low.contains("jakarta.ws.rs.client"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_DCAT_ADMIN,
        &*re_cache::PHP_FILAMENT_URL,
        &*re_cache::PHP_UEDITOR_URL,
        &*re_cache::PHP_KINDEDITOR_URL,
        &*re_cache::JAVA_MICRONAUT_HTTP,
        &*re_cache::JAVA_QUARKUS_REST,
        &*re_cache::JAVA_KKFILEVIEW,
        &*re_cache::JAVA_JERSEY_CLIENT,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP CKEditor/TinyMCE + Java Helidon/Dropwizard/CXF/FastDFS + Sentry/Stripe - budgeted #209.
pub(in super::super::super) fn peel_php_java_js_depth_209_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("ckeditor")
                || low.contains("filebrowserimageuploadurl")
                || low.contains("filebrowserbrowseurl")
                || low.contains("tinymce")
                || low.contains("images_upload_url")
                || low.contains("helidon")
                || low.contains("io.helidon")
                || low.contains("dropwizard")
                || low.contains("io.dropwizard")
                || low.contains("jerseyclientbuilder")
                || low.contains("apachecxf")
                || low.contains("jaxwsproxyfactorybean")
                || low.contains("fastdfs")
                || low.contains("seaweedfs")
                || low.contains("trackerclient")
                || low.contains("fdfsclient")
                || low.contains("sentry.init")
                || low.contains("sentry_dsn")
                || low.contains("@sentry")
                || low.contains("loadstripe")
                || low.contains("stripe(")
                || low.contains("paypal.buttons")
                || low.contains("paypalscriptprovider")
                || low.contains("js.stripe.com")
                || low.contains("www.paypal.com"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_CKEDITOR_URL,
        &*re_cache::PHP_TINYMCE_URL,
        &*re_cache::JAVA_HELIDON_WEBCLIENT,
        &*re_cache::JAVA_DROPWIZARD_CLIENT,
        &*re_cache::JAVA_CXF_CLIENT,
        &*re_cache::JAVA_FASTDFS_URL,
        &*re_cache::JS_SENTRY_DSN,
        &*re_cache::JS_STRIPE_PAYPAL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Meilisearch/Keycloak/APISIX/Prometheus/RabbitMQ + Socket.IO/Map/Matomo - budgeted #210.
pub(in super::super::super) fn peel_php_java_js_depth_210_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("amqp://")
            || low.contains("amqps://");
        has_scheme
            && (low.contains("meilisearch")
                || low.contains("typesense")
                || low.contains("algolia")
                || low.contains("meili_host")
                || low.contains("keycloak")
                || low.contains("casdoor")
                || low.contains("authing")
                || low.contains("auth-server-url")
                || low.contains("issuer-uri")
                || low.contains("apisix")
                || low.contains("traefik")
                || low.contains("kong.admin")
                || low.contains("kongadmin")
                || low.contains("prometheus")
                || low.contains("grafana")
                || low.contains("alertmanager")
                || low.contains("rabbitmq")
                || low.contains("spring.rabbitmq")
                || low.contains("cachingconnectionfactory")
                || low.contains("socket.io")
                || low.contains("sockjs")
                || low.contains("socket_url")
                || low.contains("bmap")
                || low.contains("amap")
                || low.contains("qq.maps")
                || low.contains("api.map.baidu.com")
                || low.contains("webapi.amap.com")
                || low.contains("matomo")
                || low.contains("_hmt")
                || low.contains("hm.baidu.com")
                || low.contains("umami")
                || low.contains("plausible"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_MEILISEARCH_URL,
        &*re_cache::JAVA_KEYCLOAK_URL,
        &*re_cache::JAVA_APISIX_GATEWAY,
        &*re_cache::JAVA_PROMETHEUS_GRAFANA,
        &*re_cache::JAVA_RABBITMQ_URL,
        &*re_cache::JS_SOCKETIO_URL,
        &*re_cache::JS_MAP_SDK_URL,
        &*re_cache::JS_MATOMO_ANALYTICS,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("amqp://")
                        || u.starts_with("amqps://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Jenkins/Harbor/Vault/Twilio/OpenAI + Symfony/Hibernate/GA - budgeted #211.
pub(in super::super::super) fn peel_php_java_js_depth_211_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("jdbc:");
        has_scheme
            && (low.contains("jenkins")
                || low.contains("gitlab")
                || low.contains("jenkins_url")
                || low.contains("ci_server_url")
                || low.contains("harbor")
                || low.contains("nexus")
                || low.contains("artifactory")
                || low.contains("vault")
                || low.contains("vault_addr")
                || low.contains("spring.cloud.vault")
                || low.contains("twilio")
                || low.contains("sendgrid")
                || low.contains("mailgun")
                || low.contains("postmark")
                || low.contains("openai")
                || low.contains("ollama")
                || low.contains("dify")
                || low.contains("openai_base_url")
                || low.contains("symfony\\component\\httpclient")
                || low.contains("httpclient::create")
                || low.contains("hibernate.connection.url")
                || low.contains("spring.datasource.url")
                || low.contains("javax.persistence")
                || low.contains("jakarta.persistence")
                || low.contains("gtag(")
                || low.contains("googletagmanager")
                || low.contains("google-analytics")
                || low.contains("_hmt.push"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_JENKINS_URL,
        &*re_cache::JAVA_HARBOR_NEXUS,
        &*re_cache::JAVA_VAULT_URL,
        &*re_cache::JAVA_TWILIO_SENDGRID,
        &*re_cache::JAVA_OPENAI_OLLAMA,
        &*re_cache::PHP_SYMFONY_HTTP,
        &*re_cache::JAVA_HIBERNATE_JDBC,
        &*re_cache::JS_GA_GTM,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://") || u.starts_with("https://") || u.starts_with("jdbc:")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// RuoYi/Shiro/OpenSearch/Doris/EMQX/VectorDB + Strapi/Appsmith - budgeted #212.
pub(in super::super::super) fn peel_php_java_js_depth_212_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("ws://")
            || low.contains("wss://")
            || low.contains("mqtt://")
            || low.contains("mqtts://");
        has_scheme
            && (low.contains("ruoyi")
                || low.contains("vue_app_base_api")
                || low.contains("shirofilterfactorybean")
                || low.contains("pac4j")
                || low.contains("casclient")
                || low.contains("callbackurl")
                || low.contains("loginurl")
                || low.contains("opensearch")
                || low.contains("resthighlevelclient")
                || low.contains("elasticsearchclient")
                || low.contains("doris")
                || low.contains("starrocks")
                || low.contains("streamload")
                || low.contains("emqx")
                || low.contains("hivemq")
                || low.contains("mosquitto")
                || low.contains("mqttclient")
                || low.contains("mqtt.broker")
                || low.contains("milvus")
                || low.contains("weaviate")
                || low.contains("qdrant")
                || low.contains("pinecone")
                || low.contains("chroma")
                || low.contains("strapi")
                || low.contains("directus")
                || low.contains("strapi_url")
                || low.contains("directus_url")
                || low.contains("appsmith")
                || low.contains("retool")
                || low.contains("tooljet"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_RUOYI_URL,
        &*re_cache::JAVA_SHIRO_PAC4J,
        &*re_cache::JAVA_OPENSEARCH_URL,
        &*re_cache::JAVA_DORIS_STARROCKS,
        &*re_cache::JAVA_MQTT_EMQX,
        &*re_cache::JAVA_VECTOR_DB,
        &*re_cache::PHP_STRAPI_DIRECTUS,
        &*re_cache::JAVA_APPSMITH_RETOOL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("ws://")
                        || u.starts_with("wss://")
                        || u.starts_with("mqtt://")
                        || u.starts_with("mqtts://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Portainer/Sonar/WeChatPay/TDengine/frp + Ghost/Hazelcast/Langfuse - budgeted #213.
pub(in super::super::super) fn peel_php_java_js_depth_213_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("portainer")
                || low.contains("rancher")
                || low.contains("kubesphere")
                || low.contains("sonarqube")
                || low.contains("sonar.host.url")
                || low.contains("sonar_host_url")
                || low.contains("trivy")
                || low.contains("wxpay")
                || low.contains("wechatpay")
                || low.contains("unionpay")
                || low.contains("payjs")
                || low.contains("api.mch.weixin.qq.com")
                || low.contains("tdengine")
                || low.contains("iotdb")
                || low.contains("timescaledb")
                || low.contains("frps")
                || low.contains("frpc")
                || low.contains("frp")
                || low.contains("nps")
                || low.contains("gost")
                || low.contains("ghost")
                || low.contains("hexo")
                || low.contains("hugo")
                || low.contains("vitepress")
                || low.contains("hazelcast")
                || low.contains("ignite")
                || low.contains("langfuse")
                || low.contains("litellm")
                || low.contains("vllm")
                || low.contains("localai"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PORTAINER_RANCHER,
        &*re_cache::JAVA_SONARQUBE_URL,
        &*re_cache::JAVA_WECHATPAY_UNION,
        &*re_cache::JAVA_TDENGINE_IOTDB,
        &*re_cache::JAVA_FRP_NPS,
        &*re_cache::PHP_GHOST_HEXO,
        &*re_cache::JAVA_HAZELCAST_IGNITE,
        &*re_cache::JS_LANGFUSE_LITELLM,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// SnailJob/MyBatisPlus/Dolphin/DataEase/MaxKey/Upyun + Contentful/NocoBase - budgeted #214.
pub(in super::super::super) fn peel_php_java_js_depth_214_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("jdbc:");
        has_scheme
            && (low.contains("snailjob")
                || low.contains("snail-job")
                || low.contains("quartz")
                || low.contains("schedulerfactorybean")
                || low.contains("jobdetail")
                || low.contains("mybatisplus")
                || low.contains("mybatis-plus")
                || low.contains("dynamicdatasource")
                || low.contains("dynamic-datasource")
                || low.contains("dolphinscheduler")
                || low.contains("airflow")
                || low.contains("seatunnel")
                || low.contains("dataease")
                || low.contains("metabase")
                || low.contains("superset")
                || low.contains("finereport")
                || low.contains("maxkey")
                || low.contains("authentik")
                || low.contains("logto")
                || low.contains("zitadel")
                || low.contains("authelia")
                || low.contains("upyun")
                || low.contains("bcebos")
                || low.contains("qingstor")
                || low.contains("baidubos")
                || low.contains("contentful")
                || low.contains("sanity")
                || low.contains("nocobase")
                || low.contains("api_base_url")
                || low.contains("nocobase_url"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SNAILJOB_QUARTZ,
        &*re_cache::JAVA_MYBATISPLUS_DYNAMIC,
        &*re_cache::JAVA_DOLPHIN_AIRFLOW,
        &*re_cache::JAVA_DATAEASE_METABASE,
        &*re_cache::JAVA_MAXKEY_AUTHENTIK,
        &*re_cache::JAVA_UPYUN_BOS,
        &*re_cache::JS_CONTENTFUL_SANITY,
        &*re_cache::JAVA_NOCOBASE_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://") || u.starts_with("https://") || u.starts_with("jdbc:")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Spark/NSQ/Tailscale/Jira/NewRelic/Arango + Outline/FeishuBitable - budgeted #215.
pub(in super::super::super) fn peel_php_java_js_depth_215_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("nats://");
        has_scheme
            && (low.contains("sparksession")
                || low.contains("iceberg")
                || low.contains("hudi")
                || low.contains("paimon")
                || low.contains("spark.sql")
                || low.contains("nsq")
                || low.contains("nsqd")
                || low.contains("nats")
                || low.contains("beanstalkd")
                || low.contains("gearman")
                || low.contains("wireguard")
                || low.contains("tailscale")
                || low.contains("controlurl")
                || low.contains("jira")
                || low.contains("confluence")
                || low.contains("youtrack")
                || low.contains("newrelic")
                || low.contains("appdynamics")
                || low.contains("arangodb")
                || low.contains("orientdb")
                || low.contains("janusgraph")
                || low.contains("outline")
                || low.contains("notion")
                || low.contains("bitable")
                || low.contains("kdocs.cn")
                || low.contains("docs.dingtalk")
                || low.contains("wps.cn"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SPARK_ICEBERG,
        &*re_cache::JAVA_NSQ_NATS,
        &*re_cache::JAVA_WIREGUARD_TAILSCALE,
        &*re_cache::JAVA_JIRA_CONFLUENCE,
        &*re_cache::JAVA_NEWRELIC_APPDYNAMICS,
        &*re_cache::JAVA_ARANGO_ORIENT,
        &*re_cache::PHP_OUTLINE_NOTION,
        &*re_cache::JAVA_FEISHU_BITABLE,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("nats://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Prefect/Redash/Ory/Clair/CoAP/R2 + Linear/Caffeine - budgeted #216.
pub(in super::super::super) fn peel_php_java_js_depth_216_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("coap://")
            || low.contains("coaps://");
        has_scheme
            && (low.contains("prefect")
                || low.contains("dagster")
                || low.contains("airbyte")
                || low.contains("redash")
                || low.contains("apachesuperset")
                || low.contains("superset")
                || low.contains("hydra")
                || low.contains("kratos")
                || low.contains("oathkeeper")
                || low.contains("ory.")
                || low.contains("clair")
                || low.contains("anchore")
                || low.contains("grype")
                || low.contains("coap")
                || low.contains("lwm2m")
                || low.contains("californium")
                || low.contains("wasabi")
                || low.contains("backblaze")
                || low.contains("r2.cloudflarestorage")
                || low.contains("linear")
                || low.contains("asana")
                || low.contains("clickup")
                || low.contains("caffeine")
                || low.contains("ehcache")
                || low.contains("cachemanager"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PREFET_DAGSTER,
        &*re_cache::JAVA_REDASH_SUPERSET,
        &*re_cache::JAVA_HYDRA_ORY,
        &*re_cache::JAVA_CLAIR_ANCHORE,
        &*re_cache::JAVA_COAP_LWM2M,
        &*re_cache::JAVA_R2_WASABI,
        &*re_cache::PHP_LINEAR_ASANA,
        &*re_cache::JAVA_CAFFEINE_EHCACHE,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("coap://")
                        || u.starts_with("coaps://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// FlinkCDC/jOOQ/OAuth2/OpenResty/Activiti + Yii/HikariCP/Plausible - budgeted #217.
pub(in super::super::super) fn peel_php_java_js_depth_217_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("jdbc:");
        has_scheme
            && (low.contains("flinkcdc")
                || low.contains("flink-cdc")
                || low.contains("mysqlsource")
                || low.contains("seatunnel")
                || low.contains("dslcontext")
                || low.contains("org.jooq")
                || low.contains("sqlsessionfactory")
                || low.contains("mybatis.mapper")
                || low.contains("authorizationserver")
                || low.contains("spring.security.oauth2")
                || low.contains("issuer-uri")
                || low.contains("openresty")
                || low.contains("caddy")
                || low.contains("reverse_proxy")
                || low.contains("proxy_pass")
                || low.contains("activiti")
                || low.contains("processengineconfiguration")
                || low.contains("yii\\httpclient")
                || low.contains("yii\\http")
                || low.contains("hikaridatasource")
                || low.contains("hikariconfig")
                || low.contains("jdbcurl")
                || low.contains("plausible")
                || low.contains("umami")
                || low.contains("data-website-id"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_FLINK_CDC,
        &*re_cache::JAVA_JOOQ_MYBATIS,
        &*re_cache::JAVA_SPRING_OAUTH2,
        &*re_cache::JAVA_OPENRESTY_CADDY,
        &*re_cache::JAVA_ACTIVITI_BPM,
        &*re_cache::PHP_YII_HTTP,
        &*re_cache::JAVA_HIKARICP_URL,
        &*re_cache::JS_PLAUSIBLE_UMAMI,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://") || u.starts_with("https://") || u.starts_with("jdbc:")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Pinecone/LangChain/NexusIQ/Gitea/Loki + WP/ShardingSphere/Hotjar - budgeted #218.
pub(in super::super::super) fn peel_php_java_js_depth_218_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("jdbc:");
        has_scheme
            && (low.contains("pinecone")
                || low.contains("chroma")
                || low.contains("chromadb")
                || low.contains("langchain")
                || low.contains("llamaindex")
                || low.contains("openaiembeddings")
                || low.contains("nexusiq")
                || low.contains("sonatype")
                || low.contains("iq.server")
                || low.contains("gitea")
                || low.contains("coding.net")
                || low.contains("cnb")
                || low.contains("grafana.loki")
                || low.contains("loki.url")
                || low.contains("tempo.url")
                || low.contains("wp-json")
                || low.contains("wp_home")
                || low.contains("wp_siteurl")
                || low.contains("shardingsphere")
                || low.contains("hotjar")
                || low.contains("mixpanel")
                || low.contains("amplitude")
                || low.contains("cdn.mxpnl")
                || low.contains("static.hotjar"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PINECONE_CHROMA,
        &*re_cache::JAVA_LANGCHAIN_URL,
        &*re_cache::JAVA_NEXUS_IQ,
        &*re_cache::JAVA_GITEA_CODING,
        &*re_cache::JAVA_LOKI_TEMPO,
        &*re_cache::PHP_WORDPRESS_REST,
        &*re_cache::JAVA_SHARDINGSPHERE_URL,
        &*re_cache::JS_HOTJAR_MIXPANEL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://") || u.starts_with("https://") || u.starts_with("jdbc:")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Pulsar/ClickHouse/Neo4j/Influx + ThinkPHP/XXL/Sentinel/Segment - budgeted #219.
pub(in super::super::super) fn peel_php_java_js_depth_219_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("jdbc:")
            || low.contains("bolt://")
            || low.contains("pulsar://");
        has_scheme
            && (low.contains("pulsarclient")
                || low.contains("pulsar.service")
                || low.contains("pulsaradmin")
                || low.contains("clickhouse")
                || low.contains("neo4j")
                || low.contains("graphdatabase")
                || low.contains("bolt://")
                || low.contains("influxdb")
                || low.contains("influx.url")
                || low.contains(r"think\view")
                || low.contains("view::fetch")
                || low.contains("template_url")
                || low.contains("xxljob")
                || low.contains("xxl.job.admin")
                || low.contains("sentinel.dashboard")
                || low.contains("csp.sentinel")
                || low.contains("analytics.load")
                || low.contains("cdn.segment.com")
                || low.contains("segment_write_key"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PULSAR_URL,
        &*re_cache::JAVA_CLICKHOUSE_HTTP,
        &*re_cache::JAVA_NEO4J_URL,
        &*re_cache::JAVA_INFLUX_URL,
        &*re_cache::PHP_THINKPHP_TEMPLATE,
        &*re_cache::JAVA_XXL_ADMIN,
        &*re_cache::JAVA_SENTINEL_DASHBOARD,
        &*re_cache::JS_SEGMENT_ANALYTICS,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("jdbc:")
                        || u.starts_with("bolt://")
                        || u.starts_with("pulsar://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}
