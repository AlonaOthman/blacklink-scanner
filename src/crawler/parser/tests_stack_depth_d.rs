//! Depth #240–269 multi-stack regression (#2132).
//!
//! Split from monolithic `tests_stack.rs` for file-size / maintainability.
//! **No new peels / no new fixtures in this slice** — relocate only.

use super::super::*;
use std::path::PathBuf;

#[test]
fn multi_stack_depth_251_nms_network_cmdb() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-251.html")).unwrap();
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
        "m251-java-librenms.bad.example",
        "m251-java-checkmk.bad.example",
        "m251-java-observium.bad.example",
        "m251-java-smokeping.bad.example",
        "m251-java-oxidized.bad.example",
        "m251-java-netdisco.bad.example",
        "m251-java-racktables.bad.example",
        "m251-java-ralph.bad.example",
        "m251-js-gettrackconstraints-tpl.bad.example",
        "m251-js-getaudiotracks-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_240_selfhost_ops_panels() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-240.html")).unwrap();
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
        "m240-java-uptimekuma.bad.example",
        "m240-java-netdata.bad.example",
        "m240-java-glances.bad.example",
        "m240-java-homarr.bad.example",
        "m240-java-heimdall.bad.example",
        "m240-java-yacht.bad.example",
        "m240-java-cockpit.bad.example",
        "m240-java-webmin.bad.example",
        "m240-js-attachinternals-tpl.bad.example",
        "m240-js-setformvalue-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_241_wiki_mail_helpdesk() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-241.html")).unwrap();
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
        "m241-java-dokuwiki.bad.example",
        "m241-java-mediawiki.bad.example",
        "m241-java-xwiki.bad.example",
        "m241-java-affine.bad.example",
        "m241-java-appflowy.bad.example",
        "m241-java-mailcow.bad.example",
        "m241-java-zammad.bad.example",
        "m241-java-freescout.bad.example",
        "m241-js-navigatorshare-tpl.bad.example",
        "m241-js-navigatorcanshare-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_242_media_file_hosts() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-242.html")).unwrap();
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
        "m242-java-photoprism.bad.example",
        "m242-java-immich.bad.example",
        "m242-java-lychee.bad.example",
        "m242-java-piwigo.bad.example",
        "m242-java-chevereto.bad.example",
        "m242-java-filebrowser.bad.example",
        "m242-java-cloudreve.bad.example",
        "m242-java-alist.bad.example",
        "m242-js-getscreendetails-tpl.bad.example",
        "m242-js-requestmidiaccess-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_243_docs_ocr_convert() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-243.html")).unwrap();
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
        "m243-java-stirling.bad.example",
        "m243-java-documenso.bad.example",
        "m243-java-papermerge.bad.example",
        "m243-java-mayan.bad.example",
        "m243-java-nuxeo.bad.example",
        "m243-java-tika.bad.example",
        "m243-java-ocrmypdf.bad.example",
        "m243-java-jodconverter.bad.example",
        "m243-js-querylocalfonts-tpl.bad.example",
        "m243-js-getdisplaymedia-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_244_media_stream_hosts() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-244.html")).unwrap();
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
        "m244-java-jellyfin.bad.example",
        "m244-java-emby.bad.example",
        "m244-java-plex.bad.example",
        "m244-java-navidrome.bad.example",
        "m244-java-airsonic.bad.example",
        "m244-java-audiobookshelf.bad.example",
        "m244-java-peertube.bad.example",
        "m244-java-owncast.bad.example",
        "m244-js-getusermedia-tpl.bad.example",
        "m244-js-enumeratedevices-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_245_smarthome_iot_panels() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-245.html")).unwrap();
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
        "m245-java-homeassistant.bad.example",
        "m245-java-openhab.bad.example",
        "m245-java-domoticz.bad.example",
        "m245-java-iobroker.bad.example",
        "m245-java-esphome.bad.example",
        "m245-java-zigbee2mqtt.bad.example",
        "m245-java-zwavejs.bad.example",
        "m245-java-frigate.bad.example",
        "m245-js-setsinkid-tpl.bad.example",
        "m245-js-getsupportedconstraints-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_246_dns_filtering_control() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-246.html")).unwrap();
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
        "m246-java-adguard.bad.example",
        "m246-java-pihole.bad.example",
        "m246-java-technitium.bad.example",
        "m246-java-blocky.bad.example",
        "m246-java-powerdns.bad.example",
        "m246-java-coredns.bad.example",
        "m246-java-nextdns.bad.example",
        "m246-java-controld.bad.example",
        "m246-js-getcapabilities-tpl.bad.example",
        "m246-js-applyconstraints-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_247_arr_request_stack() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-247.html")).unwrap();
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
        "m247-java-sonarr.bad.example",
        "m247-java-radarr.bad.example",
        "m247-java-lidarr.bad.example",
        "m247-java-readarr.bad.example",
        "m247-java-prowlarr.bad.example",
        "m247-java-bazarr.bad.example",
        "m247-java-overseerr.bad.example",
        "m247-java-jellyseerr.bad.example",
        "m247-js-getsettings-tpl.bad.example",
        "m247-js-getconstraints-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_248_download_clients_indexers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-248.html")).unwrap();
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
        "m248-java-qbittorrent.bad.example",
        "m248-java-transmission.bad.example",
        "m248-java-deluge.bad.example",
        "m248-java-sabnzbd.bad.example",
        "m248-java-nzbget.bad.example",
        "m248-java-jackett.bad.example",
        "m248-java-flaresolverr.bad.example",
        "m248-java-unpackerr.bad.example",
        "m248-js-takephoto-tpl.bad.example",
        "m248-js-getphotocapabilities-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_249_library_request_stats() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-249.html")).unwrap();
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
        "m249-java-calibre.bad.example",
        "m249-java-komga.bad.example",
        "m249-java-kavita.bad.example",
        "m249-java-lazylibrarian.bad.example",
        "m249-java-mylar.bad.example",
        "m249-java-ombi.bad.example",
        "m249-java-tautulli.bad.example",
        "m249-java-recyclarr.bad.example",
        "m249-js-getphotosettings-tpl.bad.example",
        "m249-js-grabframe-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_250_asset_ipam_dashboards() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-250.html")).unwrap();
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
        "m250-java-snipeit.bad.example",
        "m250-java-glpi.bad.example",
        "m250-java-netbox.bad.example",
        "m250-java-phpipam.bad.example",
        "m250-java-dashy.bad.example",
        "m250-java-homer.bad.example",
        "m250-java-gatus.bad.example",
        "m250-java-healthchecks.bad.example",
        "m250-js-gettracksettings-tpl.bad.example",
        "m250-js-gettrackcapabilities-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_252_automation_ops_watch() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-252.html")).unwrap();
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
        "m252-java-semaphore.bad.example",
        "m252-java-rundeck.bad.example",
        "m252-java-awx.bad.example",
        "m252-java-dozzle.bad.example",
        "m252-java-beszel.bad.example",
        "m252-java-scrutiny.bad.example",
        "m252-java-changedetection.bad.example",
        "m252-java-huginn.bad.example",
        "m252-js-getvideotracks-tpl.bad.example",
        "m252-js-capturestream-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_253_storage_hci_panels() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-253.html")).unwrap();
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
        "m253-java-truenas.bad.example",
        "m253-java-unraid.bad.example",
        "m253-java-omv.bad.example",
        "m253-java-freenas.bad.example",
        "m253-java-pbs.bad.example",
        "m253-java-xoa.bad.example",
        "m253-java-starwind.bad.example",
        "m253-java-rockstor.bad.example",
        "m253-js-mediarecorder-tpl.bad.example",
        "m253-js-imagedecoder-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_254_network_edge_panels() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-254.html")).unwrap();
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
        "m254-java-openwrt.bad.example",
        "m254-java-opnsense.bad.example",
        "m254-java-pfsense.bad.example",
        "m254-java-mikrotik.bad.example",
        "m254-java-unifi.bad.example",
        "m254-java-omada.bad.example",
        "m254-java-vyos.bad.example",
        "m254-java-ipfire.bad.example",
        "m254-js-videoframe-tpl.bad.example",
        "m254-js-audiodata-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_255_mail_identity_admin() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-255.html")).unwrap();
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
        "m255-java-freeipa.bad.example",
        "m255-java-zimbra.bad.example",
        "m255-java-iredmail.bad.example",
        "m255-java-mailinabox.bad.example",
        "m255-java-sogo.bad.example",
        "m255-java-postfixadmin.bad.example",
        "m255-java-stalwart.bad.example",
        "m255-java-roundcube.bad.example",
        "m255-js-encodedvideochunk-tpl.bad.example",
        "m255-js-encodedaudiochunk-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_256_vpn_edge_panels() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-256.html")).unwrap();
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
        "m256-java-softether.bad.example",
        "m256-java-openvpnas.bad.example",
        "m256-java-pritunl.bad.example",
        "m256-java-wgeasy.bad.example",
        "m256-java-ocserv.bad.example",
        "m256-java-strongswan.bad.example",
        "m256-java-marzban.bad.example",
        "m256-java-xui.bad.example",
        "m256-js-videodecoder-tpl.bad.example",
        "m256-js-audiodecoder-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_257_remote_cfgmgmt() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-257.html")).unwrap();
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
        "m257-java-meshcentral.bad.example",
        "m257-java-anydesk.bad.example",
        "m257-java-teamviewer.bad.example",
        "m257-java-nomachine.bad.example",
        "m257-java-foreman.bad.example",
        "m257-java-katello.bad.example",
        "m257-java-uyuni.bad.example",
        "m257-java-saltstack.bad.example",
        "m257-js-videoencoder-tpl.bad.example",
        "m257-js-audioencoder-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_258_db_dash_proxy() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-258.html")).unwrap();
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
        "m258-java-pgadmin.bad.example",
        "m258-java-mongoexpress.bad.example",
        "m258-java-redisinsight.bad.example",
        "m258-java-rediscommander.bad.example",
        "m258-java-flame.bad.example",
        "m258-java-fenrus.bad.example",
        "m258-java-organizr.bad.example",
        "m258-java-npm.bad.example",
        "m258-js-requestvideoframecallback-tpl.bad.example",
        "m258-js-getvideoplaybackquality-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_259_identity_edge_auth() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-259.html")).unwrap();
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
        "m259-java-lldap.bad.example",
        "m259-java-kanidm.bad.example",
        "m259-java-pocketid.bad.example",
        "m259-java-oauth2proxy.bad.example",
        "m259-java-tinyauth.bad.example",
        "m259-java-defguard.bad.example",
        "m259-java-pangolin.bad.example",
        "m259-java-wireguardui.bad.example",
        "m259-js-offscreencanvas-tpl.bad.example",
        "m259-js-transferfromimagebitmap-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_260_file_sync_backup() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-260.html")).unwrap();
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
        "m260-java-sftpgo.bad.example",
        "m260-java-filerun.bad.example",
        "m260-java-owncloud.bad.example",
        "m260-java-nextcloud.bad.example",
        "m260-java-seafile.bad.example",
        "m260-java-syncthing.bad.example",
        "m260-java-minio-console.bad.example",
        "m260-java-urbackup.bad.example",
        "m260-js-isconfigsupported-tpl.bad.example",
        "m260-js-copyto-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_261_notes_knowledge() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-261.html")).unwrap();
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
        "m261-java-docmost.bad.example",
        "m261-java-joplin.bad.example",
        "m261-java-trilium.bad.example",
        "m261-java-logseq.bad.example",
        "m261-java-standardnotes.bad.example",
        "m261-java-memos.bad.example",
        "m261-java-siyuan.bad.example",
        "m261-java-silverbullet.bad.example",
        "m261-js-transfercontroltooffscreen-tpl.bad.example",
        "m261-js-converttoblob-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_262_comms_rtc_notify() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-262.html")).unwrap();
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
        "m262-java-gotify.bad.example",
        "m262-java-ntfy.bad.example",
        "m262-java-revolt.bad.example",
        "m262-java-synapse.bad.example",
        "m262-java-dendrite.bad.example",
        "m262-java-bbb.bad.example",
        "m262-java-janus.bad.example",
        "m262-java-mediasoup.bad.example",
        "m262-js-createimagedata-tpl.bad.example",
        "m262-js-putimagedata-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_263_pm_secrets_lowcode() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-263.html")).unwrap();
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
        "m263-java-openproject.bad.example",
        "m263-java-taiga.bad.example",
        "m263-java-focalboard.bad.example",
        "m263-java-vikunja.bad.example",
        "m263-java-redmine.bad.example",
        "m263-java-youtrack.bad.example",
        "m263-java-infisical.bad.example",
        "m263-java-budibase.bad.example",
        "m263-js-getimagedata-tpl.bad.example",
        "m263-js-drawimage-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_264_ai_wiki_obs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-264.html")).unwrap();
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
        "m264-java-openwebui.bad.example",
        "m264-java-anythingllm.bad.example",
        "m264-java-litellm.bad.example",
        "m264-java-langfuse.bad.example",
        "m264-java-helicone.bad.example",
        "m264-java-phoenix.bad.example",
        "m264-java-outline.bad.example",
        "m264-java-wikijs.bad.example",
        "m264-js-createpattern-tpl.bad.example",
        "m264-js-measuretext-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_265_pm_design_search() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-265.html")).unwrap();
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
        "m265-java-planka.bad.example",
        "m265-java-wekan.bad.example",
        "m265-java-kanboard.bad.example",
        "m265-java-leantime.bad.example",
        "m265-java-penpot.bad.example",
        "m265-java-excalidraw.bad.example",
        "m265-java-typesense.bad.example",
        "m265-java-qdrant.bad.example",
        "m265-js-createlineargradient-tpl.bad.example",
        "m265-js-createradialgradient-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_266_baas_flags_vector() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-266.html")).unwrap();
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
        "m266-java-weaviate.bad.example",
        "m266-java-milvus.bad.example",
        "m266-java-supabase.bad.example",
        "m266-java-directus.bad.example",
        "m266-java-tooljet.bad.example",
        "m266-java-growthbook.bad.example",
        "m266-java-configcat.bad.example",
        "m266-java-grist.bad.example",
        "m266-js-filltext-tpl.bad.example",
        "m266-js-stroketext-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_267_fediverse_chat_share() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-267.html")).unwrap();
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
        "m267-java-mastodon.bad.example",
        "m267-java-misskey.bad.example",
        "m267-java-pleroma.bad.example",
        "m267-java-gotosocial.bad.example",
        "m267-java-pixelfed.bad.example",
        "m267-java-rocketchat.bad.example",
        "m267-java-element.bad.example",
        "m267-java-privatebin.bad.example",
        "m267-js-ispointinpath-tpl.bad.example",
        "m267-js-ispointinstroke-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_268_search_media_rss() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-268.html")).unwrap();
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
        "m268-java-invidious.bad.example",
        "m268-java-piped.bad.example",
        "m268-java-searxng.bad.example",
        "m268-java-libretranslate.bad.example",
        "m268-java-freshrss.bad.example",
        "m268-java-miniflux.bad.example",
        "m268-java-rsshub.bad.example",
        "m268-java-ttrss.bad.example",
        "m268-js-todataurl-tpl.bad.example",
        "m268-js-gettransform-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_269_business_finance_identity() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-269.html")).unwrap();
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
        "m269-java-dolibarr.bad.example",
        "m269-java-akaunting.bad.example",
        "m269-java-kimai.bad.example",
        "m269-java-orangehrm.bad.example",
        "m269-java-firefly.bad.example",
        "m269-java-actual.bad.example",
        "m269-java-ghostfolio.bad.example",
        "m269-java-bitwarden.bad.example",
        "m269-js-setlinedash-tpl.bad.example",
        "m269-js-getlinedash-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}
