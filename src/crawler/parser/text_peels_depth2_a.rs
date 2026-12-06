//! Multi-stack IR depth peels — band A #120–159 orchestrator (#2141).
//!
//! Sub-bands `a1` (#120–139) and `a2` (#140–159). Parent `text_peels_depth2`
//! keeps a single `use a::{{...}}` product path. **No new peels.**

#[path = "text_peels_depth2_a1.rs"]
mod a1;
#[path = "text_peels_depth2_a2.rs"]
mod a2;

// Depth 120–139
pub(in super::super) use a1::{peel_php_java_js_depth_120_urls, peel_php_java_js_depth_121_urls, peel_php_java_js_depth_122_urls, peel_php_java_js_depth_123_urls, peel_php_java_js_depth_124_urls, peel_php_java_js_depth_125_urls, peel_php_java_js_depth_126_urls, peel_php_java_js_depth_127_urls, peel_php_java_js_depth_128_urls, peel_php_java_js_depth_129_urls, peel_php_java_js_depth_130_urls, peel_php_java_js_depth_131_urls, peel_php_java_js_depth_132_urls, peel_php_java_js_depth_133_urls, peel_php_java_js_depth_134_urls, peel_php_java_js_depth_135_urls, peel_php_java_js_depth_136_urls, peel_php_java_js_depth_137_urls, peel_php_java_js_depth_138_urls, peel_php_java_js_depth_139_urls};

// Depth 140–159
pub(in super::super) use a2::{peel_php_java_js_depth_140_urls, peel_php_java_js_depth_141_urls, peel_php_java_js_depth_142_urls, peel_php_java_js_depth_143_urls, peel_php_java_js_depth_144_urls, peel_php_java_js_depth_145_urls, peel_php_java_js_depth_146_urls, peel_php_java_js_depth_147_urls, peel_php_java_js_depth_148_urls, peel_php_java_js_depth_149_urls, peel_php_java_js_depth_150_urls, peel_php_java_js_depth_151_urls, peel_php_java_js_depth_152_urls, peel_php_java_js_depth_153_urls, peel_php_java_js_depth_154_urls, peel_php_java_js_depth_155_urls, peel_php_java_js_depth_156_urls, peel_php_java_js_depth_157_urls, peel_php_java_js_depth_158_urls, peel_php_java_js_depth_159_urls};
