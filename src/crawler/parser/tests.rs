//! Parser extract regression tests (fixtures + golden matrix).
//!
//! #2136: split into HTML/dedup (`tests_html`) and multi-stack/carrier
//! (`tests_carriers`) modules for file-size maintainability.
//! Originally split from mod.rs (#94). **No new peels/fixtures.**

#[path = "tests_html.rs"]
mod html;
#[path = "tests_carriers.rs"]
mod carriers;
