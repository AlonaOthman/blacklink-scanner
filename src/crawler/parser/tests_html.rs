//! Parser HTML / visibility / smart-dedup extract regression (#2136).
//!
//! Split from monolithic `tests.rs` for file-size maintainability.
//! **No new peels / fixtures** — relocate only.

use super::super::text::extract_links_from_javascript;
use super::super::*;
use crate::model::LinkType;



fn resolved_urls(links: &[ExtractedLink]) -> Vec<String> {
    links
        .iter()
        .filter_map(|link| link.resolved_url.clone())
        .collect()
}

#[test]
fn extracts_links_from_hidden_and_indirect_locations() {
    let html = r#"
        <img srcset="/small.png 1x, https://cdn.bad.example/pixel.png 2x">
        <div data-url="//tracker.bad.example/collect"></div>
        <div data-target="https://target.bad.example/next"></div>
        <div data-lazy-src="//lazy.bad.example/ad.js"></div>
        <script>
            location.replace("https://redirect.bad.example/landing");
            window.open('/internal-preview');
        </script>
        <a href="/go?target=https%3A%2F%2Fnested.bad.example%2Fpayload">go</a>
        <a href="/jump?next=https%253A%252F%252Fdouble.bad.example%252Fencoded">go</a>
        <a href="/out?u=%252F%252Fscheme.bad.example%252Flanding">go</a>
        <a href="/spa#/redirect?target=https%253A%252F%252Ffragment.bad.example%252Fhidden">go</a>
        <script>
            window.__cfg = {
                "escaped": "https:\/\/escaped.bad.example\/path\u003fx\u003d1\u0026y\u003d2",
                "unicode": "https:\u002f\u002funicode.bad.example\u002flanding"
            };
        </script>
        plain text https://raw.bad.example/drop.
    "#;

    let links = extract_links(html, "https://www.example.com/index.html");
    let urls = resolved_urls(&links);

    assert!(urls.contains(&"https://cdn.bad.example/pixel.png".to_string()));
    assert!(urls.contains(&"https://tracker.bad.example/collect".to_string()));
    assert!(urls.contains(&"https://target.bad.example/next".to_string()));
    assert!(urls.contains(&"https://lazy.bad.example/ad.js".to_string()));
    assert!(urls.contains(&"https://redirect.bad.example/landing".to_string()));
    assert!(urls.contains(&"https://nested.bad.example/payload".to_string()));
    assert!(urls.contains(&"https://double.bad.example/encoded".to_string()));
    assert!(urls.contains(&"https://scheme.bad.example/landing".to_string()));
    assert!(urls.contains(&"https://fragment.bad.example/hidden".to_string()));
    assert!(urls.contains(&"https://escaped.bad.example/path?x=1&y=2".to_string()));
    assert!(urls.contains(&"https://unicode.bad.example/landing".to_string()));
    assert!(urls.contains(&"https://raw.bad.example/drop".to_string()));
    assert!(urls.contains(&"https://www.example.com/internal-preview".to_string()));

    let nested = links
        .iter()
        .find(|link| link.resolved_url.as_deref() == Some("https://nested.bad.example/payload"))
        .expect("nested redirect URL should be extracted");
    assert_eq!(nested.source_tag, "redirect-param");
    assert_eq!(nested.link_type, LinkType::External);

    let escaped = links
        .iter()
        .find(|link| {
            link.resolved_url.as_deref() == Some("https://escaped.bad.example/path?x=1&y=2")
        })
        .expect("escaped JSON URL should be extracted");
    assert_eq!(escaped.source_tag, "escaped-url");
}

#[test]
fn extracts_dynamic_page_paths_from_script_and_entity_encoded_text() {
    let html = r#"
        <script>
            window.routes = {
                detail: "detail.php?id=42&amp;from=list",
                login: "../account/login.aspx?returnUrl=%2Fportal%2F",
                javaAction: "./dispatch.do?cmd=open",
                jspPage: "views/report.jsp?year=2026"
            };
        </script>
        <select>
            <option value="search.cfm?q=network">network</option>
        </select>
        <div data-config="{&quot;next&quot;:&quot;https://entity.bad.example/drop?x=1&amp;y=2&quot;}"></div>
    "#;

    let links = extract_links(html, "https://www.example.com/app/list.php?page=1");
    let urls = resolved_urls(&links);

    assert!(urls.contains(&"https://www.example.com/app/detail.php?id=42&from=list".to_string()));
    assert!(urls.contains(
        &"https://www.example.com/account/login.aspx?returnUrl=%2Fportal%2F".to_string()
    ));
    assert!(urls.contains(&"https://www.example.com/app/dispatch.do?cmd=open".to_string()));
    assert!(urls.contains(&"https://www.example.com/app/views/report.jsp?year=2026".to_string()));
    assert!(urls.contains(&"https://www.example.com/app/search.cfm?q=network".to_string()));
    assert!(urls.contains(&"https://entity.bad.example/drop?x=1&y=2".to_string()));

    let dynamic = links
        .iter()
        .find(|link| {
            link.resolved_url.as_deref()
                == Some("https://www.example.com/app/detail.php?id=42&from=list")
        })
        .expect("quoted dynamic page path should be extracted");
    assert_eq!(dynamic.source_tag, "javascript");
}

#[test]
fn extracts_non_visible_security_relevant_url_containers() {
    let html = r#"
        <iframe srcdoc="&lt;a href=&quot;https://srcdoc.bad.example/drop&quot;&gt;x&lt;/a&gt;"></iframe>
        <!-- legacy entry moved from old-login.jsp?next=https%3A%2F%2Fcomment.bad.example%2F -->
        <input type="hidden" value="https://hidden.bad.example/payload">
        <option value="../admin/review.aspx?id=7">review</option>
        <textarea>/workflow/dispatch.do?cmd=next</textarea>
    "#;

    let links = extract_links(html, "https://www.example.com/app/index.php");
    let urls = resolved_urls(&links);

    assert!(urls.contains(&"https://srcdoc.bad.example/drop".to_string()));
    assert!(urls.contains(
        &"https://www.example.com/app/old-login.jsp?next=https%3A%2F%2Fcomment.bad.example%2F"
            .to_string()
    ));
    assert!(urls.contains(&"https://comment.bad.example/".to_string()));
    assert!(urls.contains(&"https://hidden.bad.example/payload".to_string()));
    assert!(urls.contains(&"https://www.example.com/admin/review.aspx?id=7".to_string()));
    assert!(urls.contains(&"https://www.example.com/workflow/dispatch.do?cmd=next".to_string()));

    let srcdoc = links
        .iter()
        .find(|link| link.resolved_url.as_deref() == Some("https://srcdoc.bad.example/drop"))
        .expect("srcdoc URL should be extracted");
    let comment = links
        .iter()
        .find(|link| {
            link.resolved_url.as_deref()
                == Some("https://www.example.com/app/old-login.jsp?next=https%3A%2F%2Fcomment.bad.example%2F")
        })
        .expect("comment page path should be extracted");
    let value = links
        .iter()
        .find(|link| link.resolved_url.as_deref() == Some("https://hidden.bad.example/payload"))
        .expect("hidden value URL should be extracted");

    assert_eq!(srcdoc.source_tag, "srcdoc");
    assert_eq!(comment.source_tag, "comment-page");
    assert_eq!(value.source_tag, "value-url");
}

#[test]
fn extracts_event_handlers_get_forms_and_javascript_bundle_urls() {
    let html = r#"
        <a href="https://visible.example/" onclick="location.href='https://event.bad.example/drop'">open</a>
        <button onclick="window.open('../promo/landing.php?u=https%3A%2F%2Fevent2.bad.example%2F')">go</button>
        <form method="get" action="/search.php?section=all">
            <input type="hidden" name="next" value="https://form.bad.example/drop">
            <input name="q" value="blacklink">
            <input type="checkbox" name="debug" value="1">
            <input type="checkbox" name="checked" value="yes" checked>
        </form>
    "#;

    let links = extract_links(html, "https://www.example.com/app/index.php");
    let urls = resolved_urls(&links);

    assert!(urls.contains(&"https://event.bad.example/drop".to_string()));
    assert!(urls.contains(
        &"https://www.example.com/promo/landing.php?u=https%3A%2F%2Fevent2.bad.example%2F"
            .to_string()
    ));
    assert!(urls.contains(&"https://event2.bad.example/".to_string()));
    assert!(urls.contains(
        &"https://www.example.com/search.php?section=all&next=https%3A%2F%2Fform.bad.example%2Fdrop&q=blacklink&checked=yes"
            .to_string()
    ));

    let js = r#"
        const api = "https://bundle.bad.example/drop";
        const page = "../legacy/report.aspx?id=9";
        window.location.replace('/go.php?to=https%3A%2F%2Fbundle2.bad.example%2F');
    "#;
    let bundle_links = extract_links_from_javascript(js, "https://www.example.com/assets/app.js");
    let bundle_urls = resolved_urls(&bundle_links);

    assert!(bundle_urls.contains(&"https://bundle.bad.example/drop".to_string()));
    assert!(bundle_urls.contains(&"https://www.example.com/legacy/report.aspx?id=9".to_string()));
    assert!(bundle_urls.contains(&"https://bundle2.bad.example/".to_string()));
    assert!(bundle_links
        .iter()
        .any(|link| link.source_tag == "js-bundle"));
    assert!(bundle_links
        .iter()
        .any(|link| link.source_tag == "js-redirect"));
}

#[test]
fn low_visibility_styles_mark_links_as_non_visible() {
    let html = r#"
        <a href="https://hidden1.bad.example/" style="clip-path: inset(50%)">x</a>
        <a href="https://hidden2.bad.example/" style="position:absolute;left:-9999px">x</a>
        <a href="https://hidden3.bad.example/" aria-hidden="true">x</a>
        <iframe src="https://hidden4.bad.example/" width="0" height="0"></iframe>
        <a href="https://hidden5.bad.example/" style="filter:opacity(0)">x</a>
        <div style="max-height:1px;overflow:hidden"><a href="https://hidden6.bad.example/">x</a></div>
    "#;

    let links = extract_links(html, "https://www.example.com/");

    for host in [
        "https://hidden1.bad.example/",
        "https://hidden2.bad.example/",
        "https://hidden3.bad.example/",
        "https://hidden4.bad.example/",
        "https://hidden5.bad.example/",
        "https://hidden6.bad.example/",
    ] {
        let link = links
            .iter()
            .find(|link| link.resolved_url.as_deref() == Some(host))
            .expect("hidden link should be extracted");
        assert!(!link.visible, "{host} should be non-visible");
    }
}

#[test]
fn nested_parent_hide_marks_child_links_non_visible() {
    let html = r#"
        <div style="display:none"><a href="https://parenthide.bad.example/a">x</a></div>
        <div style="position:absolute;left:-9999px"><a href="https://offscreen.bad.example/b">x</a></div>
        <div style="font-size:0"><a href="https://zerofont.bad.example/c">x</a></div>
        <div hidden><a href="https://attrhidden.bad.example/d">x</a></div>
        <a href="https://visible.ok.example/ok">ok</a>
    "#;
    let links = extract_links(html, "https://www.example.com/");
    for host in [
        "parenthide.bad.example",
        "offscreen.bad.example",
        "zerofont.bad.example",
        "attrhidden.bad.example",
    ] {
        let link = links
            .iter()
            .find(|l| l.resolved_url.as_deref().unwrap_or("").contains(host))
            .unwrap_or_else(|| panic!("missing {host}"));
        assert!(
            !link.visible,
            "{host} should inherit parent hide visibility, got visible={}",
            link.visible
        );
    }
    let ok = links
        .iter()
        .find(|l| {
            l.resolved_url
                .as_deref()
                .unwrap_or("")
                .contains("visible.ok.example")
        })
        .expect("visible control");
    assert!(ok.visible, "control link should remain visible");
}

#[test]
fn extracts_http_refresh_header_target() {
    let link = extract_refresh_header_link(
        "0; URL='../jump.php?to=https%3A%2F%2Frefresh.bad.example%2F'",
        "https://www.example.com/app/index.php",
    )
    .expect("refresh header target should be extracted");

    assert_eq!(
        link.resolved_url.as_deref(),
        Some("https://www.example.com/jump.php?to=https%3A%2F%2Frefresh.bad.example%2F")
    );
    assert_eq!(link.source_tag, "http-refresh");
}

#[test]
fn extracts_canonical_url_and_resource_link_context() {
    let html = r#"
        <link rel="canonical" href="/articles/story?utm_source=noise">
        <link rel="stylesheet preload" href="https://cdn.example.com/site.css?v=1">
        <a href="/articles/story?ref=nav">story</a>
    "#;

    let canonical = extract_canonical_url(html, "https://www.example.com/index.html").unwrap();
    let links = extract_links(html, "https://www.example.com/index.html");
    let canonical_link = links
        .iter()
        .find(|link| link.source_tag == "canonical")
        .expect("canonical link should be extracted");
    let resource_link = links
        .iter()
        .find(|link| {
            link.resolved_url
                .as_deref()
                .is_some_and(|url| url.starts_with("https://cdn.example.com/site.css"))
        })
        .expect("stylesheet link should be extracted");

    assert_eq!(canonical, "https://www.example.com/articles/story");
    assert_eq!(canonical_link.source_tag, "canonical");
    assert_eq!(resource_link.source_tag, "link-resource");
}

#[test]
fn extracts_meta_and_structured_data_links() {
    let html = r#"
        <meta property="og:url" content="/news/story">
        <meta name="twitter:url" content="https://social.example/post">
        <meta property="og:image" content="https://cdn.example.com/story.jpg">
        <script type="application/ld+json">
        {
            "@context": "https://schema.org",
            "@type": "Organization",
            "url": "https://www.example.com/about",
            "sameAs": [
                "https://profiles.example.org/company",
                "not a url"
            ],
            "logo": {
                "url": "/assets/logo.svg"
            }
        }
        </script>
    "#;

    let links = extract_links(html, "https://www.example.com/index.html");
    let urls = resolved_urls(&links);

    assert!(urls.contains(&"https://www.example.com/news/story".to_string()));
    assert!(urls.contains(&"https://social.example/post".to_string()));
    assert!(urls.contains(&"https://www.example.com/about".to_string()));
    assert!(urls.contains(&"https://profiles.example.org/company".to_string()));
    assert!(urls.contains(&"https://www.example.com/assets/logo.svg".to_string()));

    let og_url = links
        .iter()
        .find(|link| link.resolved_url.as_deref() == Some("https://www.example.com/news/story"))
        .expect("og:url should be extracted");
    let same_as = links
        .iter()
        .find(|link| link.resolved_url.as_deref() == Some("https://profiles.example.org/company"))
        .expect("JSON-LD sameAs URL should be extracted");

    assert_eq!(og_url.source_tag, "meta-url");
    assert_eq!(same_as.source_tag, "structured-data");
}

#[test]
fn extracts_standard_html_url_bearing_attributes() {
    let html = r#"
        <object data="/widgets/chart.html"></object>
        <embed src="https://media.example.net/player"></embed>
        <track src="/captions.vtt">
        <form><button formaction="/submit-alt">go</button></form>
        <input formaction="https://forms.example.org/post">
        <blockquote cite="https://source.example/article"></blockquote>
        <q cite="/quote-source"></q>
    "#;

    let links = extract_links(html, "https://www.example.com/page.html");
    let urls = resolved_urls(&links);

    assert!(urls.contains(&"https://www.example.com/widgets/chart.html".to_string()));
    assert!(urls.contains(&"https://media.example.net/player".to_string()));
    assert!(urls.contains(&"https://www.example.com/captions.vtt".to_string()));
    assert!(urls.contains(&"https://www.example.com/submit-alt".to_string()));
    assert!(urls.contains(&"https://forms.example.org/post".to_string()));
    assert!(urls.contains(&"https://source.example/article".to_string()));
    assert!(urls.contains(&"https://www.example.com/quote-source".to_string()));

    let object_link = links
        .iter()
        .find(|link| {
            link.resolved_url.as_deref() == Some("https://www.example.com/widgets/chart.html")
        })
        .expect("object data should be extracted");
    let cite_link = links
        .iter()
        .find(|link| link.resolved_url.as_deref() == Some("https://source.example/article"))
        .expect("cite URL should be extracted");

    assert_eq!(object_link.source_tag, "object");
    assert_eq!(cite_link.source_tag, "blockquote");
}

#[test]
fn honors_document_base_href_for_relative_links() {
    let html = r#"
        <base href="/docs/v1/">
        <link rel="canonical" href="guide/index.html?utm_source=noise">
        <a href="guide/page.html">guide</a>
        <script>window.open('next.html')</script>
    "#;

    let links = extract_links(html, "https://www.example.com/root/index.html");
    let urls = resolved_urls(&links);
    let canonical = extract_canonical_url(html, "https://www.example.com/root/index.html").unwrap();

    assert_eq!(canonical, "https://www.example.com/docs/v1/guide/");
    assert!(urls.contains(&"https://www.example.com/docs/v1/guide/page.html".to_string()));
    assert!(urls.contains(&"https://www.example.com/docs/v1/next.html".to_string()));
}

#[test]
fn treats_associated_subdomains_as_internal_scope() {
    let html = r#"<a href="https://static.example.com/page"></a>"#;
    let links = extract_links(html, "https://www.example.com/");

    assert_eq!(links.len(), 1);
    assert_eq!(links[0].link_type, LinkType::Internal);
}

#[test]
fn crawlable_page_url_filters_assets_and_api_paths() {
    assert!(is_crawlable_page_url("https://www.example.com/"));
    assert!(is_crawlable_page_url("https://www.example.com/news/story"));
    assert!(is_crawlable_page_url("https://www.example.com/index.html"));
    assert!(is_crawlable_page_url("https://www.example.com/page.cfm"));

    assert!(!is_crawlable_page_url("https://www.example.com/logo.png"));
    assert!(!is_crawlable_page_url("https://www.example.com/app.js"));
    assert!(!is_crawlable_page_url(
        "https://www.example.com/wp-json/wp/v2/pages/1"
    ));
    assert!(!is_crawlable_page_url(
        "https://www.example.com/rest/v1/search"
    ));
    assert!(!is_crawlable_page_url("https://www.example.com/graphql"));
}

#[test]
fn smart_dedup_ignores_noisy_query_params() {
    let a = crawl_dedup_key(
        "https://www.example.com/article?id=7&FORM=HDRSC1&utm_source=news",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key(
        "https://www.example.com/article?utm_campaign=x&id=7&fbclid=abc",
        "smart",
    )
    .unwrap();

    assert_eq!(a, b);
    assert_eq!(a, "https://www.example.com/article?id=7");
}

#[test]
fn smart_dedup_keeps_content_changing_params() {
    let a = crawl_dedup_key("https://www.example.com/article?id=one&FORM=A", "smart").unwrap();
    let b = crawl_dedup_key("https://www.example.com/article?id=two&FORM=A", "smart").unwrap();

    assert_ne!(a, b);
}

#[test]
fn smart_dedup_collapses_search_result_variants() {
    let a = crawl_dedup_key(
        "https://cn.bing.com/dict/search?q=qfc+weekly+ads&FORM=HDRSC6&filters=x",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key(
        "https://cn.bing.com/dict/search?q=another&FORM=HDRSC7&WT.mc_id=tracking",
        "smart",
    )
    .unwrap();

    assert_eq!(a, b);
    assert_eq!(a, "https://cn.bing.com/dict/search");
}

#[test]
fn smart_dedup_drops_common_marketing_and_version_params() {
    let a = crawl_dedup_key(
        "https://www.microsoft.com/en-us/?icid=mscom_marcom&linkid=123&WT.mc_id=x",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key("https://www.microsoft.com/en-us/", "smart").unwrap();
    let c = crawl_dedup_key("https://wordpress.org/?ver=6.5.1", "smart").unwrap();
    let d = crawl_dedup_key("https://wordpress.org/", "smart").unwrap();

    assert_eq!(a, b);
    assert_eq!(c, d);
}

#[test]
fn smart_dedup_collapses_ecommerce_search_and_facets() {
    let a = crawl_dedup_key(
        "https://www.jd.com/Search?keyword=laptop&wq=laptop&pvid=abc&enc=utf-8",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key(
        "https://www.jd.com/Search?keyword=phone&wq=phone&pvid=def&enc=utf-8",
        "smart",
    )
    .unwrap();
    let c = crawl_dedup_key(
        "https://stackoverflow.com/questions?tab=Newest&page=3&utm_source=x",
        "smart",
    )
    .unwrap();
    let d = crawl_dedup_key(
        "https://stackoverflow.com/questions?tab=Votes&page=4",
        "smart",
    )
    .unwrap();

    assert_eq!(a, b);
    assert_eq!(a, "https://www.jd.com/Search");
    assert_eq!(c, d);
    assert_eq!(c, "https://stackoverflow.com/questions");
}

#[test]
fn smart_dedup_drops_news_campaign_params() {
    let a = crawl_dedup_key(
        "https://www.sohu.com/a/1046160983_114988?scm=x&pcm=y&edtcode=z&link=promo",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key("https://www.sohu.com/a/1046160983_114988", "smart").unwrap();
    let c = crawl_dedup_key(
        "https://www.theguardian.com/weekly?intcmp=x&at_medium=email&refpvid=y",
        "smart",
    )
    .unwrap();
    let d = crawl_dedup_key("https://www.theguardian.com/weekly", "smart").unwrap();

    assert_eq!(a, b);
    assert_eq!(c, d);
}

#[test]
fn dedup_canonicalizes_index_pages_and_path_parameters() {
    let a = crawl_dedup_key("https://Example.COM/index.html;jsessionid=abc", "smart").unwrap();
    let b = crawl_dedup_key("https://example.com/", "smart").unwrap();

    assert_eq!(a, b);
    assert_eq!(a, "https://example.com/");
}

#[test]
fn smart_dedup_keeps_redirect_params() {
    let a = crawl_dedup_key(
        "https://www.example.com/go?target=https%3A%2F%2Fa.example%2F&FORM=A",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key(
        "https://www.example.com/go?target=https%3A%2F%2Fb.example%2F&FORM=A",
        "smart",
    )
    .unwrap();

    assert_ne!(a, b);
}

#[test]
fn smart_dedup_keeps_double_encoded_redirect_params() {
    let a = crawl_dedup_key(
        "https://www.example.com/go?next=https%253A%252F%252Fa.example%252Fx&utm_source=x",
        "smart",
    )
    .unwrap();
    let b = crawl_dedup_key(
        "https://www.example.com/go?next=https%253A%252F%252Fb.example%252Fy&utm_source=x",
        "smart",
    )
    .unwrap();

    assert_ne!(a, b);
    assert!(a.contains("next="));
}

#[test]
fn path_dedup_ignores_all_query_params() {
    let a = crawl_dedup_key("https://www.example.com/item?id=1", "path").unwrap();
    let b = crawl_dedup_key("https://www.example.com/item?id=2&utm_source=x", "path").unwrap();

    assert_eq!(a, b);
    assert_eq!(a, "https://www.example.com/item");
}

#[test]
fn full_dedup_keeps_meaningful_query_params() {
    let key = crawl_dedup_key(
        "https://www.example.com/item?id=1&utm_source=x&fbclid=y",
        "full",
    )
    .unwrap();

    assert_eq!(key, "https://www.example.com/item?id=1");
}
