//! Multi-stack IR depth peels — depth2 band D subsegment (#2142).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_d` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// LibreNMS/Checkmk/Observium/SmokePing/Oxidized/Netdisco/RackTables/Ralph - budgeted #251.
pub(in super::super::super) fn peel_php_java_js_depth_251_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("librenms")
                || low.contains("checkmk")
                || low.contains("check_mk")
                || low.contains("observium")
                || low.contains("smokeping")
                || low.contains("oxidized")
                || low.contains("netdisco")
                || low.contains("racktables")
                || low.contains("ralph"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_LIBRENMS_URL,
        &*re_cache::JAVA_CHECKMK_URL,
        &*re_cache::JAVA_OBSERVIUM_URL,
        &*re_cache::JAVA_SMOKEPING_URL,
        &*re_cache::JAVA_OXIDIZED_URL,
        &*re_cache::JAVA_NETDISCO_URL,
        &*re_cache::JAVA_RACKTABLES_URL,
        &*re_cache::JAVA_RALPH_URL,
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

/// Semaphore/Rundeck/AWX/Dozzle/Beszel/Scrutiny/Changedetection/Huginn - budgeted #252.
pub(in super::super::super) fn peel_php_java_js_depth_252_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("semaphore")
                || low.contains("rundeck")
                || low.contains("awx")
                || low.contains("ansible-tower")
                || low.contains("dozzle")
                || low.contains("beszel")
                || low.contains("scrutiny")
                || low.contains("changedetection")
                || low.contains("huginn"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SEMAPHORE_URL,
        &*re_cache::JAVA_RUNDECK_URL,
        &*re_cache::JAVA_AWX_URL,
        &*re_cache::JAVA_DOZZLE_URL,
        &*re_cache::JAVA_BESZEL_URL,
        &*re_cache::JAVA_SCRUTINY_URL,
        &*re_cache::JAVA_CHANGEDETECTION_URL,
        &*re_cache::JAVA_HUGINN_URL,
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

/// TrueNAS/Unraid/OMV/FreeNAS/PBS/XOA/StarWind/Rockstor - budgeted #253.
pub(in super::super::super) fn peel_php_java_js_depth_253_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("truenas")
                || low.contains("unraid")
                || low.contains("openmediavault")
                || low.contains("omv")
                || low.contains("freenas")
                || low.contains("proxmox-backup")
                || low.contains("pbs_url")
                || low.contains("xen-orchestra")
                || low.contains("xoa")
                || low.contains("starwind")
                || low.contains("rockstor"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_TRUENAS_URL,
        &*re_cache::JAVA_UNRAID_URL,
        &*re_cache::JAVA_OPENMEDIAVAULT_URL,
        &*re_cache::JAVA_FREENAS_URL,
        &*re_cache::JAVA_PBS_URL,
        &*re_cache::JAVA_XOA_URL,
        &*re_cache::JAVA_STARWIND_URL,
        &*re_cache::JAVA_ROCKSTOR_URL,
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

/// OpenWrt/OPNsense/pfSense/MikroTik/UniFi/Omada/VyOS/IPFire - budgeted #254.
pub(in super::super::super) fn peel_php_java_js_depth_254_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("openwrt")
                || low.contains("luci")
                || low.contains("opnsense")
                || low.contains("pfsense")
                || low.contains("mikrotik")
                || low.contains("routeros")
                || low.contains("unifi")
                || low.contains("ubiquiti")
                || low.contains("omada")
                || low.contains("vyos")
                || low.contains("ipfire"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_OPENWRT_URL,
        &*re_cache::JAVA_OPNSENSE_URL,
        &*re_cache::JAVA_PFSENSE_URL,
        &*re_cache::JAVA_MIKROTIK_URL,
        &*re_cache::JAVA_UNIFI_URL,
        &*re_cache::JAVA_OMADA_URL,
        &*re_cache::JAVA_VYOS_URL,
        &*re_cache::JAVA_IPFIRE_URL,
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

/// UptimeKuma/Netdata/Glances/Homarr/Heimdall/Yacht/Cockpit/Webmin - budgeted #240.
pub(in super::super::super) fn peel_php_java_js_depth_240_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("uptime-kuma")
                || low.contains("uptimekuma")
                || low.contains("uptime kuma")
                || low.contains("netdata")
                || low.contains("glances")
                || low.contains("homarr")
                || low.contains("heimdall")
                || low.contains("yacht")
                || low.contains("cockpit")
                || low.contains("webmin")
                || low.contains("cloudpanel")
                || low.contains("ispconfig")
                || low.contains("virtualmin"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_UPTIME_KUMA,
        &*re_cache::JAVA_NETDATA_URL,
        &*re_cache::JAVA_GLANCES_URL,
        &*re_cache::JAVA_HOMARR_URL,
        &*re_cache::JAVA_HEIMDALL_URL,
        &*re_cache::JAVA_YACHT_URL,
        &*re_cache::JAVA_COCKPIT_URL,
        &*re_cache::JAVA_WEBMIN_CLOUDPANEL,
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

/// DokuWiki/MediaWiki/XWiki/AFFiNE/AppFlowy/Mailcow/Zammad/FreeScout - budgeted #241.
pub(in super::super::super) fn peel_php_java_js_depth_241_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("dokuwiki")
                || low.contains("mediawiki")
                || low.contains("xwiki")
                || low.contains("affine")
                || low.contains("appflowy")
                || low.contains("mailcow")
                || low.contains("zammad")
                || low.contains("freescout"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_DOKUWIKI_URL,
        &*re_cache::JAVA_MEDIAWIKI_URL,
        &*re_cache::JAVA_XWIKI_URL,
        &*re_cache::JAVA_AFFINE_URL,
        &*re_cache::JAVA_APPFLOWY_URL,
        &*re_cache::JAVA_MAILCOW_URL,
        &*re_cache::JAVA_ZAMMAD_URL,
        &*re_cache::JAVA_FREESCOUT_URL,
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

/// PhotoPrism/Immich/Lychee/Piwigo/Chevereto/FileBrowser/Cloudreve/AList - budgeted #242.
pub(in super::super::super) fn peel_php_java_js_depth_242_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("photoprism")
                || low.contains("immich")
                || low.contains("lychee")
                || low.contains("piwigo")
                || low.contains("chevereto")
                || low.contains("filebrowser")
                || low.contains("cloudreve")
                || low.contains("alist"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_PHOTOPRISM_URL,
        &*re_cache::JAVA_IMMICH_URL,
        &*re_cache::JAVA_LYCHEE_URL,
        &*re_cache::JAVA_PIWIGO_URL,
        &*re_cache::JAVA_CHEVERETO_URL,
        &*re_cache::JAVA_FILEBROWSER_URL,
        &*re_cache::JAVA_CLOUDREVE_URL,
        &*re_cache::JAVA_ALIST_URL,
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

/// Stirling/Documenso/PaperMerge/Mayan/Nuxeo/Tika/OCRmyPDF/JODConverter - budgeted #243.
pub(in super::super::super) fn peel_php_java_js_depth_243_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("stirling")
                || low.contains("documenso")
                || low.contains("papermerge")
                || low.contains("mayan")
                || low.contains("nuxeo")
                || low.contains("tika")
                || low.contains("ocrmypdf")
                || low.contains("jodconverter"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_STIRLING_PDF,
        &*re_cache::JAVA_DOCUMENSO_URL,
        &*re_cache::JAVA_PAPERMERGE_URL,
        &*re_cache::JAVA_MAYAN_EDMS,
        &*re_cache::JAVA_NUXEO_URL,
        &*re_cache::JAVA_TIKA_URL,
        &*re_cache::JAVA_OCRMYPDF_URL,
        &*re_cache::JAVA_JODCONVERTER_URL,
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

/// Jellyfin/Emby/Plex/Navidrome/Airsonic/Audiobookshelf/PeerTube/Owncast - budgeted #244.
pub(in super::super::super) fn peel_php_java_js_depth_244_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("jellyfin")
                || low.contains("emby")
                || low.contains("plex")
                || low.contains("navidrome")
                || low.contains("airsonic")
                || low.contains("subsonic")
                || low.contains("audiobookshelf")
                || low.contains("peertube")
                || low.contains("owncast"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_JELLYFIN_URL,
        &*re_cache::JAVA_EMBY_URL,
        &*re_cache::JAVA_PLEX_URL,
        &*re_cache::JAVA_NAVIDROME_URL,
        &*re_cache::JAVA_AIRSONIC_URL,
        &*re_cache::JAVA_AUDIOBOOKSHELF,
        &*re_cache::JAVA_PEERTUBE_URL,
        &*re_cache::JAVA_OWNCAST_URL,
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

/// HomeAssistant/openHAB/Domoticz/ioBroker/ESPHome/Zigbee2MQTT/ZWaveJS/Frigate - budgeted #245.
pub(in super::super::super) fn peel_php_java_js_depth_245_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("homeassistant")
                || low.contains("home-assistant")
                || low.contains("hass_url")
                || low.contains("openhab")
                || low.contains("domoticz")
                || low.contains("iobroker")
                || low.contains("esphome")
                || low.contains("zigbee2mqtt")
                || low.contains("zwave")
                || low.contains("frigate"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_HOMEASSISTANT_URL,
        &*re_cache::JAVA_OPENHAB_URL,
        &*re_cache::JAVA_DOMOTICZ_URL,
        &*re_cache::JAVA_IOBROKER_URL,
        &*re_cache::JAVA_ESPHOME_URL,
        &*re_cache::JAVA_ZIGBEE2MQTT_URL,
        &*re_cache::JAVA_ZWAVEJS_URL,
        &*re_cache::JAVA_FRIGATE_URL,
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

/// AdGuard/Pi-hole/Technitium/Blocky/PowerDNS/CoreDNS/NextDNS/ControlD - budgeted #246.
pub(in super::super::super) fn peel_php_java_js_depth_246_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("adguard")
                || low.contains("pi-hole")
                || low.contains("pihole")
                || low.contains("technitium")
                || low.contains("blocky")
                || low.contains("powerdns")
                || low.contains("coredns")
                || low.contains("nextdns")
                || low.contains("controld")
                || low.contains("control d"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_ADGUARD_URL,
        &*re_cache::JAVA_PIHOLE_URL,
        &*re_cache::JAVA_TECHNITIUM_URL,
        &*re_cache::JAVA_BLOCKY_URL,
        &*re_cache::JAVA_POWERDNS_URL,
        &*re_cache::JAVA_COREDNS_URL,
        &*re_cache::JAVA_NEXTDNS_URL,
        &*re_cache::JAVA_CONTROLD_URL,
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

/// Sonarr/Radarr/Lidarr/Readarr/Prowlarr/Bazarr/Overseerr/Jellyseerr - budgeted #247.
pub(in super::super::super) fn peel_php_java_js_depth_247_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("sonarr")
                || low.contains("radarr")
                || low.contains("lidarr")
                || low.contains("readarr")
                || low.contains("prowlarr")
                || low.contains("bazarr")
                || low.contains("overseerr")
                || low.contains("jellyseerr"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SONARR_URL,
        &*re_cache::JAVA_RADARR_URL,
        &*re_cache::JAVA_LIDARR_URL,
        &*re_cache::JAVA_READARR_URL,
        &*re_cache::JAVA_PROWLARR_URL,
        &*re_cache::JAVA_BAZARR_URL,
        &*re_cache::JAVA_OVERSEERR_URL,
        &*re_cache::JAVA_JELLYSEERR_URL,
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

/// qBittorrent/Transmission/Deluge/SABnzbd/NZBGet/Jackett/FlareSolverr/Unpackerr - budgeted #248.
pub(in super::super::super) fn peel_php_java_js_depth_248_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("qbittorrent")
                || low.contains("transmission")
                || low.contains("deluge")
                || low.contains("sabnzbd")
                || low.contains("nzbget")
                || low.contains("jackett")
                || low.contains("flaresolverr")
                || low.contains("unpackerr"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_QBITTORRENT_URL,
        &*re_cache::JAVA_TRANSMISSION_URL,
        &*re_cache::JAVA_DELUGE_URL,
        &*re_cache::JAVA_SABNZBD_URL,
        &*re_cache::JAVA_NZBGET_URL,
        &*re_cache::JAVA_JACKETT_URL,
        &*re_cache::JAVA_FLARESOLVERR_URL,
        &*re_cache::JAVA_UNPACKERR_URL,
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

/// Calibre/Komga/Kavita/LazyLibrarian/Mylar/Ombi/Tautulli/Recyclarr - budgeted #249.
pub(in super::super::super) fn peel_php_java_js_depth_249_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("calibre")
                || low.contains("komga")
                || low.contains("kavita")
                || low.contains("lazylibrarian")
                || low.contains("mylar")
                || low.contains("ombi")
                || low.contains("tautulli")
                || low.contains("recyclarr"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_CALIBRE_URL,
        &*re_cache::JAVA_KOMGA_URL,
        &*re_cache::JAVA_KAVITA_URL,
        &*re_cache::JAVA_LAZYLIBRARIAN_URL,
        &*re_cache::JAVA_MYLAR_URL,
        &*re_cache::JAVA_OMBI_URL,
        &*re_cache::JAVA_TAUTULLI_URL,
        &*re_cache::JAVA_RECYCLARR_URL,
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

/// Snipe-IT/GLPI/NetBox/phpIPAM/Dashy/Homer/Gatus/Healthchecks - budgeted #250.
pub(in super::super::super) fn peel_php_java_js_depth_250_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://") || low.contains("https://");
        has_scheme
            && (low.contains("snipe")
                || low.contains("glpi")
                || low.contains("netbox")
                || low.contains("phpipam")
                || low.contains("dashy")
                || low.contains("homer")
                || low.contains("gatus")
                || low.contains("healthchecks"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_SNIPEIT_URL,
        &*re_cache::JAVA_GLPI_URL,
        &*re_cache::JAVA_NETBOX_URL,
        &*re_cache::JAVA_PHPIPAM_URL,
        &*re_cache::JAVA_DASHY_URL,
        &*re_cache::JAVA_HOMER_URL,
        &*re_cache::JAVA_GATUS_URL,
        &*re_cache::JAVA_HEALTHCHECKS_URL,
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
