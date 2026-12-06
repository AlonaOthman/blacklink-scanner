//! Parser multi-stack / carrier / prefilter extract regression (#2136/#2143).
//!
//! #2143: split fixture matrix vs specialized carriers for file-size.
//! Nested under `tests` (`mod carriers`). **No new peels/fixtures.**

#[path = "tests_carriers_fixtures.rs"]
mod fixtures;
#[path = "tests_carriers_specialized.rs"]
mod specialized;
