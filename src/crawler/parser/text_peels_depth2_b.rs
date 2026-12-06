//! Multi-stack IR depth peels — band B #160–199 orchestrator (#2140).
//!
//! Sub-bands `b1` (#160–179) and `b2` (#180–199). Parent `text_peels_depth2`
//! keeps a single `use b::{{...}}` product path. **No new peels.**

#[path = "text_peels_depth2_b1.rs"]
mod b1;
#[path = "text_peels_depth2_b2.rs"]
mod b2;

// Depth 160–179
pub(in super::super) use b1::{peel_php_java_js_depth_160_urls, peel_php_java_js_depth_161_urls, peel_php_java_js_depth_162_urls, peel_php_java_js_depth_163_urls, peel_php_java_js_depth_164_urls, peel_php_java_js_depth_165_urls, peel_php_java_js_depth_166_urls, peel_php_java_js_depth_167_urls, peel_php_java_js_depth_168_urls, peel_php_java_js_depth_171_urls, peel_php_java_js_depth_172_urls, peel_php_java_js_depth_173_urls, peel_php_java_js_depth_174_urls, peel_php_java_js_depth_175_urls, peel_php_java_js_depth_176_urls, peel_php_java_js_depth_177_urls, peel_php_java_js_depth_178_urls, peel_php_java_js_depth_179_urls};

// Depth 180–199
pub(in super::super) use b2::{peel_php_java_js_depth_180_urls, peel_php_java_js_depth_181_urls, peel_php_java_js_depth_182_urls, peel_php_java_js_depth_183_urls, peel_php_java_js_depth_184_urls, peel_php_java_js_depth_185_urls, peel_php_java_js_depth_186_urls, peel_php_java_js_depth_187_urls, peel_php_java_js_depth_188_urls, peel_php_java_js_depth_189_urls, peel_php_java_js_depth_190_urls, peel_php_java_js_depth_191_urls, peel_php_java_js_depth_192_urls, peel_php_java_js_depth_193_urls, peel_php_java_js_depth_194_urls, peel_php_java_js_depth_195_urls, peel_php_java_js_depth_196_urls, peel_php_java_js_depth_197_urls, peel_php_java_js_depth_198_urls, peel_php_java_js_depth_199_urls};
