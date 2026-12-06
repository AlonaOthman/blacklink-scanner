//! Multi-stack IR depth peels — band D #240–269 orchestrator (#2142).
//!
//! Sub-bands `d1` (#240–254) and `d2` (#255–269). Parent `text_peels_depth2`
//! keeps a single `use d::{{...}}` product path. **No new peels.**

#[path = "text_peels_depth2_d1.rs"]
mod d1;
#[path = "text_peels_depth2_d2.rs"]
mod d2;

// Depth 240–254
pub(in super::super) use d1::{peel_php_java_js_depth_251_urls, peel_php_java_js_depth_252_urls, peel_php_java_js_depth_253_urls, peel_php_java_js_depth_254_urls, peel_php_java_js_depth_240_urls, peel_php_java_js_depth_241_urls, peel_php_java_js_depth_242_urls, peel_php_java_js_depth_243_urls, peel_php_java_js_depth_244_urls, peel_php_java_js_depth_245_urls, peel_php_java_js_depth_246_urls, peel_php_java_js_depth_247_urls, peel_php_java_js_depth_248_urls, peel_php_java_js_depth_249_urls, peel_php_java_js_depth_250_urls};

// Depth 255–269
pub(in super::super) use d2::{peel_php_java_js_depth_255_urls, peel_php_java_js_depth_256_urls, peel_php_java_js_depth_257_urls, peel_php_java_js_depth_258_urls, peel_php_java_js_depth_259_urls, peel_php_java_js_depth_260_urls, peel_php_java_js_depth_261_urls, peel_php_java_js_depth_262_urls, peel_php_java_js_depth_263_urls, peel_php_java_js_depth_264_urls, peel_php_java_js_depth_265_urls, peel_php_java_js_depth_266_urls, peel_php_java_js_depth_267_269_urls};
