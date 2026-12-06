//! Composite + golden extract matrix (#2132).
//!
//! Split from monolithic `tests_stack.rs` for file-size / maintainability.
//! **No new peels / no new fixtures in this slice** — relocate only.

use super::super::text::extract_links_from_javascript;
use super::super::*;
use std::path::PathBuf;

#[test]
fn php_ir_composite_multi_carrier_depth() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("php/ir-composite.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "ir-hide.bad.example",
        "ir-loc.bad.example",
        "ir-inc.bad.example",
        "ir-b64.bad.example",
        "ir-fgc.bad.example",
        "ir-curl.bad.example",
        "ir-comment.bad.example",
        "ir-ent.bad.example",
        "ir-fetch.bad.example",
        "ir-linkel.bad.example",
        "ir-write.bad.example",
        "ir-impmap.bad.example",
        "ir-modpreload.bad.example",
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
            || tags.contains("importmap")
            || tags.contains("modulepreload"),
        "expected multi-stack provenance tags, have {:?}",
        tags
    );
    assert!(tags.contains("importmap") || tags.contains("modulepreload"));
}

#[test]
fn jsp_ir_java_composite_multi_carrier_depth() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("jsp/ir-java-composite.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/app/index.jsp");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "jcomp89-hide.bad.example",
        "jcomp89-rt.bad.example",
        "jcomp89-url.bad.example",
        "jcomp89-runtime.bad.example",
        "jcomp89-jsoup.bad.example",
        "jcomp89-b64.bad.example",
        "jcomp89-sendredir.bad.example",
        "jcomp89-location.bad.example",
        "jcomp89-sb.bad.example",
        "jcomp89-cl.bad.example",
        "jcomp89-jspinc.bad.example",
        "jcomp89-cimport.bad.example",
        "jcomp89-credirect.bad.example",
        "jcomp89-fm.bad.example",
        "jcomp89-vel.bad.example",
        "jcomp89-comment.bad.example",
        "jcomp89-ent.bad.example",
        "jcomp89-fetch.bad.example",
        "jcomp89-beacon.bad.example",
        "jcomp89-es.bad.example",
        "jcomp89-dom.bad.example",
        "jcomp89-linkel.bad.example",
        "jcomp89-write.bad.example",
        "jcomp89-import.bad.example",
        "jcomp89-css.bad.example",
        "jcomp89-impmap.bad.example",
        "jcomp89-modpreload.bad.example",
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
        "expected server-injection, have {:?}",
        tags
    );
    assert!(
        tags.contains("importmap") || tags.contains("modulepreload"),
        "expected modern static carriers, have {:?}",
        tags
    );
    assert!(
        tags.contains("template-injection")
            || tags
                .iter()
                .any(|t| t.starts_with("c:") || *t == "template-injection"),
        "expected template-family provenance, have {:?}",
        tags
    );
}

#[test]
fn aspnet_ir_composite_multi_carrier_depth() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("asp/ir-aspnet-composite.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/page.aspx");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "acomp90-hide.bad.example",
        "acomp90-transfer.bad.example",
        "acomp90-execute.bad.example",
        "acomp90-dlstr.bad.example",
        "acomp90-dlfile.bad.example",
        "acomp90-dldata.bad.example",
        "acomp90-openread.bad.example",
        "acomp90-wreq.bad.example",
        "acomp90-hwr.bad.example",
        "acomp90-getasync.bad.example",
        "acomp90-getstr.bad.example",
        "acomp90-postasync.bad.example",
        "acomp90-restsharp.bad.example",
        "acomp90-restreq.bad.example",
        "acomp90-flurl.bad.example",
        "acomp90-redir.bad.example",
        "acomp90-addheader.bad.example",
        "acomp90-appendheader.bad.example",
        "acomp90-mvc-redir.bad.example",
        "acomp90-mvc-redirperm.bad.example",
        "acomp90-minimal-redir.bad.example",
        "acomp90-process.bad.example",
        "acomp90-winhttp.bad.example",
        "acomp90-msxml.bad.example",
        "acomp90-iwr.bad.example",
        "acomp90-irm.bad.example",
        "acomp90-bits.bad.example",
        "acomp90-htmlraw.bad.example",
        "acomp90-reginc.bad.example",
        "acomp90-resolve.bad.example",
        "acomp90-nav.bad.example",
        "acomp90-b64.bad.example",
        "acomp90-comment.bad.example",
        "acomp90-ent.bad.example",
        "acomp90-fetch.bad.example",
        "acomp90-beacon.bad.example",
        "acomp90-es.bad.example",
        "acomp90-dom.bad.example",
        "acomp90-linkel.bad.example",
        "acomp90-write.bad.example",
        "acomp90-import.bad.example",
        "acomp90-css.bad.example",
        "acomp90-impmap.bad.example",
        "acomp90-modpreload.bad.example",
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
        "expected server-injection, have {:?}",
        tags
    );
    assert!(
        tags.contains("importmap") || tags.contains("modulepreload"),
        "expected modern static carriers, have {:?}",
        tags
    );
}

#[test]
fn static_ir_composite_multi_carrier_depth() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-static-composite.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "scomp91-hide.bad.example",
        "scomp91-refresh.bad.example",
        "scomp91-og.bad.example",
        "scomp91-ld.bad.example",
        "scomp91-ldc.bad.example",
        "scomp91-impmap.bad.example",
        "scomp91-modpreload.bad.example",
        "scomp91-cssbg.bad.example",
        "scomp91-css.bad.example",
        "scomp91-cloak.bad.example",
        "scomp91-comment.bad.example",
        "scomp91-ent.bad.example",
        "scomp91-a.bad.example",
        "scomp91-ping.bad.example",
        "scomp91-srcdoc.bad.example",
        "scomp91-sw.bad.example",
        "scomp91-fetch.bad.example",
        "scomp91-beacon.bad.example",
        "scomp91-es.bad.example",
        "scomp91-pixel.bad.example",
        "scomp91-dom.bad.example",
        "scomp91-linkel.bad.example",
        "scomp91-write.bad.example",
        "scomp91-import.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
    let tags: std::collections::HashSet<&str> =
        links.iter().map(|l| l.source_tag.as_str()).collect();
    assert!(
        tags.contains("importmap") || tags.contains("modulepreload"),
        "expected modern static carriers, have {:?}",
        tags
    );
    assert!(
        tags.contains("comment-injection")
            || tags.contains("meta-refresh")
            || tags.contains("srcdoc"),
        "expected static injection/meta carriers, have {:?}",
        tags
    );
}

#[test]
fn golden_extract_matrix_per_stack() {
    use serde_json::Value;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let golden_dir = root.join("golden");
    let mut specs: Vec<PathBuf> = std::fs::read_dir(&golden_dir)
        .unwrap_or_else(|e| panic!("read golden dir {}: {}", golden_dir.display(), e))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("json"))
        .collect();
    specs.sort();
    assert!(
        !specs.is_empty(),
        "expected golden JSON specs under {}",
        golden_dir.display()
    );

    for spec_path in specs {
        let raw = std::fs::read_to_string(&spec_path)
            .unwrap_or_else(|e| panic!("read {}: {}", spec_path.display(), e));
        let v: Value = serde_json::from_str(&raw)
            .unwrap_or_else(|e| panic!("parse {}: {}", spec_path.display(), e));
        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("?");
        let rel = v
            .get("path")
            .and_then(|x| x.as_str())
            .unwrap_or_else(|| panic!("{id}: missing path"));
        let base = v
            .get("base_url")
            .and_then(|x| x.as_str())
            .unwrap_or("https://www.example.com/");
        let hosts: Vec<&str> = v
            .get("must_contain_hosts")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(|h| h.as_str()).collect())
            .unwrap_or_default();
        let exact_urls: Vec<&str> = v
            .get("must_contain_urls")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(|h| h.as_str()).collect())
            .unwrap_or_default();
        let tags: Vec<&str> = v
            .get("must_source_tags_any")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(|h| h.as_str()).collect())
            .unwrap_or_default();
        let tags_all: Vec<&str> = v
            .get("must_source_tags_all")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(|h| h.as_str()).collect())
            .unwrap_or_default();
        assert!(!hosts.is_empty(), "{id}: empty must_contain_hosts");

        let path = root.join(rel);
        let html = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{id}: read {}: {}", path.display(), e));
        let links = if rel.ends_with(".js") {
            extract_links_from_javascript(&html, base)
        } else {
            extract_links(&html, base)
        };
        let url_set: std::collections::HashSet<String> = links
            .iter()
            .filter_map(|l| l.resolved_url.clone())
            .collect();
        let mut sorted_urls: Vec<String> = url_set.iter().cloned().collect();
        sorted_urls.sort();
        let joined = sorted_urls.join("\n");
        for host in hosts {
            assert!(
                joined.contains(host),
                "golden {id} missing host {host} in {rel}; got:\n{joined}"
            );
        }
        for exact in exact_urls {
            let hit = url_set.iter().any(|u| {
                u == exact
                    || u.starts_with(&format!("{exact}?"))
                    || u.starts_with(&format!("{exact}#"))
            });
            assert!(
                hit || url_set.contains(exact),
                "golden {id} missing exact URL {exact} in {rel}; got:\n{joined}"
            );
        }
        assert!(
            links.iter().all(|l| !l.source_tag.is_empty()),
            "golden {id}: empty source_tag"
        );
        if !tags.is_empty() {
            let present: std::collections::HashSet<&str> =
                links.iter().map(|l| l.source_tag.as_str()).collect();
            let hit = tags.iter().any(|t| present.contains(*t));
            assert!(
                hit,
                "golden {id}: expected one of source_tags {tags:?}, have {:?}",
                present
            );
        }
        if !tags_all.is_empty() {
            let present: std::collections::HashSet<&str> =
                links.iter().map(|l| l.source_tag.as_str()).collect();
            for need in &tags_all {
                assert!(
                    present.contains(*need),
                    "golden {id}: missing required source_tag {need}, have {:?}",
                    present
                );
            }
        }
        assert!(
            links
                .iter()
                .any(|l| matches!(l.link_type, LinkType::External)),
            "golden {id}: expected external link"
        );
    }
}
