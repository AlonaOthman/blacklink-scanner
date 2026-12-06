//! Parser specialized carrier / prefilter extract regression (#2143).
//!
//! Split from `tests_carriers.rs` for file-size maintainability.
//! **No new peels / fixtures** — relocate only.

use super::super::super::text::extract_links_from_javascript;
use super::super::super::*;
use std::path::PathBuf;

fn resolved_urls(links: &[ExtractedLink]) -> Vec<String> {
    links
        .iter()
        .filter_map(|link| link.resolved_url.clone())
        .collect()
}

#[test]
fn extracts_obfuscated_js_and_server_injection_blacklinks() {
    let js = r#"
        var v = "ht" + "tps://" + "fromchar.bad.example" + "/drop";
        var w = atob("aHR0cHM6Ly9hdG9iLmJhZC5leGFtcGxlL2xhbmRpbmc=");
        document.write("<a href=\"https://write.bad.example/x\">x</a>");
        location.href = "\x68\x74\x74\x70\x73\x3a\x2f\x2f\x68\x65\x78\x2e\x62\x61\x64\x2e\x65\x78\x61\x6d\x70\x6c\x65\x2f\x70";
    "#;
    let js_links = extract_links_from_javascript(js, "https://www.example.com/assets/app.js");
    let js_urls = resolved_urls(&js_links);
    assert!(
        js_urls.iter().any(|u| u.contains("fromchar.bad.example")),
        "concat URL missing: {:?}",
        js_urls
    );
    assert!(
        js_urls.iter().any(|u| u.contains("atob.bad.example")),
        "atob URL missing: {:?}",
        js_urls
    );
    assert!(
        js_urls.iter().any(|u| u.contains("write.bad.example")),
        "document.write URL missing: {:?}",
        js_urls
    );
    assert!(
        js_urls.iter().any(|u| u.contains("hex.bad.example")),
        "hex escape URL missing: {:?}",
        js_urls
    );
    assert!(
        js_links.iter().any(|l| l.source_tag == "js-obfuscated"),
        "expected js-obfuscated provenance"
    );

    let html = r#"
        <html><body>
        <!-- eval(base64_decode("aHR0cHM6Ly9waHAuaW5qLmJhZC5leGFtcGxlL2Ryb3A=")) -->
        <div style="display:none"><a href="https://hiddenstyle.bad.example/seo">spam</a></div>
        <a href="https://tiny.bad.example/s" style="font-size:0;color:transparent">x</a>
        echo "https://echo.bad.example/out";
        <% out.print("https://jsp.bad.example/out"); %>
        <script>
          var p = "ht"+"tps://"+ "phpjs.bad.example" + "/i";
        </script>
        </body></html>
    "#;
    let links = extract_links(html, "https://www.example.com/index.php");
    let urls = resolved_urls(&links);
    assert!(
        urls.iter().any(|u| u.contains("php.inj.bad.example")),
        "comment base64 injection missing: {:?}",
        urls
    );
    assert!(
        urls.contains(&"https://hiddenstyle.bad.example/seo".to_string()),
        "display:none link missing"
    );
    assert!(
        urls.contains(&"https://tiny.bad.example/s".to_string()),
        "tiny font SEO link missing"
    );
    assert!(
        urls.contains(&"https://echo.bad.example/out".to_string()),
        "PHP echo injection missing: {:?}",
        urls
    );
    assert!(
        urls.contains(&"https://jsp.bad.example/out".to_string()),
        "JSP print injection missing: {:?}",
        urls
    );
    assert!(
        urls.iter().any(|u| u.contains("phpjs.bad.example")),
        "inline JS concat missing: {:?}",
        urls
    );

    let hidden = links
        .iter()
        .find(|l| l.resolved_url.as_deref() == Some("https://tiny.bad.example/s"))
        .expect("tiny link");
    assert!(!hidden.visible, "tiny font SEO link should be non-visible");
}

#[test]
fn strrev_filter_join_and_js_location_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let cases = [
        (
            root.join("php/ir-strrev-filter.html"),
            "https://www.example.com/index.php",
            vec![
                "php-strrev.bad.example",
                "php-filter.bad.example",
                "php-join.bad.example",
                "php-enqueue.bad.example",
                "static-loc.bad.example",
                "static-open.bad.example",
            ],
        ),
        (
            root.join("jsp/ir-runtime-jsoup.html"),
            "https://www.example.com/app.jsp",
            vec![
                "java-runtime.bad.example",
                "java-proc.bad.example",
                "java-jsoup.bad.example",
                "java-url.bad.example",
                "java-toploc.bad.example",
            ],
        ),
        (
            root.join("static/ir-js-redirect-carriers.html"),
            "https://www.example.com/",
            vec![
                "static-winloc.bad.example",
                "static-replace.bad.example",
                "static-self.bad.example",
            ],
        ),
        (
            root.join("php/ir-entity-arraymap-hex.html"),
            "https://www.example.com/index.php",
            vec![
                "php-mapchr.bad.example",
                "php-revb64.bad.example",
                "php-urldec.bad.example",
                "php-hexbin.bad.example",
                "php-entity.bad.example",
            ],
        ),
        (
            root.join("jsp/ir-webclient-classloader.html"),
            "https://www.example.com/app.jsp",
            vec![
                "java-webclient.bad.example",
                "java-baseurl.bad.example",
                "java-classloader.bad.example",
                "java-urldec.bad.example",
            ],
        ),
    ];
    for (path, base, hosts) in cases {
        let html = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
        let links = extract_links(&html, base);
        let joined = links
            .iter()
            .filter_map(|l| l.resolved_url.as_deref())
            .collect::<Vec<_>>()
            .join("\n");
        for host in hosts {
            assert!(
                joined.contains(host),
                "{} missing {host}; got:\n{joined}",
                path.display()
            );
        }
    }
}

#[test]
fn pack_chrhex_java_b64_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let cases = [
        (
            root.join("php/ir-pack-chrhex-uu.html"),
            "https://www.example.com/index.php",
            vec![
                "php-packc.bad.example",
                "php-packh.bad.example",
                "php-chrhex.bad.example",
                "php-uu.bad.example",
            ],
        ),
        (
            root.join("jsp/ir-java-b64-decoder.html"),
            "https://www.example.com/app.jsp",
            vec![
                "java-b64dec.bad.example",
                "java-datatype.bad.example",
                "static-loc76.bad.example",
            ],
        ),
        (
            root.join("static/ir-pack-seo-hybrid.html"),
            "https://www.example.com/",
            vec![
                "static-css76.bad.example",
                "static-ent76.bad.example",
                "static-pct76.bad.example",
                "static-rev76.bad.example",
            ],
        ),
    ];
    for (path, base, hosts) in cases {
        let html = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
        let links = extract_links(&html, base);
        let urls: Vec<String> = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect();
        let joined = urls.join("\n");
        for host in hosts {
            assert!(
                urls.iter().any(|u| u.contains(host)),
                "missing host {host} from {}: got:\n{joined}",
                path.display()
            );
        }
    }
}

#[test]
fn sprintf_hexesc_stringbuilder_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let cases = [
        (
            root.join("php/ir-sprintf-hexesc-chunk.html"),
            "https://www.example.com/index.php",
            vec![
                "php-sprintf.bad.example",
                "php-hexesc.bad.example",
                "php-chunk.bad.example",
            ],
        ),
        (
            root.join("jsp/ir-stringbuilder.html"),
            "https://www.example.com/app.jsp",
            vec![
                "java-sb-append.bad.example",
                "java-sb-insert.bad.example",
                "static-sb77.bad.example",
            ],
        ),
        (
            root.join("static/ir-seo-maxheight-scale.html"),
            "https://www.example.com/",
            vec![
                "static-maxh.bad.example",
                "static-scale0.bad.example",
                "static-visible77.bad.example",
            ],
        ),
    ];
    for (path, base, hosts) in cases {
        let html = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
        let links = extract_links(&html, base);
        let urls: Vec<String> = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect();
        let joined = urls.join("\n");
        for host in hosts {
            assert!(
                urls.iter().any(|u| u.contains(host)),
                "missing host {host} from {}: got:\n{joined}",
                path.display()
            );
        }
    }
}

#[test]
fn clean_html_without_inject_markers_still_extracts_anchors() {
    // Regression for #77 prefilter: bare https links must not depend on SERVER_INJECT.
    let html = r#"<!doctype html><html><body>
        <a href="https://clean-anchor.bad.example/a">x</a>
        <div style="display:none"><a href="https://clean-hidden.bad.example/h">y</a></div>
    </body></html>"#;
    let links = extract_links(html, "https://www.example.com/");
    let urls: Vec<_> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    assert!(urls.iter().any(|u| u.contains("clean-anchor.bad.example")));
    assert!(urls.iter().any(|u| u.contains("clean-hidden.bad.example")));
}

#[test]
fn cms_platform_depth_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let cases = [
        (
            root.join("php/ir-cms-platform-depth.html"),
            "https://www.example.com/index.php",
            vec![
                "cms78-laminas.bad.example",
                "cms78-tp.bad.example",
                "cms78-ps.bad.example",
                "cms78-shop.bad.example",
                "cms78-woo.bad.example",
            ],
        ),
        (
            root.join("static/ir-cms-liquid-static.html"),
            "https://www.example.com/",
            vec!["static78-liquid.bad.example", "static78-hide.bad.example"],
        ),
    ];
    for (path, base, hosts) in cases {
        let html = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
        let links = extract_links(&html, base);
        let urls: Vec<String> = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect();
        let joined = urls.join("\n");
        for host in hosts {
            assert!(
                urls.iter().any(|u| u.contains(host)),
                "missing host {host} from {}: got:\n{joined}",
                path.display()
            );
        }
    }
}

#[test]
fn multilang_remote_io_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let cases = [
        (
            root.join("static/ir-multilang-remote-io.html"),
            "https://www.example.com/",
            vec![
                "py-requests.bad.example",
                "py-urllib.bad.example",
                "py-httpx.bad.example",
                "py-aiohttp.bad.example",
                "node-fetch79.bad.example",
                "node-got.bad.example",
                "go-httpget.bad.example",
                "ruby-nethttp.bad.example",
                "laravel-http.bad.example",
            ],
        ),
        (
            root.join("php/ir-laravel-http-facade.html"),
            "https://www.example.com/index.php",
            vec!["laravel-get.bad.example", "laravel-fget.bad.example"],
        ),
    ];
    for (path, base, hosts) in cases {
        let html = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
        let links = extract_links(&html, base);
        let urls: Vec<String> = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect();
        let joined = urls.join("\n");
        for host in hosts {
            assert!(
                urls.iter().any(|u| u.contains(host)),
                "missing host {host} from {}: got:\n{joined}",
                path.display()
            );
        }
    }
}

#[test]
fn multilang_prefilter_hits_without_php_markers() {
    // Pure Python dump must not be skipped by SERVER_INJECT prefilter (#79).
    let html = r#"requests.get("https://prefilter-py.bad.example/p")"#;
    let links = extract_links(html, "https://www.example.com/");
    let urls: Vec<_> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    assert!(
        urls.iter().any(|u| u.contains("prefilter-py.bad.example")),
        "prefilter missed pure Python remote I/O: {:?}",
        urls
    );
}

#[test]
fn seo_cloak_zwsp_and_visibility() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    // Zero-width broken URL recovery
    let html = std::fs::read_to_string(root.join("static/ir-seo-cloak-zwsp.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "seo80-zwsp.bad.example",
        "seo80-sronly.bad.example",
        "seo80-cv.bad.example",
        "seo80-lazyurl.bad.example",
        "seo80-desk.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    // Visibility inheritance / cloak classes
    let html2 = std::fs::read_to_string(root.join("static/ir-seo-cloak-visibility.html")).unwrap();
    let links2 = extract_links(&html2, "https://www.example.com/");
    let sronly = links2
        .iter()
        .find(|l| l.resolved_url.as_deref() == Some("https://seo80-vis-sronly.bad.example/s"))
        .expect("sr-only link");
    assert!(!sronly.visible, "sr-only should be non-visible");
    let vis = links2
        .iter()
        .find(|l| l.resolved_url.as_deref() == Some("https://seo80-vis-visible.bad.example/v"))
        .expect("visible link");
    assert!(vis.visible, "plain anchor should stay visible");
    let ls = links2
        .iter()
        .find(|l| l.resolved_url.as_deref() == Some("https://seo80-vis-ls.bad.example/l"))
        .expect("letter-spacing hide link");
    assert!(
        !ls.visible,
        "letter-spacing hide parent should mark child non-visible"
    );
}

#[test]
fn strip_zero_width_restores_absolute_url_token() {
    let dirty = "https://\u{200b}zw.bad.example/\u{200c}path";
    let clean = super::super::super::util::strip_zero_width_chars(dirty);
    assert_eq!(clean, "https://zw.bad.example/path");
    let links = extract_links(
        &format!("<html><body>{dirty}</body></html>"),
        "https://www.example.com/",
    );
    assert!(
        links
            .iter()
            .any(|l| l.resolved_url.as_deref() == Some("https://zw.bad.example/path")),
        "expected ZWSP-stripped URL, got {:?}",
        links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn template_engine_and_amp_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let cases: &[(&str, &[&str])] = &[
        (
            "static/ir-template-spa-bind.html",
            &[
                "tpl82-thyme.bad.example",
                "tpl82-thyme-data.bad.example",
                "tpl82-vue.bad.example",
                "tpl82-vue-shorthand.bad.example",
                "tpl82-ng.bad.example",
                "tpl82-alpine.bad.example",
            ],
        ),
        (
            "php/ir-twig-blade-abs.html",
            &["tpl82-twig.bad.example", "tpl82-blade.bad.example"],
        ),
        (
            "jsp/ir-template-java-stack.html",
            &[
                "tpl82-fm.bad.example",
                "tpl82-vel.bad.example",
                "tpl82-jspinc.bad.example",
                "tpl82-cimport.bad.example",
                "tpl82-credirect.bad.example",
            ],
        ),
        (
            "static/ir-amp-components.html",
            &[
                "tpl82-ampimg.bad.example",
                "tpl82-ampiframe.bad.example",
                "tpl82-ampsw.bad.example",
            ],
        ),
    ];
    for (rel, hosts) in cases {
        let html = std::fs::read_to_string(root.join(rel)).unwrap();
        let links = extract_links(&html, "https://www.example.com/");
        let urls: Vec<String> = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect();
        let joined = urls.join("\n");
        for host in *hosts {
            assert!(
                urls.iter().any(|u| u.contains(host)),
                "missing host {host} from {rel}: got:\n{joined}"
            );
        }
    }
    // Provenance: template peels/attrs should emit template-injection for at least one bind.
    // Note: final dedup may prefer another source_tag for the same URL; assert family presence.
    let html = std::fs::read_to_string(root.join("static/ir-template-spa-bind.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    assert!(
        links.iter().any(|l| l.source_tag == "template-injection"),
        "expected template-injection provenance on SPA/template fixture"
    );
    let thyme = links
        .iter()
        .find(|l| {
            l.resolved_url
                .as_deref()
                .map(|u| u.contains("tpl82-thyme.bad.example"))
                .unwrap_or(false)
        })
        .expect("thymeleaf absolute bind must be recovered");
    assert_eq!(
        thyme.source_tag, "template-injection",
        "thymeleaf bind should keep template-injection after priority-aware dedup"
    );
}

#[test]
fn html_template_and_eventsource_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-html-template-hidden.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "tpl83-tmpl.bad.example",
        "tpl83-tmpl-iframe.bad.example",
        "tpl83-es.bad.example",
        "tpl83-es-live.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    // Nested template content should be non-visible / html-template provenance when retained.
    assert!(
        links.iter().any(|l| l.source_tag == "html-template"),
        "expected html-template provenance"
    );
    let hidden = links
        .iter()
        .find(|l| {
            l.resolved_url
                .as_deref()
                .map(|u| u.contains("tpl83-tmpl.bad.example"))
                .unwrap_or(false)
        })
        .expect("template hidden anchor");
    assert!(
        !hidden.visible,
        "template nested links should be non-visible"
    );
}

#[test]
fn aspnet_enterprise_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("asp/ir-aspnet-enterprise.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/page.aspx");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "asp84-transfer.bad.example",
        "asp84-execute.bad.example",
        "asp84-htmlraw.bad.example",
        "asp84-reginc.bad.example",
        "asp84-resolve.bad.example",
        "asp84-nav.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    assert!(
        links.iter().any(|l| l.source_tag == "server-injection"),
        "expected server-injection provenance for ASP.NET peels"
    );
}

#[test]
fn inject_source_priority_prefers_server_over_cms_window() {
    // Regression: CMS_MARKER can re-emit RestTemplate/Java URLs as cms-injection;
    // same-priority alphabetical dedup used to keep cms over server/js.
    assert!(source_priority("server-injection") < source_priority("cms-injection"));
    assert!(source_priority("template-injection") < source_priority("cms-injection"));
    assert!(source_priority("server-injection") < source_priority("javascript"));
    assert!(source_priority("javascript") < source_priority("cms-injection"));
    assert!(source_priority("javascript") < source_priority("raw-url"));
}

#[test]
fn importmap_modulepreload_and_aiohttp_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html =
        std::fs::read_to_string(root.join("static/ir-importmap-modulepreload.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "imp85-react.bad.example",
        "imp85-lodash.bad.example",
        "imp85-scope.bad.example",
        "imp85-preload.bad.example",
        "imp85-preload2.bad.example",
        "imp85-module.bad.example",
        "py-aiohttp85.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    assert!(
        links.iter().any(|l| l.source_tag == "importmap"),
        "expected importmap provenance"
    );
    assert!(
        links.iter().any(|l| l.source_tag == "modulepreload"),
        "expected modulepreload provenance"
    );
    assert!(
        links.iter().any(|l| l.source_tag == "server-injection"
            && l.resolved_url
                .as_deref()
                .map(|u| u.contains("aiohttp85"))
                .unwrap_or(false)),
        "expected aiohttp server-injection"
    );
    assert!(crate::model::is_injection_source_tag("importmap"));
    assert!(crate::model::is_injection_source_tag("modulepreload"));
    assert!(crate::model::is_injection_source_tag("html-template"));
    assert!(crate::model::is_injection_source_tag("template-injection"));
}

#[test]
fn dom_createelement_and_cloak_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html =
        std::fs::read_to_string(root.join("static/ir-dom-createelement-inject.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "dom86-script.bad.example",
        "dom86-link.bad.example",
        "dom86-anchor.bad.example",
        "dom86-iframe.bad.example",
        "dom86-img.bad.example",
        "dom86-write.bad.example",
        "dom86-cloak.bad.example",
        "dom86-scale.bad.example",
        "dom86-visible.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    // Cloaked anchors must be non-visible; control visible link remains visible.
    let cloak = links
        .iter()
        .find(|l| {
            l.resolved_url
                .as_deref()
                .map(|u| u.contains("dom86-cloak.bad.example"))
                .unwrap_or(false)
        })
        .expect("cloak link");
    assert!(
        !cloak.visible,
        "clip-path/opacity cloak should be non-visible"
    );
    let scale = links
        .iter()
        .find(|l| {
            l.resolved_url
                .as_deref()
                .map(|u| u.contains("dom86-scale.bad.example"))
                .unwrap_or(false)
        })
        .expect("scale cloak link");
    assert!(
        !scale.visible,
        "scale3d(0) parent should hide child anchors"
    );
    let visible = links
        .iter()
        .find(|l| {
            l.resolved_url
                .as_deref()
                .map(|u| u.contains("dom86-visible.bad.example"))
                .unwrap_or(false)
        })
        .expect("visible control");
    assert!(visible.visible, "control link should remain visible");
}

#[test]
fn entity_double_escaped_and_spaced_carriers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-entity-double-escaped.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "ent87-amp.bad.example",
        "ent87-ws.bad.example",
        "ent87-plain.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    assert!(
        links.iter().any(|l| l.source_tag == "server-injection"),
        "expected server-injection provenance for entity peels"
    );
}

#[test]
fn entity_amp_prefilter_hits_without_plain_hash() {
    // Pure &amp;# run must not skip peels (substring "&#" is absent).
    let html = r#"<div>&amp;#104;&amp;#116;&amp;#116;&amp;#112;&amp;#115;&amp;#58;&amp;#47;&amp;#47;&amp;#112;&amp;#114;&amp;#101;&amp;#102;&amp;#56;&amp;#55;&amp;#46;&amp;#98;&amp;#97;&amp;#100;&amp;#46;&amp;#101;&amp;#120;&amp;#97;&amp;#109;&amp;#112;&amp;#108;&amp;#101;&amp;#47;&amp;#120;</div>"#;
    let links = extract_links(html, "https://www.example.com/");
    let urls: Vec<_> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    assert!(
        urls.iter().any(|u| u.contains("pref87.bad.example")),
        "prefilter missed pure double-escaped entity run: {:?}",
        urls
    );
}

#[test]
fn peel_prefilter_skips_on_clean_page() {
    use crate::resource::{
        peel_budget_stats, peel_prefilter_stats, reset_peel_budget_session,
    };
    reset_peel_budget_session();
    let html = r#"<!doctype html><html><head><title>News</title></head>
<body><h1>Hello</h1><p>Marketing copy without IR carriers.</p>
<a href="https://example.com/about">About</a></body></html>"#;
    let links = super::super::super::extract_links(html, "https://example.com/");
    assert!(
        !links.is_empty(),
        "DOM extract should still find the about link"
    );
    let skipped = peel_prefilter_stats();
    let (ran, budget_stop) = peel_budget_stats();
    assert!(
        skipped > 0,
        "expected keyword prefilter skips on clean page, got 0 (ran={ran}, budget_stop={budget_stop})"
    );
    // Full table is 182 peels; skips should be material.
    // #165/#166/#189: carrier-specific + html.contains gates → clean pages skip most peels
    // (empty always-run peels closed in #189; keep a conservative floor).
    assert!(
        skipped >= 160,
        "expected at least 160 prefilter skips on clean marketing HTML after #189, got {skipped} (ran={ran})"
    );
    assert!(
        ran <= 12,
        "expected at most 12 specialized peels to run on clean marketing HTML after #189, got {ran} (skipped={skipped})"
    );
    assert_eq!(budget_stop, 0);
}

#[test]
fn clean_extract_lowercase_folds_bounded() {
    use crate::resource::{
        ascii_lowercase_fold_count, peel_budget_stats, peel_prefilter_stats,
        reset_ascii_lowercase_fold_count, reset_peel_budget_session,
    };
    reset_peel_budget_session();
    reset_ascii_lowercase_fold_count();
    let html = r#"<!doctype html><html><head><title>News</title></head>
<body><h1>Hello</h1><p>Marketing copy without IR carriers.</p>
<a href="https://example.com/about">About</a></body></html>"#;
    let links = super::super::super::extract_links(html, "https://example.com/");
    assert!(!links.is_empty());
    let folds = ascii_lowercase_fold_count();
    let skipped = peel_prefilter_stats();
    let (ran, _) = peel_budget_stats();
    // Full-page extract does DOM work + peels; folds should stay far below pre-#166
    // "one alloc per gate" regime (hundreds). Clean pages should be modest.
    assert!(
        folds < 80,
        "expected bounded TLS lowercase folds on clean extract after #166, got {folds} (skip={skipped} ran={ran})"
    );
    assert!(skipped >= 150, "prefilter skip floor after #166, got {skipped}");
}
