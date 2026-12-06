//! Multi-stack IR depth peels — band C #200–239 orchestrator (#2139).
//!
//! Sub-bands `c1` (#200–219) and `c2` (#220–239). Parent `text_peels_depth2`
//! keeps a single `use c::{{...}}` product path. **No new peels.**

#[path = "text_peels_depth2_c1.rs"]
mod c1;
#[path = "text_peels_depth2_c2.rs"]
mod c2;

// Depth 200–219
pub(in super::super) use c1::{peel_php_java_js_depth_200_urls, peel_php_java_js_depth_201_urls, peel_php_java_js_depth_202_urls, peel_php_java_js_depth_203_urls, peel_php_java_js_depth_204_urls, peel_php_java_js_depth_205_urls, peel_php_java_js_depth_206_urls, peel_php_java_js_depth_207_urls, peel_php_java_js_depth_208_urls, peel_php_java_js_depth_209_urls, peel_php_java_js_depth_210_urls, peel_php_java_js_depth_211_urls, peel_php_java_js_depth_212_urls, peel_php_java_js_depth_213_urls, peel_php_java_js_depth_214_urls, peel_php_java_js_depth_215_urls, peel_php_java_js_depth_216_urls, peel_php_java_js_depth_217_urls, peel_php_java_js_depth_218_urls, peel_php_java_js_depth_219_urls};

// Depth 220–239
pub(in super::super) use c2::{peel_php_java_js_depth_220_urls, peel_php_java_js_depth_221_urls, peel_php_java_js_depth_222_urls, peel_php_java_js_depth_223_urls, peel_php_java_js_depth_224_urls, peel_php_java_js_depth_225_urls, peel_php_java_js_depth_226_urls, peel_php_java_js_depth_227_urls, peel_php_java_js_depth_228_urls, peel_php_java_js_depth_229_urls, peel_php_java_js_depth_230_urls, peel_php_java_js_depth_231_urls, peel_php_java_js_depth_232_urls, peel_php_java_js_depth_233_urls, peel_php_java_js_depth_234_urls, peel_php_java_js_depth_235_urls, peel_php_java_js_depth_236_urls, peel_php_java_js_depth_237_urls, peel_php_java_js_depth_238_urls, peel_php_java_js_depth_239_urls};
