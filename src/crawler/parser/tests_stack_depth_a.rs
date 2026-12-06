//! Depth #100–159 multi-stack regression (#2132).
//!
//! Split from monolithic `tests_stack.rs` for file-size / maintainability.
//! **No new peels / no new fixtures in this slice** — relocate only.

use super::super::*;
use std::path::PathBuf;

#[test]
fn multi_stack_depth_100_php_dot_java_url_js_timeout() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-100.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m100-phpdot.bad.example",
        "m100-copy.bad.example",
        "m100-stream.bad.example",
        "m100-jurl.bad.example",
        "m100-httpget.bad.example",
        "m100-httppost.bad.example",
        "m100-timeout.bad.example",
        "m100-interval.bad.example",
        "m100-timeoutsrc.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    let tags: std::collections::HashSet<&str> =
        links.iter().map(|l| l.source_tag.as_str()).collect();
    assert!(
        tags.contains("server-injection")
            || tags.contains("javascript")
            || tags.contains("js-obfuscated")
            || tags.contains("js-redirect"),
        "expected multi-stack tags, have {:?}",
        tags
    );
}

#[test]
fn multi_stack_depth_101_node_go_dotnet_js_function() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-101.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m101-nodehttps.bad.example",
        "m101-child.bad.example",
        "m101-newfn.bad.example",
        "m101-eval.bad.example",
        "m101-sxml.bad.example",
        "m101-gonew.bad.example",
        "m101-getasync.bad.example",
        "m101-dldata.bad.example",
        "m101-channel.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_102_php_heredoc_dotnet_httpclient() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-102.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m102-heredoc.bad.example",
        "m102-nowdoc.bad.example",
        "m102-fgc-heredoc.bad.example",
        "m102-base.bad.example",
        "m102-post.bad.example",
        "m102-send.bad.example",
        "m102-hrm.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    let tags: std::collections::HashSet<&str> =
        links.iter().map(|l| l.source_tag.as_str()).collect();
    assert!(
        tags.contains("server-injection"),
        "expected server-injection tag, have {:?}",
        tags
    );
}

#[test]
fn multi_stack_depth_103_php_java_js_url_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-103.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m103-getheaders.bad.example",
        "m103-stream.bad.example",
        "m103-uricreate.bad.example",
        "m103-okhttp.bad.example",
        "m103-jsurl.bad.example",
        "m103-open.bad.example",
        "m103-import.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_104_php_guzzle_java_httpclient_js_wasm() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-104.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m104-guzzlebase.bad.example",
        "m104-guzzleclient.bad.example",
        "m104-j11uri.bad.example",
        "m104-j11send.bad.example",
        "m104-wasm.bad.example",
        "m104-fetchwasm.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_105_php_httpful_java_webclient_js_ensure() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-105.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m105-filegethtml.bad.example",
        "m105-httpful.bad.example",
        "m105-webclient.bad.example",
        "m105-feign.bad.example",
        "m105-ensure.bad.example",
        "m105-ns.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_106_php_symfony_unirest_java_retrofit_js_hints() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-106.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m106-symfony.bad.example",
        "m106-unirest.bad.example",
        "m106-retrofit.bad.example",
        "m106-okhttpb.bad.example",
        "m106-modpreload.bad.example",
        "m106-prefetch.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_107_php_buzz_java_openstream_js_activex() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-107.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m107-buzz.bad.example",
        "m107-ssock.bad.example",
        "m107-openstream.bad.example",
        "m107-chttp.bad.example",
        "m107-activex.bad.example",
        "m107-append.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_108_php_psr7_java_send_js_axios_gm() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-108.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m108-psr7.bad.example",
        "m108-option.bad.example",
        "m108-send.bad.example",
        "m108-axios.bad.example",
        "m108-gmxhr.bad.example",
        "m108-ofetch.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_109_php_wphttp_java_huc_js_got_cache() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-109.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m109-wphttp.bad.example",
        "m109-foundation.bad.example",
        "m109-huc.bad.example",
        "m109-got.bad.example",
        "m109-cache.bad.example",
        "m109-superagent.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_110_php_httpreq2_java_restclient_js_location_react() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-110.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m110-httpreq2.bad.example",
        "m110-httplug.bad.example",
        "m110-restclient.bad.example",
        "m110-reqbuilder.bad.example",
        "m110-assign.bad.example",
        "m110-replace.bad.example",
        "m110-react.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_111_php_dom_java_webtarget_js_location_hist() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-111.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m111-dom.bad.example",
        "m111-copy.bad.example",
        "m111-readfile.bad.example",
        "m111-webtarget.bad.example",
        "m111-async.bad.example",
        "m111-locassign.bad.example",
        "m111-pushstate.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_112_php_amp_java_uri_dotnet_meta_ext() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-112.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m112-amp.bad.example",
        "m112-pecl.bad.example",
        "m112-uribuilder.bad.example",
        "m112-webrequest.bad.example",
        "m112-meta.bad.example",
        "m112-chrome.bad.example",
        "m112-browser.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_113_php_file_java_fluent_dotnet_sw_msg() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-113.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m113-file.bad.example",
        "m113-guzzle-yield.bad.example",
        "m113-fluent.bad.example",
        "m113-webclient.bad.example",
        "m113-openwindow.bad.example",
        "m113-postmessage.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_114_php_laravel_java_webclient_js_dom() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-114.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m114-async.bad.example",
        "m114-pool.bad.example",
        "m114-webclient-create.bad.example",
        "m114-httpget.bad.example",
        "m114-outer.bad.example",
        "m114-srcdoc.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_115_php_laravel_java_httpclients_dotnet_tpl() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-115.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m115-withoptions.bad.example",
        "m115-baseurl.bad.example",
        "m115-httpclients.bad.example",
        "m115-getstring.bad.example",
        "m115-fetch-tpl.bad.example",
        "m115-write-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_116_php_wp_java_uri_dotnet_esm() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-116.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m116-wpremote.bad.example",
        "m116-fileput.bad.example",
        "m116-newuri.bad.example",
        "m116-downloadtask.bad.example",
        "m116-importmeta.bad.example",
        "m116-dynamic-import.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_118_php_wpsafe_java_exchange_dotnet_msg_runtime() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-118.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m118-wpsafe.bad.example",
        "m118-reqmulti.bad.example",
        "m118-exchange.bad.example",
        "m118-httpreqmsg.bad.example",
        "m118-bun.bad.example",
        "m118-deno.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_119_php_curlmulti_java_reqentity_dotnet_factory_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-119.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m119-curlmulti.bad.example",
        "m119-guzzlepool.bad.example",
        "m119-requestentity.bad.example",
        "m119-createclient.bad.example",
        "m119-iframe.bad.example",
        "m119-evaltpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_120_php_headers_java_mutate_dotnet_uri_js_loc() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-120.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m120-withheaders.bad.example",
        "m120-addquery.bad.example",
        "m120-mutate.bad.example",
        "m120-newuri.bad.example",
        "m120-lochref.bad.example",
        "m120-setattrns.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_121_php_attach_java_newcall_dotnet_content_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-121.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m121-attach.bad.example",
        "m121-fake.bad.example",
        "m121-newcall.bad.example",
        "m121-stringcontent.bad.example",
        "m121-adjhtml.bad.example",
        "m121-worker.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_122_php_token_java_retrofit_dotnet_send_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-122.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m122-withtoken.bad.example",
        "m122-asjson.bad.example",
        "m122-retrofit.bad.example",
        "m122-sendasync.bad.example",
        "m122-resolve.bad.example",
        "m122-defineprop.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_123_php_retry_java_restassured_dotnet_json_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-123.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m123-retry.bad.example",
        "m123-timeout.bad.example",
        "m123-withbody.bad.example",
        "m123-restassured.bad.example",
        "m123-getjson.bad.example",
        "m123-postjson.bad.example",
        "m123-reflect.bad.example",
        "m123-urlparse.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_124_php_ua_java_baseuri_dotnet_json_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-124.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m124-ua.bad.example",
        "m124-mw.bad.example",
        "m124-baseuri.bad.example",
        "m124-readjson.bad.example",
        "m124-nav.bad.example",
        "m124-global.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_125_php_before_java_restclient_dotnet_requri_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-125.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m125-before.bad.example",
        "m125-urlparams.bad.example",
        "m125-restcreate.bad.example",
        "m125-restbuilder.bad.example",
        "m125-requesturi.bad.example",
        "m125-top.bad.example",
        "m125-parent.bad.example",
        "m125-scripturl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_126_php_when_java_uricomp_dotnet_uribuilder_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-126.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m126-when.bad.example",
        "m126-unless.bad.example",
        "m126-fromhttp.bad.example",
        "m126-fromuri.bad.example",
        "m126-uribuilder.bad.example",
        "m126-docurl.bad.example",
        "m126-request.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_127_php_header_java_webtest_dotnet_urikind_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-127.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m127-withheader.bad.example",
        "m127-webtest.bad.example",
        "m127-urikind.bad.example",
        "m127-docuri.bad.example",
        "m127-winname.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_128_php_redir_java_rooturi_dotnet_trycreate_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-128.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m128-maxredir.bad.example",
        "m128-retryuntil.bad.example",
        "m128-rooturi.bad.example",
        "m128-trycreate.bad.example",
        "m128-baseuri.bad.example",
        "m128-import.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_129_php_noverify_java_baseuri_dotnet_proxy_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-129.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m129-noverify.bad.example",
        "m129-multipart.bad.example",
        "m129-baseuri-eq.bad.example",
        "m129-baseuri-fn.bad.example",
        "m129-webproxy.bad.example",
        "m129-origin.bad.example",
        "m129-contentwin.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_130_php_noredirect_java_classic_dotnet_upload_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-130.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m130-noredirect.bad.example",
        "m130-classic.bad.example",
        "m130-urifactory.bad.example",
        "m130-uploaddata.bad.example",
        "m130-uploadvalues.bad.example",
        "m130-objassign.bad.example",
        "m130-contentdoc.bad.example",
        "m130-formaction.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_131_php_reshandler_java_uritemplate_dotnet_uploadfile_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-131.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m131-reshandler.bad.example",
        "m131-bodyformat.bad.example",
        "m131-asstring.bad.example",
        "m131-uritemplate.bad.example",
        "m131-servleturi.bad.example",
        "m131-uploadfile.bad.example",
        "m131-openwrite.bad.example",
        "m131-axiosdef.bad.example",
        "m131-kycreate.bad.example",
        "m131-lohost.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_132_php_globalopts_java_httpurl_dotnet_openread_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-132.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m132-globalopts.bad.example",
        "m132-httpurl-parse.bad.example",
        "m132-httpurl-get.bad.example",
        "m132-basepath.bad.example",
        "m132-openread.bad.example",
        "m132-openreadasync.bad.example",
        "m132-canparse.bad.example",
        "m132-lohash.bad.example",
        "m132-losearch.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_133_php_replaceopts_java_jsoup_dotnet_restexec_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-133.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m133-replaceopts.bad.example",
        "m133-jsoup.bad.example",
        "m133-basepath-fn.bad.example",
        "m133-restexec.bad.example",
        "m133-restexecasync.bad.example",
        "m133-kyextend.bad.example",
        "m133-protocol.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_134_php_stuburl_java_unirest_dotnet_getjson_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-134.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m134-stuburl.bad.example",
        "m134-unirest-get.bad.example",
        "m134-unirest-post.bad.example",
        "m134-getjson.bad.example",
        "m134-postjson.bad.example",
        "m134-swreg.bad.example",
        "m134-importmeta.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_135_php_assert_java_unirestcfg_dotnet_patchjson_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-135.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m135-assertsent.bad.example",
        "m135-assertnot.bad.example",
        "m135-defaultbase.bad.example",
        "m135-patchjson.bad.example",
        "m135-cachematch.bad.example",
        "m135-docdomain.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_136_php_proxy_java_spawn_dotnet_flurl_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-136.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m136-proxy.bad.example",
        "m136-spawn-get.bad.example",
        "m136-spawn-post.bad.example",
        "m136-flurl-allow.bad.example",
        "m136-flurl-timeout.bad.example",
        "m136-cacheadd.bad.example",
        "m136-cacheaddall.bad.example",
        "m136-respondfetch.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_137_php_dd_java_primary_dotnet_delete_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-137.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m137-dd.bad.example",
        "m137-dump.bad.example",
        "m137-primary-get.bad.example",
        "m137-primary-post.bad.example",
        "m137-deletejson.bad.example",
        "m137-downloadfile.bad.example",
        "m137-uploadstring.bad.example",
        "m137-notify-icon.bad.example",
        "m137-shownotify-img.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_138_php_opts_java_request_dotnet_flurl_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-138.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m138-opts-get.bad.example",
        "m138-opts-post.bad.example",
        "m138-ureq-get.bad.example",
        "m138-ureq-post.bad.example",
        "m138-flurlcfg.bad.example",
        "m138-oauth.bad.example",
        "m138-prefetch.bad.example",
        "m138-preload.bad.example",
        "m138-js-prefetch.bad.example",
        "m138-js-preload.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_139_php_sink_java_wccreate_dotnet_taskio_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-139.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m139-sink-get.bad.example",
        "m139-sink-post.bad.example",
        "m139-uoptions.bad.example",
        "m139-downloaddata.bad.example",
        "m139-openwrite.bad.example",
        "m139-openread.bad.example",
        "m139-uploaddata.bad.example",
        "m139-share.bad.example",
        "m139-fetchlater.bad.example",
        "m139-speculate.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_140_php_accept_java_client_dotnet_uploadvals_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-140.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m140-accept-get.bad.example",
        "m140-accept-post.bad.example",
        "m140-client-target.bad.example",
        "m140-uploadvals.bad.example",
        "m140-openwriteasync.bad.example",
        "m140-postmessage.bad.example",
        "m140-replacewith.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_141_php_throw_java_newbuilder_dotnet_createhttp_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-141.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m141-throwunless.bad.example",
        "m141-throwif.bad.example",
        "m141-newbuilder.bad.example",
        "m141-createhttp.bad.example",
        "m141-newurl.bad.example",
        "m141-replacechildren.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_142_php_pending_java_head_dotnet_uploadfile_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-142.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m142-pending-get.bad.example",
        "m142-pending-post.bad.example",
        "m142-uhead.bad.example",
        "m142-udelete.bad.example",
        "m142-uploadfiletask.bad.example",
        "m142-bchannel.bad.example",
        "m142-matchall-nav.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_143_php_fakeseq_java_patch_dotnet_withclient_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-143.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m143-fakeseq.bad.example",
        "m143-upatch.bad.example",
        "m143-withclient.bad.example",
        "m143-msgport.bad.example",
        "m143-keepalive.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_144_php_defheaders_java_resteasy_dotnet_deletejson_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-144.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m144-defhdr-get.bad.example",
        "m144-defhdr-post.bad.example",
        "m144-resteasy.bad.example",
        "m144-deletefromjson.bad.example",
        "m144-idle-fetch.bad.example",
        "m144-posttask-fetch.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_145_php_send_java_uri_dotnet_uploadstring_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-145.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m145-send-get.bad.example",
        "m145-send-post.bad.example",
        "m145-newuri.bad.example",
        "m145-uploadstringasync.bad.example",
        "m145-priority-high.bad.example",
        "m145-priority-low.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_146_php_acceptjson_java_newurl_dotnet_postasxml_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-146.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m146-acceptjson-get.bad.example",
        "m146-acceptjson-post.bad.example",
        "m146-newurl.bad.example",
        "m146-postasxmlasync.bad.example",
        "m146-cred-include.bad.example",
        "m146-cred-same.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_147_php_asmultipart_java_basichttp_dotnet_putasxml_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-147.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m147-asmultipart-post.bad.example",
        "m147-asmultipart-get.bad.example",
        "m147-basichttpreq.bad.example",
        "m147-putasxmlasync.bad.example",
        "m147-mode-nocors.bad.example",
        "m147-mode-cors.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_148_php_requestasync_java_feign_dotnet_formas_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-148.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m148-requestasync-get.bad.example",
        "m148-postasync.bad.example",
        "m148-getasync.bad.example",
        "m148-feign-requestline.bad.example",
        "m148-postasformasync.bad.example",
        "m148-putasformasync.bad.example",
        "m148-dynamic-import.bad.example",
        "m148-dynamic-import-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_149_php_download_java_vertx_dotnet_refit_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-149.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m149-download-url.bad.example",
        "m149-media-sideload.bad.example",
        "m149-vertx-getabs.bad.example",
        "m149-vertx-postabs.bad.example",
        "m149-refit-restservice.bad.example",
        "m149-audio-beacon.bad.example",
        "m149-audio-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_150_php_copy_wphttp_java_uri_dotnet_get_js_request() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-150.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m150-php-copy.bad.example",
        "m150-wp-http-request.bad.example",
        "m150-java-uri-create.bad.example",
        "m150-dotnet-getbytes.bad.example",
        "m150-dotnet-getstream.bad.example",
        "m150-js-request.bad.example",
        "m150-js-request-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_151_php_wpremote_java_referer_dotnet_headers_js_nav() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-151.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m151-wp-remote-request.bad.example",
        "m151-java-referer.bad.example",
        "m151-java-origin.bad.example",
        "m151-dotnet-headers-add.bad.example",
        "m151-dotnet-headers-idx.bad.example",
        "m151-js-nav.bad.example",
        "m151-js-nav-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_152_php_curlref_java_header_dotnet_tryadd_js_setreq() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-152.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m152-php-curl-referer.bad.example",
        "m152-java-header-referer.bad.example",
        "m152-java-set-origin.bad.example",
        "m152-dotnet-tryadd.bad.example",
        "m152-js-setreqheader.bad.example",
        "m152-js-setreqheader-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_153_php_httpheader_java_setadd_dotnet_default_js_append() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-153.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m153-php-curl-httpheader.bad.example",
        "m153-java-setheader.bad.example",
        "m153-java-addheader.bad.example",
        "m153-dotnet-default-referrer.bad.example",
        "m153-dotnet-default-add.bad.example",
        "m153-js-headers-append.bad.example",
        "m153-js-headers-append-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_154_php_img_java_imageio_dotnet_uri_js_imgsrc() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-154.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m154-php-imagecreatefrom.bad.example",
        "m154-php-getimagesize.bad.example",
        "m154-java-imageio.bad.example",
        "m154-dotnet-urisource.bad.example",
        "m154-js-image-src.bad.example",
        "m154-js-image-src-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_155_php_imagick_java_commons_dotnet_magick_js_open() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-155.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m155-php-imagick.bad.example",
        "m155-php-readimage.bad.example",
        "m155-php-exif.bad.example",
        "m155-java-copyurl.bad.example",
        "m155-java-ioutils.bad.example",
        "m155-dotnet-magick.bad.example",
        "m155-js-openwindow-tpl.bad.example",
        "m155-js-window-open-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_156_php_strhtml_java_createimg_dotnet_proc_js_worker() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-156.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m156-php-str-get-html.bad.example",
        "m156-java-createimage.bad.example",
        "m156-dotnet-process-start.bad.example",
        "m156-dotnet-process-startinfo.bad.example",
        "m156-js-importscripts-tpl.bad.example",
        "m156-js-worker-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_157_php_wpfopen_java_jsoup_dotnet_launch_js_loctpl() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-157.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m157-php-wp-remote-fopen.bad.example",
        "m157-java-jsoup-parse.bad.example",
        "m157-dotnet-launchuri.bad.example",
        "m157-dotnet-webview-nav.bad.example",
        "m157-js-location-assign-tpl.bad.example",
        "m157-js-location-href-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_158_php_winhttp_java_fuel_native_urlmon_js_hist() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-158.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m158-php-winhttp-open.bad.example",
        "m158-java-fuel-get.bad.example",
        "m158-java-fuel-post.bad.example",
        "m158-native-urldownload.bad.example",
        "m158-js-pushstate-tpl.bad.example",
        "m158-js-router-nav-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_159_php_msxml_java_desktop_native_cache_js_beacon() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-159.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m159-php-msxml-open.bad.example",
        "m159-php-msxml-microsoft.bad.example",
        "m159-java-desktop-browse.bad.example",
        "m159-native-urldownloadcache.bad.example",
        "m159-js-sendbeacon-tpl.bad.example",
        "m159-js-cache-add.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}
