//! Multi-stack IR depth peels — depth2 band D subsegment (#2142).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_d` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// FreeIPA/Zimbra/iRedMail/Mail-in-a-Box/SOGo/PostfixAdmin/Stalwart/Roundcube - budgeted #255.
pub(in super::super::super) fn peel_php_java_js_depth_255_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("freeipa")
                || low.contains("zimbra")
                || low.contains("iredmail")
                || low.contains("iredadmin")
                || low.contains("mailinabox")
                || low.contains("mail-in-a-box")
                || low.contains("sogo")
                || low.contains("postfixadmin")
                || low.contains("stalwart")
                || low.contains("roundcube"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_FREEIPA_URL,
        &*re_cache::JAVA_ZIMBRA_URL,
        &*re_cache::JAVA_IREDMAIL_URL,
        &*re_cache::JAVA_MAILINABOX_URL,
        &*re_cache::JAVA_SOGO_URL,
        &*re_cache::JAVA_POSTFIXADMIN_URL,
        &*re_cache::JAVA_STALWART_URL,
        &*re_cache::JAVA_ROUNDCUBE_URL,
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

/// SoftEther/OpenVPN-AS/Pritunl/wg-easy/ocserv/strongSwan/Marzban/3x-ui - budgeted #256.
pub(in super::super::super) fn peel_php_java_js_depth_256_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("softether")
                || low.contains("openvpn-as")
                || low.contains("openvpnas")
                || low.contains("pritunl")
                || low.contains("wg-easy")
                || low.contains("wgeasy")
                || low.contains("ocserv")
                || low.contains("openconnect")
                || low.contains("strongswan")
                || low.contains("marzban")
                || low.contains("3x-ui")
                || low.contains("x-ui"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SOFTETHER_URL,
        &*re_cache::JAVA_OPENVPN_AS_URL,
        &*re_cache::JAVA_PRITUNL_URL,
        &*re_cache::JAVA_WGEASY_URL,
        &*re_cache::JAVA_OCSERV_URL,
        &*re_cache::JAVA_STRONGSWAN_URL,
        &*re_cache::JAVA_MARZBAN_URL,
        &*re_cache::JAVA_XUI_URL,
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

/// MeshCentral/AnyDesk/TeamViewer/NoMachine/Foreman/Katello/Uyuni/SaltStack - budgeted #257.
pub(in super::super::super) fn peel_php_java_js_depth_257_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("meshcentral")
                || low.contains("anydesk")
                || low.contains("teamviewer")
                || low.contains("nomachine")
                || low.contains("foreman")
                || low.contains("katello")
                || low.contains("uyuni")
                || low.contains("saltstack")
                || low.contains("salt-master"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_MESHCENTRAL_URL,
        &*re_cache::JAVA_ANYDESK_URL,
        &*re_cache::JAVA_TEAMVIEWER_URL,
        &*re_cache::JAVA_NOMACHINE_URL,
        &*re_cache::JAVA_FOREMAN_URL,
        &*re_cache::JAVA_KATELLO_URL,
        &*re_cache::JAVA_UYUNI_URL,
        &*re_cache::JAVA_SALTSTACK_URL,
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

/// pgAdmin/MongoExpress/RedisInsight/RedisCommander/Flame/Fenrus/Organizr/NPM - budgeted #258.
pub(in super::super::super) fn peel_php_java_js_depth_258_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("pgadmin")
                || low.contains("mongo-express")
                || low.contains("mongoexpress")
                || low.contains("redisinsight")
                || low.contains("redis-commander")
                || low.contains("rediscommander")
                || low.contains("flame")
                || low.contains("fenrus")
                || low.contains("organizr")
                || low.contains("nginx-proxy-manager")
                || low.contains("nginxproxymanager")
                || low.contains("npm_url"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PGADMIN_URL,
        &*re_cache::JAVA_MONGOEXPRESS_URL,
        &*re_cache::JAVA_REDISINSIGHT_URL,
        &*re_cache::JAVA_REDISCOMMANDER_URL,
        &*re_cache::JAVA_FLAME_URL,
        &*re_cache::JAVA_FENRUS_URL,
        &*re_cache::JAVA_ORGANIZR_URL,
        &*re_cache::JAVA_NPM_URL,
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

/// LLDAP/Kanidm/Pocket-ID/oauth2-proxy/Tinyauth/Defguard/Pangolin/WireGuard-UI - budgeted #259.
pub(in super::super::super) fn peel_php_java_js_depth_259_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("lldap")
                || low.contains("kanidm")
                || low.contains("pocket-id")
                || low.contains("pocketid")
                || low.contains("oauth2-proxy")
                || low.contains("oauth2_proxy")
                || low.contains("tinyauth")
                || low.contains("defguard")
                || low.contains("pangolin")
                || low.contains("wireguard-ui")
                || low.contains("wireguardui"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_LLDAP_URL,
        &*re_cache::JAVA_KANIDM_URL,
        &*re_cache::JAVA_POCKETID_URL,
        &*re_cache::JAVA_OAUTH2PROXY_URL,
        &*re_cache::JAVA_TINYAUTH_URL,
        &*re_cache::JAVA_DEFGUARD_URL,
        &*re_cache::JAVA_PANGOLIN_URL,
        &*re_cache::JAVA_WIREGUARDUI_URL,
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

/// SFTPGo/FileRun/ownCloud/Nextcloud/Seafile/Syncthing/MinIO-Console/UrBackup - budgeted #260.
pub(in super::super::super) fn peel_php_java_js_depth_260_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("sftpgo")
                || low.contains("filerun")
                || low.contains("owncloud")
                || low.contains("nextcloud")
                || low.contains("seafile")
                || low.contains("syncthing")
                || low.contains("minio-console")
                || low.contains("minio_console")
                || low.contains("minio_browser")
                || low.contains("urbackup"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SFTPGO_URL,
        &*re_cache::JAVA_FILERUN_URL,
        &*re_cache::JAVA_OWNCLOUD_URL,
        &*re_cache::JAVA_NEXTCLOUD_URL,
        &*re_cache::JAVA_SEAFILE_URL,
        &*re_cache::JAVA_SYNCTHING_URL,
        &*re_cache::JAVA_MINIO_CONSOLE_URL,
        &*re_cache::JAVA_URBACKUP_URL,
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

/// Docmost/Joplin/Trilium/Logseq/StandardNotes/Memos/SiYuan/SilverBullet - budgeted #261.
pub(in super::super::super) fn peel_php_java_js_depth_261_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("docmost")
                || low.contains("joplin")
                || low.contains("trilium")
                || low.contains("logseq")
                || low.contains("standardnotes")
                || low.contains("standard_notes")
                || low.contains("usememos")
                || low.contains("memos")
                || low.contains("siyuan")
                || low.contains("silverbullet"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_DOCMOST_URL,
        &*re_cache::JAVA_JOPLIN_URL,
        &*re_cache::JAVA_TRILIUM_URL,
        &*re_cache::JAVA_LOGSEQ_URL,
        &*re_cache::JAVA_STANDARDNOTES_URL,
        &*re_cache::JAVA_MEMOS_URL,
        &*re_cache::JAVA_SIYUAN_URL,
        &*re_cache::JAVA_SILVERBULLET_URL,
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

/// Gotify/ntfy/Revolt/Synapse/Dendrite/BBB/Janus/MediaSoup - budgeted #262.
pub(in super::super::super) fn peel_php_java_js_depth_262_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("gotify")
                || low.contains("ntfy")
                || low.contains("revolt")
                || low.contains("synapse")
                || low.contains("dendrite")
                || low.contains("bigbluebutton")
                || low.contains("bbb_url")
                || low.contains("janus")
                || low.contains("mediasoup"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_GOTIFY_URL,
        &*re_cache::JAVA_NTFY_URL,
        &*re_cache::JAVA_REVOLT_URL,
        &*re_cache::JAVA_SYNAPSE_URL,
        &*re_cache::JAVA_DENDRITE_URL,
        &*re_cache::JAVA_BBB_URL,
        &*re_cache::JAVA_JANUS_URL,
        &*re_cache::JAVA_MEDIASOUP_URL,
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

/// OpenProject/Taiga/Focalboard/Vikunja/Redmine/YouTrack/Infisical/Budibase - budgeted #263.
pub(in super::super::super) fn peel_php_java_js_depth_263_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("openproject")
                || low.contains("taiga")
                || low.contains("focalboard")
                || low.contains("vikunja")
                || low.contains("redmine")
                || low.contains("youtrack")
                || low.contains("infisical")
                || low.contains("budibase"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_OPENPROJECT_URL,
        &*re_cache::JAVA_TAIGA_URL,
        &*re_cache::JAVA_FOCALBOARD_URL,
        &*re_cache::JAVA_VIKUNJA_URL,
        &*re_cache::JAVA_REDMINE_URL,
        &*re_cache::JAVA_YOUTRACK_URL,
        &*re_cache::JAVA_INFISICAL_URL,
        &*re_cache::JAVA_BUDIBASE_URL,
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

/// OpenWebUI/AnythingLLM/LiteLLM/Langfuse/Helicone/Phoenix/Outline/Wiki.js - budgeted #264.
pub(in super::super::super) fn peel_php_java_js_depth_264_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("openwebui")
                || low.contains("open-webui")
                || low.contains("open_webui")
                || low.contains("anythingllm")
                || low.contains("litellm")
                || low.contains("langfuse")
                || low.contains("helicone")
                || low.contains("phoenix")
                || low.contains("outline")
                || low.contains("wikijs")
                || low.contains("wiki.js")
                || low.contains("wiki_js"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_OPENWEBUI_URL,
        &*re_cache::JAVA_ANYTHINGLLM_URL,
        &*re_cache::JAVA_LITELLM_URL,
        &*re_cache::JAVA_LANGFUSE_URL,
        &*re_cache::JAVA_HELICONE_URL,
        &*re_cache::JAVA_PHOENIX_URL,
        &*re_cache::JAVA_OUTLINE_URL,
        &*re_cache::JAVA_WIKIJS_URL,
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

/// Planka/Wekan/Kanboard/Leantime/Penpot/Excalidraw/Typesense/Qdrant - budgeted #265.
pub(in super::super::super) fn peel_php_java_js_depth_265_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("planka")
                || low.contains("wekan")
                || low.contains("kanboard")
                || low.contains("leantime")
                || low.contains("penpot")
                || low.contains("excalidraw")
                || low.contains("typesense")
                || low.contains("qdrant"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PLANKA_URL,
        &*re_cache::JAVA_WEKAN_URL,
        &*re_cache::JAVA_KANBOARD_URL,
        &*re_cache::JAVA_LEANTIME_URL,
        &*re_cache::JAVA_PENPOT_URL,
        &*re_cache::JAVA_EXCALIDRAW_URL,
        &*re_cache::JAVA_TYPESENSE_URL,
        &*re_cache::JAVA_QDRANT_URL,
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

/// Weaviate/Milvus/Supabase/Directus/ToolJet/GrowthBook/ConfigCat/Grist - budgeted #266.
pub(in super::super::super) fn peel_php_java_js_depth_266_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("weaviate")
                || low.contains("milvus")
                || low.contains("supabase")
                || low.contains("directus")
                || low.contains("tooljet")
                || low.contains("growthbook")
                || low.contains("configcat")
                || low.contains("grist")
                || low.contains("getgrist"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_WEAVIATE_URL,
        &*re_cache::JAVA_MILVUS_URL,
        &*re_cache::JAVA_SUPABASE_URL,
        &*re_cache::JAVA_DIRECTUS_URL,
        &*re_cache::JAVA_TOOLJET_URL,
        &*re_cache::JAVA_GROWTHBOOK_URL,
        &*re_cache::JAVA_CONFIGCAT_URL,
        &*re_cache::JAVA_GRIST_URL,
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

/// Batched #267-269 carriers - one lowercase pass for lower CPU/RSS churn.
pub(in super::super::super) fn peel_php_java_js_depth_267_269_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let mask = crate::resource::with_ascii_lowercase(html, |low| {
        if !low.contains("http://") && !low.contains("https://") {
            return 0u8;
        }
        let mut mask = 0u8;
        if low.contains("mastodon")
            || low.contains("misskey")
            || low.contains("pleroma")
            || low.contains("gotosocial")
            || low.contains("pixelfed")
            || (low.contains("rocketchat") || low.contains("rocket.chat"))
            || (low.contains("element-web") || low.contains("elementweb"))
            || low.contains("privatebin")
        {
            mask |= 1;
        }
        if low.contains("invidious")
            || low.contains("piped")
            || low.contains("searxng")
            || low.contains("libretranslate")
            || low.contains("freshrss")
            || low.contains("miniflux")
            || low.contains("rsshub")
            || (low.contains("tt-rss") || low.contains("tinytinyrss"))
        {
            mask |= 2;
        }
        if low.contains("dolibarr")
            || low.contains("akaunting")
            || low.contains("kimai")
            || low.contains("orangehrm")
            || (low.contains("firefly-iii") || low.contains("fireflyiii"))
            || (low.contains("actual-server") || low.contains("actualbudget"))
            || low.contains("ghostfolio")
            || low.contains("bitwarden")
        {
            mask |= 4;
        }
        mask
    });
    if mask == 0 {
        return;
    }
    let mut n = 0usize;
    let mut run = |patterns: &[&regex::Regex]| {
        for re in patterns {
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
    };
    if mask & 1 != 0 {
        run(&[
            &*re_cache::JAVA_MASTODON_URL,
            &*re_cache::JAVA_MISSKEY_URL,
            &*re_cache::JAVA_PLEROMA_URL,
            &*re_cache::JAVA_GOTOSOCIAL_URL,
            &*re_cache::JAVA_PIXELFED_URL,
            &*re_cache::JAVA_ROCKETCHAT_URL,
            &*re_cache::JAVA_ELEMENTWEB_URL,
            &*re_cache::JAVA_PRIVATEBIN_URL,
        ]);
    }
    if mask & 2 != 0 {
        run(&[
            &*re_cache::JAVA_INVIDIOUS_URL,
            &*re_cache::JAVA_PIPED_URL,
            &*re_cache::JAVA_SEARXNG_URL,
            &*re_cache::JAVA_LIBRETRANSLATE_URL,
            &*re_cache::JAVA_FRESHRSS_URL,
            &*re_cache::JAVA_MINIFLUX_URL,
            &*re_cache::JAVA_RSSHUB_URL,
            &*re_cache::JAVA_TTRSS_URL,
        ]);
    }
    if mask & 4 != 0 {
        run(&[
            &*re_cache::JAVA_DOLIBARR_URL,
            &*re_cache::JAVA_AKAUNTING_URL,
            &*re_cache::JAVA_KIMAI_URL,
            &*re_cache::JAVA_ORANGEHRM_URL,
            &*re_cache::JAVA_FIREFLYIII_URL,
            &*re_cache::JAVA_ACTUALBUDGET_URL,
            &*re_cache::JAVA_GHOSTFOLIO_URL,
            &*re_cache::JAVA_BITWARDEN_URL,
        ]);
    }
}
