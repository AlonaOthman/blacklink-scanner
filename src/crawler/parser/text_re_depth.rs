//! Multi-stack IR depth peel regex cache (#102–#269).
//!
//! #2131: former monolith split into depth bands (`text_re_depth_{a,b,c,d}.rs`).
//! This module is the **single re-export surface** so `text_re_cache` keeps one
//! `text_re_depth::NAME` path (product integrity). **No new patterns.**
//!
//! Keyword-gated peels in `text_peels_depth*.rs` consume these LazyLocks.
//! Defensive absolute-URL recovery only (no host mutation / no exploits).

#[path = "text_re_depth_a.rs"]
mod a;
#[path = "text_re_depth_b.rs"]
mod b;
#[path = "text_re_depth_c.rs"]
mod c;
#[path = "text_re_depth_d.rs"]
mod d;

pub use a::*;
pub use b::*;
pub use c::*;
pub use d::*;
