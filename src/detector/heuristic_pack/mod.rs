//! Declarative heuristic-pack (v1): detection-as-data URL heuristics.
//!
//! Packs sit on top of built-in named modules (`heuristics.rs`). They are
//! defensive IR data only — match indicators on extracted URLs, never execute
//! remote content and do not generate exploits.
//!
//! Schema: `blacklink.heuristic-pack.v1`
//!
//! Optional enterprise integrity (mirrors `.bltip`):
//! - `payload_sha256`: SHA-256 of canonical pack body (schema/id/description/rules)
//! - `signature_alg` / `signature`: HMAC-SHA256 over the hex `payload_sha256`
//!
//! Unsigned packs remain valid by default (air-gapped IR first).

mod compile;
mod parse;
mod sign;
mod types;

pub use sign::{
    compute_payload_sha256, resolve_hpack_signing_key, sign_heuristic_pack_file,
    verify_heuristic_pack_file,
};
pub use types::{
    HeuristicPackFile, HeuristicPackLoadOptions, HeuristicPackRuleFile, HeuristicPackSet,
    HeuristicPackVerifyReport, CompiledHeuristicPack, ENV_HPACK_SIGNING_KEY, HEURISTIC_PACK_SCHEMA,
};

#[cfg(test)]
include!("tests.rs");
