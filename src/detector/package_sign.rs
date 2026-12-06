//! Optional enterprise signing for .bltip packages (HMAC-SHA256).
//!
//! Design goals:
//! - Offline-friendly (symmetric key via file or env)
//! - Backward compatible: unsigned packages remain valid
//! - Integrity first: payload_sha256 always preferred; signature authenticates the hash

use anyhow::{bail, Result};
use sha2::{Digest, Sha256};
use std::path::Path;

/// Algorithm identifier stored in package envelope.
pub const SIG_ALG_HMAC_SHA256: &str = "hmac-sha256";

/// Environment variable for signing/verification key material (UTF-8 secret).
pub const ENV_SIGNING_KEY: &str = "BLACKLINK_TIP_SIGNING_KEY";

#[derive(Debug, Clone, Default)]
pub struct PackageVerifyOptions {
    pub signing_key: Option<Vec<u8>>,
    /// Fail if package has no valid signature (enterprise gate).
    #[allow(dead_code)]
    pub require_signature: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct PackageVerifyReport {
    pub path: String,
    pub package_id: String,
    pub schema: String,
    pub payload_sha256: Option<String>,
    pub payload_hash_ok: bool,
    pub signature_alg: Option<String>,
    pub signature_present: bool,
    pub signature_valid: Option<bool>,
    #[allow(dead_code)]
    pub require_signature: bool,
    pub overall_ok: bool,
    pub notes: Vec<String>,
}

/// Load key bytes from a file (trimmed UTF-8 secret). Empty after trim is rejected.
pub fn load_key_file(path: &Path) -> Result<Vec<u8>> {
    let raw = std::fs::read_to_string(path).map_err(|e| {
        anyhow::anyhow!("failed to read signing key file {}: {}", path.display(), e)
    })?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("signing key file is empty: {}", path.display());
    }
    Ok(trimmed.as_bytes().to_vec())
}

/// Resolve key from explicit path, else `BLACKLINK_TIP_SIGNING_KEY` env.
pub fn resolve_signing_key(key_file: Option<&str>) -> Result<Option<Vec<u8>>> {
    if let Some(path) = key_file.map(str::trim).filter(|p| !p.is_empty()) {
        return Ok(Some(load_key_file(Path::new(path))?));
    }
    match std::env::var(ENV_SIGNING_KEY) {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(trimmed.as_bytes().to_vec()))
            }
        }
        Err(_) => Ok(None),
    }
}

pub fn hmac_sha256_hex(key: &[u8], message: &[u8]) -> String {
    let mac = hmac_sha256(key, message);
    mac.iter().map(|b| format!("{:02x}", b)).collect()
}

/// RFC 2104 HMAC-SHA256 without extra crate deps.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut key_block = [0u8; BLOCK];
    if key.len() > BLOCK {
        let digest = Sha256::digest(key);
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK];
    let mut opad = [0x5cu8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(message);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let out = outer.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

pub fn sign_payload_hash(key: &[u8], payload_sha256_hex: &str) -> String {
    hmac_sha256_hex(key, payload_sha256_hex.as_bytes())
}

pub fn signatures_match(expected_hex: &str, actual_hex: &str) -> bool {
    expected_hex.eq_ignore_ascii_case(actual_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_sha256_known_vector() {
        // RFC 4231 test case 1 (truncated to our hex helper)
        let key = vec![0x0bu8; 20];
        let data = b"Hi There";
        let mac = hmac_sha256_hex(&key, data);
        assert_eq!(
            mac,
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn sign_payload_hash_stable() {
        let key = b"enterprise-secret";
        let a = sign_payload_hash(key, "abc");
        let b = sign_payload_hash(key, "abc");
        assert_eq!(a, b);
        assert_ne!(a, sign_payload_hash(key, "abd"));
    }
}
