//! Crawler: spider, parser peels, discovery, optional headless render.
//!
//! Body/queue/cache budgets come from `crate::resource` (shared with detector/service).

pub mod content;
pub mod discovery;
pub mod http;
pub mod page;
pub mod parser;
pub mod render;
pub mod spider;

pub use spider::Spider;
