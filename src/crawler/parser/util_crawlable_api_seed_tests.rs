//! `crawlable_api_seed_tests` for parser util (split from util.rs / #2136).
//!
//! **No behavior change** — relocate only.

use super::*;


#[test]
fn api_path_not_crawlable_for_discovery() {
    assert!(!is_crawlable_page_url(
        "https://ap.pdrmtzx.com/api/Service/update"
    ));
    assert!(!is_crawlable_page_url("https://example.com/rest/v1/items"));
    assert!(is_crawlable_page_url("https://example.com/news/index.html"));
}
