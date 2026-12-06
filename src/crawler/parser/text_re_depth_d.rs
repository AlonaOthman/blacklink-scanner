//! Multi-stack IR depth peel regex cache — modular segment (#2131).
//!
//! Split from monolithic `text_re_depth.rs` for file-size / maintainability.
//! Keyword-gated peels consume these `LazyLock`s. Defensive absolute-URL recovery only.
//! **No new patterns in this slice.**

use regex::Regex;
use std::sync::LazyLock;

/// Uptime Kuma absolute - #240.
pub static JAVA_UPTIME_KUMA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:UptimeKuma|uptime-kuma|UPTIME_KUMA|Uptime Kuma)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:UPTIME_KUMA_URL|UPTIMEKUMA_URL|KUMA_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Netdata absolute - #240.
pub static JAVA_NETDATA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Netdata|netdata|NETDATA_URL|netdata\.cloud)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NETDATA_URL|NETDATA_HOST|NETDATA_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Glances absolute - #240.
pub static JAVA_GLANCES_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Glances|glances|GLANCES_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GLANCES_URL|GLANCES_HOST|GLANCES_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Homarr dashboard absolute - #240.
pub static JAVA_HOMARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Homarr|homarr|HOMARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HOMARR_URL|HOMARR_BASE|HOMARR_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Heimdall dashboard absolute - #240.
pub static JAVA_HEIMDALL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Heimdall|heimdall|HEIMDALL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HEIMDALL_URL|HEIMDALL_BASE|HEIMDALL_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Yacht Docker UI absolute - #240.
pub static JAVA_YACHT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Yacht|yacht|YACHT_URL|SelfhostedPro)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:YACHT_URL|YACHT_API|YACHT_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Cockpit system admin absolute - #240.
pub static JAVA_COCKPIT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Cockpit|cockpit-project|COCKPIT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:COCKPIT_URL|COCKPIT_HOST|COCKPIT_WS)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Webmin/CloudPanel/ISPConfig absolute - #240.
pub static JAVA_WEBMIN_CLOUDPANEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Webmin|webmin|CloudPanel|cloudpanel|ISPConfig|ispconfig|Virtualmin)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WEBMIN_URL|CLOUDPANEL_URL|ISPCONFIG_URL|VIRTUALMIN_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// DokuWiki absolute - #241.
pub static JAVA_DOKUWIKI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DokuWiki|dokuwiki|DOKUWIKI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOKUWIKI_URL|DOKU_URL|DOKUWIKI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MediaWiki absolute - #241.
pub static JAVA_MEDIAWIKI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MediaWiki|mediawiki|MEDIAWIKI_URL|wgServer)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MEDIAWIKI_URL|WG_SERVER|MW_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// XWiki absolute - #241.
pub static JAVA_XWIKI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:XWiki|xwiki|XWIKI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:XWIKI_URL|XWIKI_HOME|XWIKI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AFFiNE absolute - #241.
pub static JAVA_AFFINE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AFFiNE|affine|AFFINE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:AFFINE_URL|AFFINE_SERVER|AFFINE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AppFlowy absolute - #241.
pub static JAVA_APPFLOWY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AppFlowy|appflowy|APPFLOWY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:APPFLOWY_URL|APPFLOWY_CLOUD|APPFLOWY_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mailcow absolute - #241.
pub static JAVA_MAILCOW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Mailcow|mailcow|MAILCOW_URL|MAILCOW_HOSTNAME)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MAILCOW_URL|MAILCOW_HOSTNAME|MAILCOW_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Zammad helpdesk absolute - #241.
pub static JAVA_ZAMMAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Zammad|zammad|ZAMMAD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZAMMAD_URL|ZAMMAD_HTTP_TYPE|ZAMMAD_FQDN)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FreeScout helpdesk absolute - #241.
pub static JAVA_FREESCOUT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FreeScout|freescout|FREESCOUT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FREESCOUT_URL|FREESCOUT_APP_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// PhotoPrism absolute - #242.
pub static JAVA_PHOTOPRISM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PhotoPrism|photoprism|PHOTOPRISM_URL|PHOTOPRISM_SITE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PHOTOPRISM_URL|PHOTOPRISM_SITE_URL|PHOTOPRISM_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Immich photo absolute - #242.
pub static JAVA_IMMICH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Immich|immich|IMMICH_URL|IMMICH_SERVER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:IMMICH_URL|IMMICH_SERVER_URL|IMMICH_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Lychee photo absolute - #242.
pub static JAVA_LYCHEE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Lychee|lychee|LYCHEE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LYCHEE_URL|LYCHEE_BASE|LYCHEE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Piwigo gallery absolute - #242.
pub static JAVA_PIWIGO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Piwigo|piwigo|PIWIGO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PIWIGO_URL|PIWIGO_BASE|PIWIGO_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Chevereto image host absolute - #242.
pub static JAVA_CHEVERETO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Chevereto|chevereto|CHEVERETO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CHEVERETO_URL|CHEVERETO_API|CHEVERETO_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FileBrowser absolute - #242.
pub static JAVA_FILEBROWSER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FileBrowser|filebrowser|FILEBROWSER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FILEBROWSER_URL|FILEBROWSER_BASE|FB_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Cloudreve absolute - #242.
pub static JAVA_CLOUDREVE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Cloudreve|cloudreve|CLOUDREVE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CLOUDREVE_URL|CLOUDREVE_SITE|CLOUDREVE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AList file list absolute - #242.
pub static JAVA_ALIST_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bAList\b|alist|ALIST_URL|ALIST_SITE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ALIST_URL|ALIST_SITE_URL|ALIST_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Stirling-PDF absolute - #243.
pub static JAVA_STIRLING_PDF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Stirling-PDF|StirlingPDF|stirling-pdf|STIRLING_PDF_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:STIRLING_PDF_URL|STIRLINGPDF_URL|STIRLING_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Documenso signing absolute - #243.
pub static JAVA_DOCUMENSO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Documenso|documenso|DOCUMENSO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOCUMENSO_URL|DOCUMENSO_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// PaperMerge DMS absolute - #243.
pub static JAVA_PAPERMERGE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PaperMerge|papermerge|PAPERMERGE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PAPERMERGE_URL|PAPERMERGE_API|PAPERMERGE_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mayan EDMS absolute - #243.
pub static JAVA_MAYAN_EDMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MayanEDMS|mayan-edms|Mayan|MAYAN_EDMS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MAYAN_EDMS_URL|MAYAN_URL|MAYAN_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Nuxeo content platform absolute - #243.
pub static JAVA_NUXEO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Nuxeo|nuxeo|NUXEO_URL|nuxeo\.url)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NUXEO_URL|NUXEO_SERVER|nuxeo\.url)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Apache Tika absolute - #243.
pub static JAVA_TIKA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ApacheTika|\bTika\b|tika-server|TIKA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TIKA_URL|TIKA_SERVER|TIKA_ENDPOINT)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OCRmyPDF absolute - #243.
pub static JAVA_OCRMYPDF_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OCRmyPDF|ocrmypdf|OCRMYPDF_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OCRMYPDF_URL|OCR_MY_PDF_URL|OCRMYPDF_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// JODConverter absolute - #243.
pub static JAVA_JODCONVERTER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JODConverter|jodconverter|JODCONVERTER_URL|office\.home)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JODCONVERTER_URL|JOD_CONVERTER_URL|OFFICE_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Jellyfin media absolute - #244.
pub static JAVA_JELLYFIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jellyfin|jellyfin|JELLYFIN_URL|JELLYFIN_HOST)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JELLYFIN_URL|JELLYFIN_HOST|JELLYFIN_BASEURL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Emby media absolute - #244.
pub static JAVA_EMBY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bEmby\b|emby|EMBY_URL|EMBY_SERVER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:EMBY_URL|EMBY_SERVER|EMBY_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Plex media absolute - #244.
pub static JAVA_PLEX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bPlex\b|plex|PLEX_URL|PLEX_SERVER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PLEX_URL|PLEX_SERVER|PLEX_BASEURL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Navidrome music absolute - #244.
pub static JAVA_NAVIDROME_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Navidrome|navidrome|NAVIDROME_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NAVIDROME_URL|NAVIDROME_BASE|ND_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Airsonic music absolute - #244.
pub static JAVA_AIRSONIC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Airsonic|airsonic|AIRSONIC_URL|Subsonic)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:AIRSONIC_URL|SUBSONIC_URL|AIRSONIC_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Audiobookshelf absolute - #244.
pub static JAVA_AUDIOBOOKSHELF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Audiobookshelf|audiobookshelf|AUDIOBOOKSHELF_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:AUDIOBOOKSHELF_URL|ABS_URL|AUDIOBOOKSHELF_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// PeerTube absolute - #244.
pub static JAVA_PEERTUBE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PeerTube|peertube|PEERTUBE_URL|PEERTUBE_WEBSERVER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PEERTUBE_URL|PEERTUBE_WEBSERVER_HOSTNAME|PT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Owncast streaming absolute - #244.
pub static JAVA_OWNCAST_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Owncast|owncast|OWNCAST_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OWNCAST_URL|OWNCAST_HOST|OWNCAST_STREAM)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Home Assistant absolute - #245.
pub static JAVA_HOMEASSISTANT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HomeAssistant|homeassistant|home-assistant|HASS_URL|HA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HASS_URL|HA_URL|HOMEASSISTANT_URL|HOME_ASSISTANT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// openHAB absolute - #245.
pub static JAVA_OPENHAB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:openHAB|OpenHAB|openhab|OPENHAB_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENHAB_URL|OPENHAB_HOST|OH_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Domoticz absolute - #245.
pub static JAVA_DOMOTICZ_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Domoticz|domoticz|DOMOTICZ_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOMOTICZ_URL|DOMOTICZ_HOST|DOMOTICZ_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ioBroker absolute - #245.
pub static JAVA_IOBROKER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ioBroker|iobroker|IOBROKER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:IOBROKER_URL|IOBROKER_HOST|IOB_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ESPHome absolute - #245.
pub static JAVA_ESPHOME_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ESPHome|esphome|ESPHOME_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ESPHOME_URL|ESPHOME_DASHBOARD|ESPHOME_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Zigbee2MQTT absolute - #245.
pub static JAVA_ZIGBEE2MQTT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Zigbee2MQTT|zigbee2mqtt|Z2M_URL|ZIGBEE2MQTT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZIGBEE2MQTT_URL|Z2M_URL|ZIGBEE2MQTT_FRONTEND)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Z-Wave JS UI absolute - #245.
pub static JAVA_ZWAVEJS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ZWaveJS|zwave-js|zwavejs|ZWAVE_JS_URL|ZWaveJSUI)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZWAVE_JS_URL|ZWAVEJS_URL|ZWAVEJS_UI)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Frigate NVR absolute - #245.
pub static JAVA_FRIGATE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Frigate|frigate|FRIGATE_URL|FRIGATE_BASE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FRIGATE_URL|FRIGATE_BASE_URL|FRIGATE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AdGuard Home absolute - #246.
pub static JAVA_ADGUARD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AdGuard|adguard|ADGUARD_URL|AdGuardHome)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ADGUARD_URL|ADGUARD_HOME|ADG_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Pi-hole absolute - #246.
pub static JAVA_PIHOLE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pi-hole|PiHole|pihole|PIHOLE_URL|PI_HOLE)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PIHOLE_URL|PI_HOLE_URL|PIHOLE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Technitium DNS absolute - #246.
pub static JAVA_TECHNITIUM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Technitium|technitium|TECHNITIUM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TECHNITIUM_URL|TECHNITIUM_DNS|TDNS_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Blocky DNS absolute - #246.
pub static JAVA_BLOCKY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bBlocky\b|blocky|BLOCKY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BLOCKY_URL|BLOCKY_API|BLOCKY_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// PowerDNS absolute - #246.
pub static JAVA_POWERDNS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PowerDNS|powerdns|POWERDNS_URL|pdns)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:POWERDNS_URL|PDNS_URL|PDNS_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// CoreDNS absolute - #246.
pub static JAVA_COREDNS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CoreDNS|coredns|COREDNS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:COREDNS_URL|COREDNS_API|COREDNS_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// NextDNS absolute - #246.
pub static JAVA_NEXTDNS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NextDNS|nextdns|NEXTDNS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NEXTDNS_URL|NEXTDNS_API|NEXTDNS_ENDPOINT)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Control D absolute - #246.
pub static JAVA_CONTROLD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ControlD|Control D|controld|CONTROLD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CONTROLD_URL|CONTROL_D_URL|CONTROLD_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Sonarr absolute - #247.
pub static JAVA_SONARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Sonarr|sonarr|SONARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SONARR_URL|SONARR_HOST|SONARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Radarr absolute - #247.
pub static JAVA_RADARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Radarr|radarr|RADARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RADARR_URL|RADARR_HOST|RADARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Lidarr absolute - #247.
pub static JAVA_LIDARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Lidarr|lidarr|LIDARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LIDARR_URL|LIDARR_HOST|LIDARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Readarr absolute - #247.
pub static JAVA_READARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Readarr|readarr|READARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:READARR_URL|READARR_HOST|READARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Prowlarr absolute - #247.
pub static JAVA_PROWLARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Prowlarr|prowlarr|PROWLARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PROWLARR_URL|PROWLARR_HOST|PROWLARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Bazarr absolute - #247.
pub static JAVA_BAZARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Bazarr|bazarr|BAZARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BAZARR_URL|BAZARR_HOST|BAZARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Overseerr absolute - #247.
pub static JAVA_OVERSEERR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Overseerr|overseerr|OVERSEERR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OVERSEERR_URL|OVERSEERR_HOST|OVERSEERR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Jellyseerr absolute - #247.
pub static JAVA_JELLYSEERR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jellyseerr|jellyseerr|JELLYSEERR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JELLYSEERR_URL|JELLYSEERR_HOST|JELLYSEERR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// qBittorrent absolute - #248.
pub static JAVA_QBITTORRENT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:qBittorrent|qbittorrent|QBITTORRENT_URL|QBIT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:QBITTORRENT_URL|QBIT_URL|QB_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Transmission absolute - #248.
pub static JAVA_TRANSMISSION_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Transmission|transmission|TRANSMISSION_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TRANSMISSION_URL|TRANSMISSION_HOST|TRANSMISSION_RPC)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Deluge absolute - #248.
pub static JAVA_DELUGE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bDeluge\b|deluge|DELUGE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DELUGE_URL|DELUGE_WEB|DELUGE_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SABnzbd absolute - #248.
pub static JAVA_SABNZBD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SABnzbd|sabnzbd|SABNZBD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SABNZBD_URL|SAB_URL|SABNZBD_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// NZBGet absolute - #248.
pub static JAVA_NZBGET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NZBGet|nzbget|NZBGET_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NZBGET_URL|NZBGET_HOST|NZBGET_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Jackett absolute - #248.
pub static JAVA_JACKETT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jackett|jackett|JACKETT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JACKETT_URL|JACKETT_HOST|JACKETT_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FlareSolverr absolute - #248.
pub static JAVA_FLARESOLVERR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FlareSolverr|flaresolverr|FLARESOLVERR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FLARESOLVERR_URL|FLARE_SOLVERR_URL|FLARESOLVERR_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Unpackerr absolute - #248.
pub static JAVA_UNPACKERR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Unpackerr|unpackerr|UNPACKERR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:UNPACKERR_URL|UNPACKERR_HOST|UNPACKERR_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Calibre-Web absolute - #249.
pub static JAVA_CALIBRE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Calibre-Web|CalibreWeb|calibre-web|CALIBRE_URL|CALIBREWEB_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CALIBRE_URL|CALIBREWEB_URL|CALIBRE_WEB_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Komga comics absolute - #249.
pub static JAVA_KOMGA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bKomga\b|komga|KOMGA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KOMGA_URL|KOMGA_HOST|KOMGA_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kavita library absolute - #249.
pub static JAVA_KAVITA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bKavita\b|kavita|KAVITA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KAVITA_URL|KAVITA_HOST|KAVITA_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// LazyLibrarian absolute - #249.
pub static JAVA_LAZYLIBRARIAN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LazyLibrarian|lazylibrarian|LAZYLIBRARIAN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LAZYLIBRARIAN_URL|LAZY_LIBRARIAN_URL|LL_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mylar absolute - #249.
pub static JAVA_MYLAR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bMylar\b|mylar3|MYLAR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MYLAR_URL|MYLAR_HOST|MYLAR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Ombi absolute - #249.
pub static JAVA_OMBI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bOmbi\b|ombi|OMBI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OMBI_URL|OMBI_HOST|OMBI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Tautulli absolute - #249.
pub static JAVA_TAUTULLI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Tautulli|tautulli|TAUTULLI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TAUTULLI_URL|TAUTULLI_HOST|TAUTULLI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Recyclarr absolute - #249.
pub static JAVA_RECYCLARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Recyclarr|recyclarr|RECYCLARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RECYCLARR_URL|RECYCLARR_HOST|RECYCLARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Snipe-IT asset absolute - #250.
pub static JAVA_SNIPEIT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Snipe-IT|SnipeIT|snipe-it|SNIPEIT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SNIPEIT_URL|SNIPE_IT_URL|SNIPEIT_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// GLPI ITSM absolute - #250.
pub static JAVA_GLPI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bGLPI\b|glpi|GLPI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GLPI_URL|GLPI_HOST|GLPI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// NetBox DCIM/IPAM absolute - #250.
pub static JAVA_NETBOX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bNetBox\b|netbox|NETBOX_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NETBOX_URL|NETBOX_HOST|NETBOX_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// phpIPAM absolute - #250.
pub static JAVA_PHPIPAM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:phpIPAM|phpipam|PHPIPAM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PHPIPAM_URL|PHPIPAM_HOST|PHP_IPAM_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Dashy dashboard absolute - #250.
pub static JAVA_DASHY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bDashy\b|dashy|DASHY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DASHY_URL|DASHY_HOST|DASHY_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Homer dashboard absolute - #250.
pub static JAVA_HOMER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bHomer\b|homer-dashboard|HOMER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HOMER_URL|HOMER_HOST|HOMER_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Gatus status absolute - #250.
pub static JAVA_GATUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bGatus\b|gatus|GATUS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GATUS_URL|GATUS_HOST|GATUS_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Healthchecks absolute - #250.
pub static JAVA_HEALTHCHECKS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Healthchecks|healthchecks|HEALTHCHECKS_URL|healthchecks\.io)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HEALTHCHECKS_URL|HEALTHCHECKS_HOST|HC_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// LibreNMS absolute - #251.
pub static JAVA_LIBRENMS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LibreNMS|librenms|LIBRENMS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LIBRENMS_URL|LIBRENMS_HOST|LIBRE_NMS_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Checkmk absolute - #251.
pub static JAVA_CHECKMK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Checkmk|checkmk|CHECKMK_URL|Check_MK)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CHECKMK_URL|CHECK_MK_URL|CHECKMK_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Observium absolute - #251.
pub static JAVA_OBSERVIUM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Observium|observium|OBSERVIUM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OBSERVIUM_URL|OBSERVIUM_HOST|OBSERVIUM_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SmokePing absolute - #251.
pub static JAVA_SMOKEPING_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SmokePing|smokeping|SMOKEPING_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SMOKEPING_URL|SMOKEPING_HOST|SMOKE_PING_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Oxidized absolute - #251.
pub static JAVA_OXIDIZED_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Oxidized|oxidized|OXIDIZED_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OXIDIZED_URL|OXIDIZED_HOST|OXIDIZED_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Netdisco absolute - #251.
pub static JAVA_NETDISCO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Netdisco|netdisco|NETDISCO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NETDISCO_URL|NETDISCO_HOST|NETDISCO_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// RackTables absolute - #251.
pub static JAVA_RACKTABLES_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RackTables|racktables|RACKTABLES_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RACKTABLES_URL|RACKTABLES_HOST|RACK_TABLES_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Ralph CMDB absolute - #251.
pub static JAVA_RALPH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RalphCMDB|ralph-ng|RALPH_URL|\bRalph\b)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RALPH_URL|RALPH_HOST|RALPH_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Ansible Semaphore absolute - #252.
pub static JAVA_SEMAPHORE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AnsibleSemaphore|ansible-semaphore|SEMAPHORE_URL|\bSemaphore\b)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SEMAPHORE_URL|SEMAPHORE_HOST|SEMAPHORE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Rundeck absolute - #252.
pub static JAVA_RUNDECK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Rundeck|rundeck|RUNDECK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RUNDECK_URL|RUNDECK_HOST|RUNDECK_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AWX / Ansible Tower absolute - #252.
pub static JAVA_AWX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bAWX\b|ansible-tower|AnsibleTower|AWX_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:AWX_URL|AWX_HOST|TOWER_URL|ANSIBLE_TOWER_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Dozzle docker logs absolute - #252.
pub static JAVA_DOZZLE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dozzle|dozzle|DOZZLE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOZZLE_URL|DOZZLE_HOST|DOZZLE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Beszel monitoring absolute - #252.
pub static JAVA_BESZEL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Beszel|beszel|BESZEL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BESZEL_URL|BESZEL_HOST|BESZEL_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Scrutiny disk health absolute - #252.
pub static JAVA_SCRUTINY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Scrutiny|scrutiny|SCRUTINY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SCRUTINY_URL|SCRUTINY_HOST|SCRUTINY_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Changedetection absolute - #252.
pub static JAVA_CHANGEDETECTION_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:changedetection\.io|ChangeDetection|changedetection|CHANGEDETECTION_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CHANGEDETECTION_URL|CHANGE_DETECTION_URL|CDIO_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Huginn automation absolute - #252.
pub static JAVA_HUGINN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Huginn|huginn|HUGINN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HUGINN_URL|HUGINN_HOST|HUGINN_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// TrueNAS absolute - #253.
pub static JAVA_TRUENAS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TrueNAS|truenas|TRUENAS_URL|TrueNAS-SCALE)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TRUENAS_URL|TRUENAS_HOST|TRUENAS_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Unraid absolute - #253.
pub static JAVA_UNRAID_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Unraid|unraid|UNRAID_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:UNRAID_URL|UNRAID_HOST|UNRAID_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenMediaVault absolute - #253.
pub static JAVA_OPENMEDIAVAULT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenMediaVault|openmediavault|OMV|omv-extras|OPENMEDIAVAULT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENMEDIAVAULT_URL|OMV_URL|OMV_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FreeNAS absolute complement - #253.
pub static JAVA_FREENAS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FreeNAS|freenas|FREENAS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FREENAS_URL|FREENAS_HOST|FREENAS_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Proxmox Backup Server absolute - #253.
pub static JAVA_PBS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ProxmoxBackup|proxmox-backup|PBS_URL|pbs\.proxmox)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PBS_URL|PROXMOX_BACKUP_URL|PBS_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Xen Orchestra absolute - #253.
pub static JAVA_XOA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:XenOrchestra|xen-orchestra|XOA_URL|\bXOA\b)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:XOA_URL|XEN_ORCHESTRA_URL|XOA_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Starwinds / StarWind VSAN UI absolute - #253.
pub static JAVA_STARWIND_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:StarWind|starwind|STARWIND_URL|Starwinds)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:STARWIND_URL|STARWIND_HOST|STARWINDS_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenMedia / Rockstor absolute - #253.
pub static JAVA_ROCKSTOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Rockstor|rockstor|ROCKSTOR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ROCKSTOR_URL|ROCKSTOR_HOST|ROCKSTOR_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenWrt absolute - #254.
pub static JAVA_OPENWRT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenWrt|openwrt|OPENWRT_URL|LuCI)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENWRT_URL|OPENWRT_HOST|LUCI_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OPNsense absolute - #254.
pub static JAVA_OPNSENSE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OPNsense|opnsense|OPNSENSE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPNSENSE_URL|OPNSENSE_HOST|OPNSENSE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// pfSense absolute - #254.
pub static JAVA_PFSENSE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:pfSense|pfsense|PFSENSE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PFSENSE_URL|PFSENSE_HOST|PFSENSE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MikroTik RouterOS absolute - #254.
pub static JAVA_MIKROTIK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MikroTik|mikrotik|RouterOS|routeros|MIKROTIK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MIKROTIK_URL|MIKROTIK_HOST|ROUTEROS_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// UniFi controller absolute - #254.
pub static JAVA_UNIFI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:UniFi|unifi|UNIFI_URL|Ubiquiti)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:UNIFI_URL|UNIFI_HOST|UNIFI_CONTROLLER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// TP-Link Omada absolute - #254.
pub static JAVA_OMADA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Omada|omada|OMADA_URL|OmadaController)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OMADA_URL|OMADA_HOST|OMADA_CONTROLLER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// VyOS absolute - #254.
pub static JAVA_VYOS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:VyOS|vyos|VYOS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:VYOS_URL|VYOS_HOST|VYOS_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// IPFire absolute - #254.
pub static JAVA_IPFIRE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:IPFire|ipfire|IPFIRE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:IPFIRE_URL|IPFIRE_HOST|IPFIRE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FreeIPA absolute - #255.
pub static JAVA_FREEIPA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FreeIPA|freeipa|FREEIPA_URL|ipa\.demo)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FREEIPA_URL|FREEIPA_HOST|IPA_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Zimbra absolute - #255.
pub static JAVA_ZIMBRA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Zimbra|zimbra|ZIMBRA_URL|zimbraMail)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZIMBRA_URL|ZIMBRA_HOST|ZIMBRA_SOAP)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// iRedMail absolute - #255.
pub static JAVA_IREDMAIL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:iRedMail|iredmail|IREDMAIL_URL|iRedAdmin)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:IREDMAIL_URL|IREDADMIN_URL|IREDMAIL_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mail-in-a-Box absolute - #255.
pub static JAVA_MAILINABOX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Mail-in-a-Box|mailinabox|MAILINABOX_URL|mail-in-a-box)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MAILINABOX_URL|MIAB_URL|MAIL_IN_A_BOX_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SOGo groupware absolute - #255.
pub static JAVA_SOGO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bSOGo\b|sogo|SOGO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SOGO_URL|SOGO_HOST|SOGO_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// PostfixAdmin absolute - #255.
pub static JAVA_POSTFIXADMIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PostfixAdmin|postfixadmin|POSTFIXADMIN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:POSTFIXADMIN_URL|POSTFIX_ADMIN_URL|PFA_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Stalwart mail absolute - #255.
pub static JAVA_STALWART_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Stalwart|stalwart|STALWART_URL|stalwart-mail)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:STALWART_URL|STALWART_HOST|STALWART_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Roundcube absolute - #255.
pub static JAVA_ROUNDCUBE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Roundcube|roundcube|ROUNDCUBE_URL|roundcubemail)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ROUNDCUBE_URL|ROUNDCUBE_HOST|RCMAIL_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SoftEther VPN absolute - #256.
pub static JAVA_SOFTETHER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SoftEther|softether|SOFTETHER_URL|SoftEtherVPN)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SOFTETHER_URL|SOFTETHER_HOST|SE_VPN_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenVPN Access Server absolute - #256.
pub static JAVA_OPENVPN_AS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenVPN-AS|OpenVPNAS|openvpn-as|OPENVPN_AS_URL|OpenVPN Access Server)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENVPN_AS_URL|OPENVPN_AS_HOST|OVPN_AS_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Pritunl absolute - #256.
pub static JAVA_PRITUNL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pritunl|pritunl|PRITUNL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PRITUNL_URL|PRITUNL_HOST|PRITUNL_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// wg-easy WireGuard UI absolute - #256.
pub static JAVA_WGEASY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:wg-easy|wgeasy|WG_EASY|WGEASY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WGEASY_URL|WG_EASY_URL|WGEASY_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenConnect ocserv absolute - #256.
pub static JAVA_OCSERV_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ocserv|OpenConnect|openconnect|OCSERV_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OCSERV_URL|OCSERV_HOST|OPENCONNECT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// strongSwan absolute - #256.
pub static JAVA_STRONGSWAN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:strongSwan|strongswan|STRONGSWAN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:STRONGSWAN_URL|STRONGSWAN_HOST|STRONG_SWAN_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Marzban panel absolute - #256.
pub static JAVA_MARZBAN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Marzban|marzban|MARZBAN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MARZBAN_URL|MARZBAN_HOST|MARZBAN_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// 3x-ui / x-ui panel absolute - #256.
pub static JAVA_XUI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:3x-ui|3X-UI|x-ui|X-UI|XUI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:XUI_URL|X_UI_URL|THREE_X_UI_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MeshCentral absolute - #257.
pub static JAVA_MESHCENTRAL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MeshCentral|meshcentral|MESHCENTRAL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MESHCENTRAL_URL|MESHCENTRAL_HOST|MESH_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AnyDesk absolute - #257.
pub static JAVA_ANYDESK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AnyDesk|anydesk|ANYDESK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ANYDESK_URL|ANYDESK_HOST|ANYDESK_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// TeamViewer absolute - #257.
pub static JAVA_TEAMVIEWER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TeamViewer|teamviewer|TEAMVIEWER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TEAMVIEWER_URL|TEAMVIEWER_HOST|TV_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// NoMachine absolute - #257.
pub static JAVA_NOMACHINE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NoMachine|nomachine|NOMACHINE_URL|NX\b)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NOMACHINE_URL|NOMACHINE_HOST|NX_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Foreman absolute - #257.
pub static JAVA_FOREMAN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Foreman|foreman|FOREMAN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FOREMAN_URL|FOREMAN_HOST|FOREMAN_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Katello absolute - #257.
pub static JAVA_KATELLO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Katello|katello|KATELLO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KATELLO_URL|KATELLO_HOST|KATELLO_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Uyuni absolute - #257.
pub static JAVA_UYUNI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Uyuni|uyuni|UYUNI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:UYUNI_URL|UYUNI_HOST|UYUNI_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SaltStack absolute - #257.
pub static JAVA_SALTSTACK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SaltStack|saltstack|SALTSTACK_URL|salt-master|SaltMaster)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SALTSTACK_URL|SALT_URL|SALT_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// pgAdmin absolute - #258.
pub static JAVA_PGADMIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:pgAdmin|pgadmin4|pgAdmin4|PGADMIN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PGADMIN_URL|PGADMIN_HOST|PGADMIN4_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mongo Express absolute - #258.
pub static JAVA_MONGOEXPRESS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MongoExpress|mongo-express|MONGO_EXPRESS|MONGOEXPRESS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MONGOEXPRESS_URL|MONGO_EXPRESS_URL|ME_CONFIG_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// RedisInsight absolute - #258.
pub static JAVA_REDISINSIGHT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RedisInsight|redisinsight|REDISINSIGHT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:REDISINSIGHT_URL|REDIS_INSIGHT_URL|RI_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Redis Commander absolute - #258.
pub static JAVA_REDISCOMMANDER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RedisCommander|redis-commander|REDIS_COMMANDER|REDISCOMMANDER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:REDISCOMMANDER_URL|REDIS_COMMANDER_URL|RC_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Flame dashboard absolute - #258.
pub static JAVA_FLAME_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bFlame\b|flame-dashboard|FLAME_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FLAME_URL|FLAME_HOST|FLAME_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Fenrus dashboard absolute - #258.
pub static JAVA_FENRUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Fenrus|fenrus|FENRUS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FENRUS_URL|FENRUS_HOST|FENRUS_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Organizr absolute - #258.
pub static JAVA_ORGANIZR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Organizr|organizr|ORGANIZR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ORGANIZR_URL|ORGANIZR_HOST|ORGANIZR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Nginx Proxy Manager absolute - #258.
pub static JAVA_NPM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NginxProxyManager|nginx-proxy-manager|NGINX_PROXY_MANAGER|NPM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NPM_URL|NGINX_PROXY_MANAGER_URL|NPM_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// LLDAP absolute - #259.
pub static JAVA_LLDAP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bLLDAP\b|lldap|LLDAP_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LLDAP_URL|LLDAP_HOST|LLDAP_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kanidm absolute - #259.
pub static JAVA_KANIDM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kanidm|kanidm|KANIDM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KANIDM_URL|KANIDM_HOST|KANIDM_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Pocket-ID absolute - #259.
pub static JAVA_POCKETID_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pocket-ID|PocketID|pocket-id|POCKETID_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:POCKETID_URL|POCKET_ID_URL|POCKETID_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// oauth2-proxy absolute - #259.
pub static JAVA_OAUTH2PROXY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:oauth2-proxy|oauth2_proxy|OAUTH2_PROXY|OAUTH2PROXY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OAUTH2PROXY_URL|OAUTH2_PROXY_URL|OAUTH2_PROXY_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Tinyauth absolute - #259.
pub static JAVA_TINYAUTH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Tinyauth|tinyauth|TINYAUTH_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TINYAUTH_URL|TINYAUTH_HOST|TINYAUTH_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Defguard absolute - #259.
pub static JAVA_DEFGUARD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Defguard|defguard|DEFGUARD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DEFGUARD_URL|DEFGUARD_HOST|DEFGUARD_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Pangolin absolute - #259.
pub static JAVA_PANGOLIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pangolin|pangolin|PANGOLIN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PANGOLIN_URL|PANGOLIN_HOST|PANGOLIN_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// WireGuard UI absolute - #259.
pub static JAVA_WIREGUARDUI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WireGuard-UI|WireGuardUI|wireguard-ui|WIREGUARD_UI|WGUI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WIREGUARD_UI_URL|WGUI_URL|WIREGUARDUI_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SFTPGo absolute - #260.
pub static JAVA_SFTPGO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SFTPGo|sftpgo|SFTPGO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SFTPGO_URL|SFTPGO_HOST|SFTPGO_WEB)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FileRun absolute - #260.
pub static JAVA_FILERUN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FileRun|filerun|FILERUN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FILERUN_URL|FILERUN_HOST|FILERUN_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ownCloud absolute - #260.
pub static JAVA_OWNCLOUD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ownCloud|owncloud|OWNCLOUD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OWNCLOUD_URL|OWNCLOUD_HOST|OWNCLOUD_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Nextcloud absolute - #260.
pub static JAVA_NEXTCLOUD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Nextcloud|nextcloud|NEXTCLOUD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NEXTCLOUD_URL|NEXTCLOUD_HOST|NEXTCLOUD_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Seafile absolute - #260.
pub static JAVA_SEAFILE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Seafile|seafile|SEAFILE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SEAFILE_URL|SEAFILE_HOST|SEAFILE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Syncthing absolute - #260.
pub static JAVA_SYNCTHING_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Syncthing|syncthing|SYNCTHING_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SYNCTHING_URL|SYNCTHING_HOST|SYNCTHING_GUI)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MinIO Console absolute - #260.
pub static JAVA_MINIO_CONSOLE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MinIO Console|minio-console|MINIO_CONSOLE|MINIO_BROWSER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MINIO_CONSOLE_URL|MINIO_BROWSER_URL|MINIO_CONSOLE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// UrBackup absolute - #260.
pub static JAVA_URBACKUP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:UrBackup|urbackup|URBACKUP_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:URBACKUP_URL|URBACKUP_HOST|URBACKUP_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Docmost absolute - #261.
pub static JAVA_DOCMOST_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Docmost|docmost|DOCMOST_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOCMOST_URL|DOCMOST_HOST|DOCMOST_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Joplin Server absolute - #261.
pub static JAVA_JOPLIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Joplin|joplin|JOPLIN_URL|JoplinServer)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JOPLIN_URL|JOPLIN_HOST|JOPLIN_SERVER_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Trilium Notes absolute - #261.
pub static JAVA_TRILIUM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Trilium|trilium|TRILIUM_URL|TriliumNotes)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TRILIUM_URL|TRILIUM_HOST|TRILIUM_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Logseq absolute - #261.
pub static JAVA_LOGSEQ_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Logseq|logseq|LOGSEQ_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LOGSEQ_URL|LOGSEQ_HOST|LOGSEQ_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Standard Notes absolute - #261.
pub static JAVA_STANDARDNOTES_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:StandardNotes|standardnotes|STANDARD_NOTES|STANDARDNOTES_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:STANDARDNOTES_URL|STANDARD_NOTES_URL|SN_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Memos absolute - #261.
pub static JAVA_MEMOS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bMemos\b|usememos|MEMOS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MEMOS_URL|MEMOS_HOST|MEMOS_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SiYuan absolute - #261.
pub static JAVA_SIYUAN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SiYuan|siyuan|SIYUAN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SIYUAN_URL|SIYUAN_HOST|SIYUAN_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SilverBullet absolute - #261.
pub static JAVA_SILVERBULLET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SilverBullet|silverbullet|SILVERBULLET_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SILVERBULLET_URL|SILVER_BULLET_URL|SB_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Gotify absolute - #262.
pub static JAVA_GOTIFY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Gotify|gotify|GOTIFY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GOTIFY_URL|GOTIFY_HOST|GOTIFY_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ntfy absolute - #262.
pub static JAVA_NTFY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bntfy\b|ntfy\.sh|NTFY_URL|NTFY_BASE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NTFY_URL|NTFY_BASE_URL|NTFY_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Revolt absolute - #262.
pub static JAVA_REVOLT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Revolt|revolt\.chat|REVOLT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:REVOLT_URL|REVOLT_HOST|REVOLT_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Matrix Synapse absolute - #262.
pub static JAVA_SYNAPSE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Synapse|matrix-synapse|SYNAPSE_URL|SYNAPSE_SERVER_NAME)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SYNAPSE_URL|SYNAPSE_PUBLIC_BASEURL|MATRIX_SERVER_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Dendrite absolute - #262.
pub static JAVA_DENDRITE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dendrite|dendrite|DENDRITE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DENDRITE_URL|DENDRITE_HOST|DENDRITE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// BigBlueButton absolute - #262.
pub static JAVA_BBB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:BigBlueButton|bigbluebutton|BBB_URL|BBB_SERVER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BBB_URL|BBB_SERVER_URL|BIGBLUEBUTTON_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Janus Gateway absolute - #262.
pub static JAVA_JANUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JanusGateway|janus-gateway|JANUS_URL|\bJanus\b)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JANUS_URL|JANUS_GATEWAY_URL|JANUS_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MediaSoup absolute - #262.
pub static JAVA_MEDIASOUP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MediaSoup|mediasoup|MEDIASOUP_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MEDIASOUP_URL|MEDIASOUP_HOST|MEDIASOUP_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenProject absolute - #263.
pub static JAVA_OPENPROJECT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenProject|openproject|OPENPROJECT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENPROJECT_URL|OPENPROJECT_HOST|OPENPROJECT_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Taiga absolute - #263.
pub static JAVA_TAIGA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Taiga|taiga\.io|TAIGA_URL|TAIGA_API)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TAIGA_URL|TAIGA_HOST|TAIGA_API_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Focalboard absolute - #263.
pub static JAVA_FOCALBOARD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Focalboard|focalboard|FOCALBOARD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FOCALBOARD_URL|FOCALBOARD_HOST|FOCALBOARD_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Vikunja absolute - #263.
pub static JAVA_VIKUNJA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Vikunja|vikunja|VIKUNJA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:VIKUNJA_URL|VIKUNJA_HOST|VIKUNJA_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Redmine absolute - #263.
pub static JAVA_REDMINE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Redmine|redmine|REDMINE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:REDMINE_URL|REDMINE_HOST|REDMINE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// YouTrack absolute - #263.
pub static JAVA_YOUTRACK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:YouTrack|youtrack|YOUTRACK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:YOUTRACK_URL|YOUTRACK_HOST|YOUTRACK_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Infisical absolute - #263.
pub static JAVA_INFISICAL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Infisical|infisical|INFISICAL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:INFISICAL_URL|INFISICAL_HOST|INFISICAL_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Budibase absolute - #263.
pub static JAVA_BUDIBASE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Budibase|budibase|BUDIBASE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BUDIBASE_URL|BUDIBASE_HOST|BUDIBASE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Open WebUI absolute - #264.
pub static JAVA_OPENWEBUI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenWebUI|open-webui|OPEN_WEBUI|OPENWEBUI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENWEBUI_URL|OPEN_WEBUI_URL|WEBUI_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// AnythingLLM absolute - #264.
pub static JAVA_ANYTHINGLLM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AnythingLLM|anythingllm|ANYTHINGLLM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ANYTHINGLLM_URL|ANYTHING_LLM_URL|ANYTHINGLLM_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// LiteLLM absolute - #264.
pub static JAVA_LITELLM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LiteLLM|litellm|LITELLM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LITELLM_URL|LITELLM_HOST|LITELLM_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Langfuse absolute - #264.
pub static JAVA_LANGFUSE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Langfuse|langfuse|LANGFUSE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LANGFUSE_URL|LANGFUSE_HOST|LANGFUSE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Helicone absolute - #264.
pub static JAVA_HELICONE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Helicone|helicone|HELICONE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HELICONE_URL|HELICONE_HOST|HELICONE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Arize Phoenix absolute - #264.
pub static JAVA_PHOENIX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ArizePhoenix|arize-phoenix|PHOENIX_URL|\bPhoenix\b)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PHOENIX_URL|PHOENIX_HOST|ARIZE_PHOENIX_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Outline absolute - #264.
pub static JAVA_OUTLINE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Outline|getoutline|OUTLINE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OUTLINE_URL|OUTLINE_HOST|OUTLINE_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Wiki.js absolute - #264.
pub static JAVA_WIKIJS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Wiki\.js|wikijs|WIKIJS_URL|WIKI_JS)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WIKIJS_URL|WIKI_JS_URL|WIKIJS_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Planka absolute - #265.
pub static JAVA_PLANKA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Planka|planka|PLANKA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PLANKA_URL|PLANKA_HOST|PLANKA_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Wekan absolute - #265.
pub static JAVA_WEKAN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Wekan|wekan|WEKAN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WEKAN_URL|WEKAN_HOST|WEKAN_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kanboard absolute - #265.
pub static JAVA_KANBOARD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kanboard|kanboard|KANBOARD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KANBOARD_URL|KANBOARD_HOST|KANBOARD_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Leantime absolute - #265.
pub static JAVA_LEANTIME_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Leantime|leantime|LEANTIME_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LEANTIME_URL|LEANTIME_HOST|LEANTIME_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Penpot absolute - #265.
pub static JAVA_PENPOT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Penpot|penpot|PENPOT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PENPOT_URL|PENPOT_HOST|PENPOT_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Excalidraw absolute - #265.
pub static JAVA_EXCALIDRAW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Excalidraw|excalidraw|EXCALIDRAW_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:EXCALIDRAW_URL|EXCALIDRAW_HOST|EXCALIDRAW_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Typesense absolute - #265.
pub static JAVA_TYPESENSE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Typesense|typesense|TYPESENSE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TYPESENSE_URL|TYPESENSE_HOST|TYPESENSE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Qdrant absolute - #265.
pub static JAVA_QDRANT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Qdrant|qdrant|QDRANT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:QDRANT_URL|QDRANT_HOST|QDRANT_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Weaviate absolute - #266.
pub static JAVA_WEAVIATE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Weaviate|weaviate|WEAVIATE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WEAVIATE_URL|WEAVIATE_HOST|WEAVIATE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Milvus absolute - #266.
pub static JAVA_MILVUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Milvus|milvus|MILVUS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MILVUS_URL|MILVUS_HOST|MILVUS_URI)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Supabase absolute - #266.
pub static JAVA_SUPABASE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Supabase|supabase|SUPABASE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SUPABASE_URL|SUPABASE_HOST|NEXT_PUBLIC_SUPABASE_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Directus absolute - #266.
pub static JAVA_DIRECTUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Directus|directus|DIRECTUS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DIRECTUS_URL|DIRECTUS_HOST|PUBLIC_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ToolJet absolute - #266.
pub static JAVA_TOOLJET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ToolJet|tooljet|TOOLJET_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TOOLJET_URL|TOOLJET_HOST|TOOLJET_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// GrowthBook absolute - #266.
pub static JAVA_GROWTHBOOK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:GrowthBook|growthbook|GROWTHBOOK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GROWTHBOOK_URL|GROWTHBOOK_HOST|GROWTHBOOK_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ConfigCat absolute - #266.
pub static JAVA_CONFIGCAT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ConfigCat|configcat|CONFIGCAT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CONFIGCAT_URL|CONFIGCAT_HOST|CONFIGCAT_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Grist absolute - #266.
pub static JAVA_GRIST_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Grist|getgrist|GRIST_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GRIST_URL|GRIST_HOST|GRIST_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mastodon absolute - #267.
pub static JAVA_MASTODON_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Mastodon|mastodon|MASTODON_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MASTODON_URL|MASTODON_HOST|MASTODON_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Misskey absolute - #267.
pub static JAVA_MISSKEY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Misskey|misskey|MISSKEY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MISSKEY_URL|MISSKEY_HOST|MISSKEY_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Pleroma absolute - #267.
pub static JAVA_PLEROMA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pleroma|pleroma|PLEROMA_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PLEROMA_URL|PLEROMA_HOST|PLEROMA_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// GoToSocial absolute - #267.
pub static JAVA_GOTOSOCIAL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:GoToSocial|gotosocial|GOTOSOCIAL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GOTOSOCIAL_URL|GOTOSOCIAL_HOST|GOTOSOCIAL_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Pixelfed absolute - #267.
pub static JAVA_PIXELFED_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pixelfed|pixelfed|PIXELFED_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PIXELFED_URL|PIXELFED_HOST|PIXELFED_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Rocket.Chat absolute - #267.
pub static JAVA_ROCKETCHAT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Rocket\.Chat|rocketchat|ROCKETCHAT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ROCKETCHAT_URL|ROCKETCHAT_HOST|ROOT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Element Web absolute - #267.
pub static JAVA_ELEMENTWEB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ElementWeb|element-web|ELEMENT_WEB_URL|ELEMENT_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ELEMENT_WEB_URL|ELEMENT_URL|ELEMENT_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// PrivateBin absolute - #267.
pub static JAVA_PRIVATEBIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PrivateBin|privatebin|PRIVATEBIN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PRIVATEBIN_URL|PRIVATEBIN_HOST|PRIVATEBIN_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Invidious absolute - #268.
pub static JAVA_INVIDIOUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Invidious|invidious|INVIDIOUS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:INVIDIOUS_URL|INVIDIOUS_HOST|INVIDIOUS_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Piped absolute - #268.
pub static JAVA_PIPED_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PipedFrontend|piped\.video|PIPED_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PIPED_URL|PIPED_HOST|PIPED_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SearXNG absolute - #268.
pub static JAVA_SEARXNG_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SearXNG|searxng|SEARXNG_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SEARXNG_URL|SEARXNG_HOST|SEARXNG_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// LibreTranslate absolute - #268.
pub static JAVA_LIBRETRANSLATE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LibreTranslate|libretranslate|LIBRETRANSLATE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LIBRETRANSLATE_URL|LIBRETRANSLATE_HOST|LT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// FreshRSS absolute - #268.
pub static JAVA_FRESHRSS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FreshRSS|freshrss|FRESHRSS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FRESHRSS_URL|FRESHRSS_HOST|FRESHRSS_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Miniflux absolute - #268.
pub static JAVA_MINIFLUX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Miniflux|miniflux|MINIFLUX_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MINIFLUX_URL|MINIFLUX_HOST|MINIFLUX_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// RSSHub absolute - #268.
pub static JAVA_RSSHUB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RSSHub|rsshub|RSSHUB_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RSSHUB_URL|RSSHUB_HOST|RSSHUB_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Tiny Tiny RSS absolute - #268.
pub static JAVA_TTRSS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TinyTinyRSS|tt-rss|TTRSS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TTRSS_URL|TTRSS_HOST|TTRSS_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Dolibarr absolute - #269.
pub static JAVA_DOLIBARR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dolibarr|dolibarr|DOLIBARR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOLIBARR_URL|DOLIBARR_HOST|DOLIBARR_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Akaunting absolute - #269.
pub static JAVA_AKAUNTING_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Akaunting|akaunting|AKAUNTING_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:AKAUNTING_URL|AKAUNTING_HOST|AKAUNTING_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kimai absolute - #269.
pub static JAVA_KIMAI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kimai|kimai|KIMAI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KIMAI_URL|KIMAI_HOST|KIMAI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OrangeHRM absolute - #269.
pub static JAVA_ORANGEHRM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OrangeHRM|orangehrm|ORANGEHRM_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ORANGEHRM_URL|ORANGEHRM_HOST|ORANGEHRM_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Firefly III absolute - #269.
pub static JAVA_FIREFLYIII_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FireflyIII|firefly-iii|FIREFLY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FIREFLY_URL|FIREFLY_HOST|FIREFLY_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Actual Budget absolute - #269.
pub static JAVA_ACTUALBUDGET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ActualBudget|actual-server|ACTUAL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ACTUAL_URL|ACTUAL_HOST|ACTUAL_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Ghostfolio absolute - #269.
pub static JAVA_GHOSTFOLIO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Ghostfolio|ghostfolio|GHOSTFOLIO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GHOSTFOLIO_URL|GHOSTFOLIO_HOST|GHOSTFOLIO_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Bitwarden absolute - #269.
pub static JAVA_BITWARDEN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Bitwarden|bitwarden|BITWARDEN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BITWARDEN_URL|BITWARDEN_HOST|GLOBAL_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});
