//! Multi-stack IR depth peels — depth2 band C subsegment (#2139).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_c` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// BaoTa/phpMyAdmin/KafkaUI/Debezium/TiDB/Nebula/JuiceFS/Zabbix - budgeted #220.
pub(in super::super::super) fn peel_php_java_js_depth_220_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("jdbc:");
        has_scheme
            && (low.contains("baota")
                || low.contains("bt-panel")
                || low.contains("bt.cn")
                || low.contains("1panel")
                || low.contains("aapanel")
                || low.contains("phpmyadmin")
                || low.contains("adminer")
                || low.contains("pma_absolute_uri")
                || low.contains("kafka-ui")
                || low.contains("kafkaui")
                || low.contains("akhq")
                || low.contains("kafdrop")
                || low.contains("cmak")
                || low.contains("debezium")
                || low.contains("maxwell")
                || low.contains("tidb")
                || low.contains("oceanbase")
                || low.contains("polardb")
                || low.contains("nebulagraph")
                || low.contains("nebula")
                || low.contains("hugegraph")
                || low.contains("juicefs")
                || low.contains("alluxio")
                || low.contains("cubefs")
                || low.contains("zabbix")
                || low.contains("nightingale")
                || low.contains("open-falcon")
                || low.contains("openfalcon"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_BAOTA_1PANEL,
        &*re_cache::PHP_PHPMYADMIN_ADMINER,
        &*re_cache::JAVA_KAFKA_UI_AKHQ,
        &*re_cache::JAVA_DEBEZIUM_MAXWELL,
        &*re_cache::JAVA_TIDB_OCEANBASE,
        &*re_cache::JAVA_NEBULA_HUGEGRAPH,
        &*re_cache::JAVA_JUICEFS_ALLUXIO,
        &*re_cache::JAVA_ZABBIX_NIGHTINGALE,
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

/// Trino/Dameng/CloudBeaver/RocketMQConsole/VictoriaMetrics/Longhorn/Coolify/Vercel - budgeted #221.
pub(in super::super::super) fn peel_php_java_js_depth_221_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme =
            low.contains("http://") || low.contains("https://") || low.contains("jdbc:");
        has_scheme
            && (low.contains("trino")
                || low.contains("presto")
                || low.contains("dameng")
                || low.contains("dm.jdbc")
                || low.contains("kingbase")
                || low.contains("gbase")
                || low.contains("gaussdb")
                || low.contains("cloudbeaver")
                || low.contains("dbeaver")
                || low.contains("rocketmqconsole")
                || low.contains("rocketmq-console")
                || low.contains("rocketmq.console")
                || low.contains("victoriametrics")
                || low.contains("thanos")
                || low.contains("mimir")
                || low.contains("longhorn")
                || low.contains("rook-ceph")
                || low.contains("rook")
                || low.contains("ceph")
                || low.contains("coolify")
                || low.contains("caprover")
                || low.contains("vercel")
                || low.contains("netlify")
                || low.contains("fly.io")
                || low.contains("railway"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_TRINO_PRESTO,
        &*re_cache::JAVA_DAMENG_KINGBASE,
        &*re_cache::JAVA_CLOUDBEAVER_DBEAVER,
        &*re_cache::JAVA_ROCKETMQ_CONSOLE,
        &*re_cache::JAVA_VICTORIAMETRICS_THANOS,
        &*re_cache::JAVA_LONGHORN_ROOK,
        &*re_cache::JAVA_COOLIFY_CAPROVER,
        &*re_cache::JS_VERCEL_NETLIFY,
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

/// Redpanda/Cilium/Pyroscope/GlitchTip/Neon/Dgraph/Canal/FlinkSQL - budgeted #222.
pub(in super::super::super) fn peel_php_java_js_depth_222_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("jdbc:")
            || low.contains("libsql://")
            || low.contains("mysql://");
        has_scheme
            && (low.contains("redpanda")
                || low.contains("cilium")
                || low.contains("calico")
                || low.contains("projectcalico")
                || low.contains("flannel")
                || low.contains("metallb")
                || low.contains("pyroscope")
                || low.contains("parca")
                || low.contains("glitchtip")
                || low.contains("sentry_url")
                || low.contains("sentry_frontend")
                || low.contains("neon.tech")
                || low.contains("turso")
                || low.contains("planetscale")
                || low.contains("database_url")
                || low.contains("dgraph")
                || low.contains("fauna")
                || low.contains("faunadb")
                || low.contains("canal")
                || low.contains("datax")
                || low.contains("maxwell")
                || low.contains("sqlgateway")
                || low.contains("flink.sql")
                || low.contains("sqlclient")
                || low.contains("flinksql"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_REDPANDA_CONSOLE,
        &*re_cache::JAVA_CILIUM_CALICO,
        &*re_cache::JAVA_PYROSCOPE_PARCA,
        &*re_cache::JAVA_GLITCHTIP_SENTRY,
        &*re_cache::JAVA_NEON_TURSO,
        &*re_cache::JAVA_DGRAPH_FAUNA,
        &*re_cache::JAVA_CANAL_DATAX,
        &*re_cache::JAVA_FLINK_SQL_GATEWAY,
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
                        || u.starts_with("libsql://")
                        || u.starts_with("mysql://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// Typecho/DedeCMS/NocoDB/Temporal/OpenMetadata/SigNoz/Valkey/n8n/BetterStack - budgeted #223.
pub(in super::super::super) fn peel_php_java_js_depth_223_urls(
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
            && (low.contains("typecho")
                || low.contains("dedecms")
                || low.contains("phpcms")
                || low.contains("empirecms")
                || low.contains("nocodb")
                || low.contains("baserow")
                || low.contains("temporal")
                || low.contains("cadence")
                || low.contains("openmetadata")
                || low.contains("datahub")
                || low.contains("signoz")
                || low.contains("uptrace")
                || low.contains("otel_exporter_otlp")
                || low.contains("valkey")
                || low.contains("dragonfly")
                || low.contains("keydb")
                || low.contains("redis_url")
                || low.contains("n8n")
                || low.contains("windmill")
                || low.contains("activepieces")
                || low.contains("betterstack")
                || low.contains("betteruptime")
                || low.contains("checkly"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_TYPECHO_DEDECMS,
        &*re_cache::JAVA_NOCODB_BASEROW,
        &*re_cache::JAVA_TEMPORAL_CADENCE,
        &*re_cache::JAVA_OPENMETADATA_DATAHUB,
        &*re_cache::JAVA_SIGNOZ_UPTRACE,
        &*re_cache::JAVA_VALKEY_DRAGONFLY,
        &*re_cache::JAVA_N8N_WINDMILL,
        &*re_cache::JAVA_BETTERSTACK_CHECKLY,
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

/// Discuz/PocketBase/Vaultwarden/Paperless/Mattermost/Gotenberg/Listmonk/Discord - budgeted #224.
pub(in super::super::super) fn peel_php_java_js_depth_224_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("discuz")
                || low.contains("phpwind")
                || low.contains("thinkcmf")
                || low.contains("pbootcms")
                || low.contains("eyoucms")
                || low.contains("pocketbase")
                || low.contains("appwrite")
                || low.contains("vaultwarden")
                || low.contains("passbolt")
                || low.contains("bitwarden")
                || low.contains("paperless")
                || low.contains("bookstack")
                || low.contains("wikijs")
                || low.contains("wiki.js")
                || low.contains("mattermost")
                || low.contains("zulip")
                || low.contains("rocket.chat")
                || low.contains("rocketchat")
                || low.contains("gotenberg")
                || low.contains("imgproxy")
                || low.contains("imagor")
                || low.contains("listmonk")
                || low.contains("mautic")
                || low.contains("discord")
                || low.contains("telegram")
                || low.contains("slack_webhook")
                || low.contains("hooks.slack.com"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_DISCUZ_PHPWIND,
        &*re_cache::JAVA_POCKETBASE_APPWRITE,
        &*re_cache::JAVA_VAULTWARDEN_PASSBOLT,
        &*re_cache::JAVA_PAPERLESS_BOOKSTACK,
        &*re_cache::JAVA_MATTERMOST_ZULIP,
        &*re_cache::JAVA_GOTENBERG_IMGPROXY,
        &*re_cache::PHP_LISTMONK_MAUTIC,
        &*re_cache::JAVA_DISCORD_TELEGRAM,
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

/// ECShop/OpenCart/Dokploy/Traefik/Unleash/PostHog/SentryRelay/Umami/OpenReplay - budgeted #225.
pub(in super::super::super) fn peel_php_java_js_depth_225_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("ecshop")
                || low.contains("opencart")
                || low.contains("magento")
                || low.contains("prestashop")
                || low.contains("dokploy")
                || low.contains("coolify")
                || low.contains("caprover")
                || low.contains("traefik")
                || low.contains("unleash")
                || low.contains("flagsmith")
                || low.contains("growthbook")
                || low.contains("posthog")
                || low.contains("plausible")
                || low.contains("sentry.relay")
                || low.contains("sentry_relay")
                || low.contains("relay_upstream")
                || low.contains("umami")
                || low.contains("matomo")
                || low.contains("piwik")
                || low.contains("openreplay")
                || low.contains("rrweb"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_ECSHOP_OPENCART,
        &*re_cache::JAVA_DOKPLOY_COOLIFY,
        &*re_cache::JAVA_TRAEFIK_DASHBOARD,
        &*re_cache::JAVA_UNLEASH_FLAGSMITH,
        &*re_cache::JAVA_POSTHOG_PLAUSIBLE,
        &*re_cache::JAVA_SENTRY_RELAY,
        &*re_cache::JAVA_UMAMI_MATOMO,
        &*re_cache::JAVA_OPENREPLAY_RRWEB,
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

/// Joomla/Drupal/Shopware/Formbricks/Jitsi/Centrifugo/Chatwoot/ERPNext/Craft - budgeted #226.
pub(in super::super::super) fn peel_php_java_js_depth_226_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("joomla")
                || low.contains("drupal")
                || low.contains("shopware")
                || low.contains("medusa")
                || low.contains("saleor")
                || low.contains("formbricks")
                || low.contains("tally.so")
                || low.contains("typeform")
                || low.contains("jitsi")
                || low.contains("livekit")
                || low.contains("matrix")
                || low.contains("element.io")
                || low.contains("centrifugo")
                || low.contains("soketi")
                || low.contains("pusher")
                || low.contains("ably")
                || low.contains("chatwoot")
                || low.contains("crisp")
                || low.contains("intercom")
                || low.contains("erpnext")
                || low.contains("odoo")
                || low.contains("frappe")
                || low.contains("craftcms")
                || low.contains("kirby")
                || low.contains("gravcms")
                || low.contains("statamic"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_JOOMLA_DRUPAL,
        &*re_cache::JAVA_SHOPWARE_MEDUSA,
        &*re_cache::JAVA_FORMBRICKS_TALLY,
        &*re_cache::JAVA_JITSI_LIVEKIT,
        &*re_cache::JAVA_CENTRIFUGO_SOKETI,
        &*re_cache::JAVA_CHATWOOT_CRISP,
        &*re_cache::JAVA_ERPNEXT_ODOO,
        &*re_cache::PHP_CRAFT_KIRBY,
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

/// TYPO3/WooCommerce/Payload/Twenty/Plane/Cal.com/DocuSeal/Freshdesk - budgeted #227.
pub(in super::super::super) fn peel_php_java_js_depth_227_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("typo3")
                || low.contains("contao")
                || low.contains("modx")
                || low.contains("processwire")
                || low.contains("woocommerce")
                || low.contains("wc_api")
                || low.contains("payload")
                || low.contains("storyblok")
                || low.contains("hygraph")
                || low.contains("graphcms")
                || low.contains("twenty")
                || low.contains("plane.so")
                || low.contains("plane_base")
                || low.contains("makeplane")
                || low.contains("cal.com")
                || low.contains("calcom")
                || low.contains("docuseal")
                || low.contains("hedgedoc")
                || low.contains("codimd")
                || low.contains("freshdesk")
                || low.contains("zendesk"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_TYPO3_CONTAO,
        &*re_cache::PHP_WOOCOMMERCE_REST,
        &*re_cache::JAVA_PAYLOAD_STORYBLOK,
        &*re_cache::JAVA_TWENTY_CRM,
        &*re_cache::JAVA_PLANE_SO,
        &*re_cache::JAVA_CALCOM_URL,
        &*re_cache::JAVA_DOCUSEAL_HEDGE,
        &*re_cache::JAVA_FRESHDESK_ZENDESK,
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

/// Weaver/Seeyon/Tongda/Yongyou/FineReport/SuiteCRM/Woodpecker/PagerDuty - budgeted #228.
pub(in super::super::super) fn peel_php_java_js_depth_228_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("ecology")
                || low.contains("e-cology")
                || low.contains("weaver")
                || low.contains("e-office")
                || low.contains("seeyon")
                || low.contains("a8-v5")
                || low.contains("tongda")
                || low.contains("td_oa")
                || low.contains("landray")
                || low.contains("ekp")
                || low.contains("ispirit")
                || low.contains("yongyou")
                || low.contains("ufida")
                || low.contains("kingdee")
                || low.contains("nccloud")
                || low.contains("finereport")
                || low.contains("finebi")
                || low.contains("fr_servlet")
                || low.contains("suitecrm")
                || low.contains("espocrm")
                || low.contains("vtiger")
                || low.contains("woodpecker")
                || low.contains("droneci")
                || low.contains("drone.io")
                || low.contains("drone_server")
                || low.contains("pagerduty")
                || low.contains("opsgenie"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_WEAVER_ECOLOGY,
        &*re_cache::JAVA_SEEYON_OA,
        &*re_cache::JAVA_TONGDA_LANDRAY,
        &*re_cache::JAVA_YONGYOU_KINGDEE,
        &*re_cache::JAVA_FINEREPORT_URL,
        &*re_cache::JAVA_SUITECRM_ESPO,
        &*re_cache::JAVA_WOODPECKER_DRONE,
        &*re_cache::JAVA_PAGERDUTY_OPSGENIE,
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

/// Fanwei/Ruijie/Sangfor/H3C/HuaweiCloud/ZStack/Rancher/K3s - budgeted #229.
pub(in super::super::super) fn peel_php_java_js_depth_229_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("fanwei")
                || low.contains("ecology9")
                || low.contains("weaver_oa")
                || low.contains("ruijie")
                || low.contains("sangfor")
                || low.contains("atrust")
                || low.contains("sslvpn")
                || low.contains("h3c")
                || low.contains("imc")
                || low.contains("huaweicloud")
                || low.contains("myhuaweicloud")
                || low.contains("hwc_endpoint")
                || low.contains("obs_endpoint")
                || low.contains("zstack")
                || low.contains("rancher")
                || low.contains("rke2")
                || low.contains("k3s")
                || low.contains("k0s"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_FANWEI_ECOLOGY,
        &*re_cache::JAVA_RUIJIE_NETWORK,
        &*re_cache::JAVA_SANGFOR_URL,
        &*re_cache::JAVA_H3C_IMC,
        &*re_cache::JAVA_HUAWEI_CLOUD,
        &*re_cache::JAVA_ZSTACK_CLOUD,
        &*re_cache::JAVA_RANCHER_DESKTOP,
        &*re_cache::JAVA_K3S_URL,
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

/// QiAnXin/NSFOCUS/Topsec/Hillstone/NginxUI/Caddy/APISIX/TraefikHub - budgeted #230.
pub(in super::super::super) fn peel_php_java_js_depth_230_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("qianxin")
                || low.contains("qax_url")
                || low.contains("qax_cloud")
                || low.contains("nsfocus")
                || low.contains("nf_url")
                || low.contains("topsec")
                || low.contains("hillstone")
                || low.contains("nginxui")
                || low.contains("nginx-ui")
                || low.contains("nginx_ui")
                || low.contains("caddy_admin")
                || low.contains("caddy_url")
                || low.contains("caddy_api")
                || low.contains("apisix")
                || low.contains("traefik.hub")
                || low.contains("traefik_hub")
                || low.contains("traefikhub"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_QIANXIN_URL,
        &*re_cache::JAVA_NSFOCUS_URL,
        &*re_cache::JAVA_TOPSEC_URL,
        &*re_cache::JAVA_HILLSTONE_URL,
        &*re_cache::JAVA_NGINX_UI,
        &*re_cache::JAVA_CADDY_ADMIN,
        &*re_cache::JAVA_APISIX_DASHBOARD,
        &*re_cache::JAVA_TRAEFIK_HUB,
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

/// DBAPP/Venustech/ThreatBook/Wazuh/Suricata/MISP/TheHive/SafeLine - budgeted #231.
pub(in super::super::super) fn peel_php_java_js_depth_231_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("dbapp")
                || low.contains("anheng")
                || low.contains("venustech")
                || low.contains("threatbook")
                || low.contains("wazuh")
                || low.contains("ossec")
                || low.contains("suricata")
                || low.contains("zeek")
                || low.contains("broids")
                || low.contains("misp")
                || low.contains("opencti")
                || low.contains("thehive")
                || low.contains("cortex")
                || low.contains("safeline")
                || low.contains("modsecurity")
                || low.contains("chaitin"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_DBAPPSECURITY_URL,
        &*re_cache::JAVA_VENUSTECH_URL,
        &*re_cache::JAVA_THREATBOOK_URL,
        &*re_cache::JAVA_WAZUH_OSSEC,
        &*re_cache::JAVA_SURICATA_ZEEK,
        &*re_cache::JAVA_MISP_OPENCTI,
        &*re_cache::JAVA_THEHIVE_CORTEX,
        &*re_cache::JAVA_SAFELINE_WAF,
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

/// Falco/Kyverno/OPA/Cosign/Crossplane/Spacelift/Atlantis/Terragrunt - budgeted #232.
pub(in super::super::super) fn peel_php_java_js_depth_232_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("falco")
                || low.contains("kyverno")
                || low.contains("openpolicyagent")
                || low.contains("opal_server")
                || low.contains("styra")
                || low.contains("cosign")
                || low.contains("syft")
                || low.contains("grype")
                || low.contains("crossplane")
                || low.contains("spacelift")
                || low.contains("atlantis")
                || low.contains("terragrunt"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_FALCO_URL,
        &*re_cache::JAVA_KYVERNO_URL,
        &*re_cache::JAVA_OPA_OPAL,
        &*re_cache::JAVA_COSIGN_SYFT,
        &*re_cache::JAVA_CROSSPLANE_URL,
        &*re_cache::JAVA_SPACELIFT_URL,
        &*re_cache::JAVA_ATLANTIS_URL,
        &*re_cache::JAVA_TERRAGRUNT_URL,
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

/// Forgejo/Flagger/ArgoRollouts/Keel/Contour/Emissary/Gloo/Waypoint - budgeted #233.
pub(in super::super::super) fn peel_php_java_js_depth_233_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("forgejo")
                || low.contains("flagger")
                || low.contains("argo-rollouts")
                || low.contains("argorollouts")
                || low.contains("argo_rollouts")
                || low.contains("keel")
                || low.contains("contour")
                || low.contains("projectcontour")
                || low.contains("emissary")
                || low.contains("ambassador")
                || low.contains("getambassador")
                || low.contains("gloo")
                || low.contains("solo.io")
                || low.contains("waypoint"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_FORGEJO_URL,
        &*re_cache::JAVA_FLAGGER_URL,
        &*re_cache::JAVA_ARGO_ROLLOUTS,
        &*re_cache::JAVA_KEEL_URL,
        &*re_cache::JAVA_CONTOUR_URL,
        &*re_cache::JAVA_EMISSARY_URL,
        &*re_cache::JAVA_GLOO_GATEWAY,
        &*re_cache::JAVA_WAYPOINT_URL,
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

/// Tekton/Knative/Dapr/KEDA/cert-manager/ExternalDNS/CrowdSec/Backstage - budgeted #234.
pub(in super::super::super) fn peel_php_java_js_depth_234_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("tekton")
                || low.contains("knative")
                || low.contains("dapr")
                || low.contains("keda")
                || low.contains("cert-manager")
                || low.contains("certmanager")
                || low.contains("external-dns")
                || low.contains("externaldns")
                || low.contains("crowdsec")
                || low.contains("backstage"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_TEKTON_URL,
        &*re_cache::JAVA_KNATIVE_URL,
        &*re_cache::JAVA_DAPR_URL,
        &*re_cache::JAVA_KEDA_URL,
        &*re_cache::JAVA_CERT_MANAGER,
        &*re_cache::JAVA_EXTERNAL_DNS,
        &*re_cache::JAVA_CROWDSEC_URL,
        &*re_cache::JAVA_BACKSTAGE_URL,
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

/// Headscale/NetBird/ZeroTier/Teleport/Boundary/Guacamole/RustDesk/Firezone - budgeted #235.
pub(in super::super::super) fn peel_php_java_js_depth_235_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("headscale")
                || low.contains("netbird")
                || low.contains("zerotier")
                || low.contains("teleport")
                || low.contains("goteleport")
                || low.contains("boundary")
                || low.contains("guacamole")
                || low.contains("rustdesk")
                || low.contains("firezone")
                || low.contains("netmaker"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_HEADSCALE_URL,
        &*re_cache::JAVA_NETBIRD_URL,
        &*re_cache::JAVA_ZEROTIER_URL,
        &*re_cache::JAVA_TELEPORT_URL,
        &*re_cache::JAVA_BOUNDARY_URL,
        &*re_cache::JAVA_GUACAMOLE_URL,
        &*re_cache::JAVA_RUSTDESK_URL,
        &*re_cache::JAVA_FIREZONE_NETMAKER,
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

/// Sourcegraph/Gerrit/Phabricator/ReviewBoard/DefectDojo/Dependency-Track/Checkmarx/OpenGrok - budgeted #236.
pub(in super::super::super) fn peel_php_java_js_depth_236_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("sourcegraph")
                || low.contains("gerrit")
                || low.contains("phabricator")
                || low.contains("phorge")
                || low.contains("reviewboard")
                || low.contains("review board")
                || low.contains("defectdojo")
                || low.contains("dependency-track")
                || low.contains("dependencytrack")
                || low.contains("checkmarx")
                || low.contains("coverity")
                || low.contains("opengrok"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SOURCEGRAPH_URL,
        &*re_cache::JAVA_GERRIT_URL,
        &*re_cache::JAVA_PHABRICATOR_URL,
        &*re_cache::JAVA_REVIEWBOARD_URL,
        &*re_cache::JAVA_DEFECTDOJO_URL,
        &*re_cache::JAVA_DEPENDENCY_TRACK,
        &*re_cache::JAVA_CHECKMARX_COVERITY,
        &*re_cache::JAVA_OPENGROK_URL,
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

/// Velero/Kopia/Restic/Duplicati/Proxmox/Harvester/OpenEBS/Mayastor - budgeted #237.
pub(in super::super::super) fn peel_php_java_js_depth_237_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("velero")
                || low.contains("kopia")
                || low.contains("restic")
                || low.contains("duplicati")
                || low.contains("proxmox")
                || low.contains("pveproxy")
                || low.contains("harvester")
                || low.contains("openebs")
                || low.contains("mayastor"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_VELERO_URL,
        &*re_cache::JAVA_KOPIA_URL,
        &*re_cache::JAVA_RESTIC_URL,
        &*re_cache::JAVA_DUPLICATI_URL,
        &*re_cache::JAVA_PROXMOX_URL,
        &*re_cache::JAVA_HARVESTER_URL,
        &*re_cache::JAVA_OPENEBS_URL,
        &*re_cache::JAVA_MAYASTOR_URL,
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

/// Kubeflow/MLflow/Seldon/BentoML/ClearML/LabelStudio/Feast/DVC - budgeted #238.
pub(in super::super::super) fn peel_php_java_js_depth_238_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("kubeflow")
                || low.contains("mlflow")
                || low.contains("seldon")
                || low.contains("bentoml")
                || low.contains("clearml")
                || low.contains("label-studio")
                || low.contains("labelstudio")
                || low.contains("label studio")
                || low.contains("feast")
                || low.contains("dvc"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_KUBEFLOW_URL,
        &*re_cache::JAVA_MLFLOW_URL,
        &*re_cache::JAVA_SELDON_URL,
        &*re_cache::JAVA_BENTOML_URL,
        &*re_cache::JAVA_CLEARML_URL,
        &*re_cache::JAVA_LABEL_STUDIO,
        &*re_cache::JAVA_FEAST_URL,
        &*re_cache::JAVA_DVC_REMOTE,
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

/// Pinot/QuestDB/DolphinDB/Hue/Zeppelin/JupyterHub/Kestra/Mage - budgeted #239.
pub(in super::super::super) fn peel_php_java_js_depth_239_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("pinot")
                || low.contains("questdb")
                || low.contains("dolphindb")
                || low.contains("gethue")
                || low.contains("hue_url")
                || low.contains("apachehue")
                || low.contains("zeppelin")
                || low.contains("jupyterhub")
                || low.contains("kestra")
                || low.contains("mage.ai")
                || low.contains("mageai")
                || low.contains("mage-ai")
                || low.contains("mage_url"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PINOT_URL,
        &*re_cache::JAVA_QUESTDB_URL,
        &*re_cache::JAVA_DOLPHINDB_URL,
        &*re_cache::JAVA_HUE_URL,
        &*re_cache::JAVA_ZEPPELIN_URL,
        &*re_cache::JAVA_JUPYTERHUB_URL,
        &*re_cache::JAVA_KESTRA_URL,
        &*re_cache::JAVA_MAGE_URL,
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
