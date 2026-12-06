//! `host_plausibility_tests` for parser util (split from util.rs / #2136).
//!
//! **No behavior change** — relocate only.

use super::*;


#[test]
fn plausible_host_accepts_real_domains_and_ipv4() {
    assert!(is_plausible_http_host("www.baidu.com"));
    assert!(is_plausible_http_host("cdn.sohucs.com"));
    assert!(is_plausible_http_host("beian.miit.gov.cn"));
    assert!(is_plausible_http_host("1.2.3.4"));
    assert!(is_plausible_http_host("localhost"));
    assert!(is_plausible_http_host("m149-download-url.bad.example"));
}

#[test]
fn plausible_host_rejects_obfuscation_noise() {
    assert!(!is_plausible_http_host("asc_ffjgebm"));
    assert!(!is_plausible_http_host("autoplaytime"));
    assert!(!is_plausible_http_host("--"));
    assert!(!is_plausible_http_host("1.2.3.999"));
    assert!(!is_plausible_http_host("01.2.3.4"));
    assert!(!is_plausible_http_host("asc_ffjhebm&lt%3be"));
    assert!(!is_plausible_http_host("bj.leju.com?source=x"));
    assert!(!is_plausible_http_host(""));
    assert!(!is_plausible_http_host("not_a_domain"));
}

#[test]
fn rejects_js_dom_api_hosts() {
    assert!(!is_plausible_http_host("document.getelementbyid"));
    assert!(!is_plausible_http_host("document.getElementById"));
    assert!(!is_plausible_http_host("window.location"));
    assert!(!is_plausible_http_host("console.log"));
    assert!(!is_plausible_http_host("json.parse"));
    assert!(is_plausible_http_host("docs.google.com"));
    assert!(is_plausible_http_host("cdn.documentcloud.example"));
    // Multi-label DNS must not be swallowed by json./window. prefix FP gate.
    assert!(is_plausible_http_host("json.bad.example"));
    assert!(is_plausible_http_host("json2.bad.example"));
    assert!(is_plausible_http_host("hybrid.json.bad.example"));
}

#[test]
fn host_hint_extracts_and_skip_sohu_noise() {
    assert_eq!(
        absolute_or_protocol_relative_host_hint("//cdn.sohucs.com/a.jpg"),
        Some("cdn.sohucs.com")
    );
    assert_eq!(
        absolute_or_protocol_relative_host_hint("https://www.baidu.com:443/path"),
        Some("www.baidu.com")
    );
    assert_eq!(
        absolute_or_protocol_relative_host_hint("//asc_ffJgeBM<e<GfBF:@>Lgjfig"),
        Some("asc_ffJgeBM")
    );
    assert!(should_skip_raw_link(
        "//asc_ffJneBM&lt;e&lt;GfBF:@&gt;Lgjfigimgnhmfngghggn;np?x"
    ));
    assert!(should_skip_raw_link("//asc_AMMILqffJheBM"));
    assert!(should_skip_raw_link(
        "//asc_ffJgeBM&lt;e&lt;GfBF:@&gt;Lghfigimgnhlf?=?g"
    ));
    assert!(!should_skip_raw_link("https://www.baidu.com/"));
    assert!(!should_skip_raw_link(
        "//5b0988e595225.cdn.sohucs.com/a.jpg"
    ));
    assert!(should_skip_raw_link("//document.getElementById("));
    assert!(should_skip_raw_link("//autoPlayTime"));
    assert!(should_skip_raw_link("https://window.location/href"));
}

#[test]
fn sohu_style_raw_urls_do_not_emit_asc_hosts() {
    use crate::model::ExtractedLink;
    use url::Url;

    let html_snippet = r#"
        <img data-src="//asc_ffJneBM&lt;e&lt;GfBF:@&gt;Lgjfigimgnhmfngghggn;np?mk&gt;jlo" />
        <img data-src="//5b0988e595225.cdn.sohucs.com/avatar/picon/x.jpg" />
        <a href="https://www.12377.cn/">report</a>
        {"cover":["//asc_ffJpeBM<e<GfBF:@>Lgjfigimgnhlfn:<pll>"]}
    "#;
    // Drive through the same push path used by raw-url peel.
    let base = Url::parse("https://www.sohu.com/").unwrap();
    let mut links: Vec<ExtractedLink> = Vec::new();
    for raw in [
        "//asc_ffJneBM&lt;e&lt;GfBF:@&gt;Lgjfigimgnhmfngghggn;np?mk&gt;jlo",
        "//5b0988e595225.cdn.sohucs.com/avatar/picon/x.jpg",
        "https://www.12377.cn/",
        "//asc_ffJpeBM<e<GfBF:@>Lgjfigimgnhlfn:<pll>",
    ] {
        push_link(raw, "raw-url", false, &base, "sohu.com", &mut links);
    }
    let hosts: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.as_deref())
        .filter_map(|u| Url::parse(u).ok())
        .filter_map(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .collect();
    assert!(
        hosts
            .iter()
            .all(|h| !h.starts_with("asc_") && h.contains('.')),
        "unexpected hosts: {hosts:?}"
    );
    assert!(
        hosts.iter().any(|h| h.contains("cdn.sohucs.com")),
        "{hosts:?}"
    );
    assert!(hosts.iter().any(|h| h == "www.12377.cn"), "{hosts:?}");
    let _ = html_snippet; // document realistic sohu shape
}
