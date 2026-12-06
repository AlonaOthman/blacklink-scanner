//! Heuristic-pack integrity: payload hash, HMAC sign/verify.
use sha2::{Digest, Sha256};
use std::path::Path;

use crate::detector::package_sign::{
    self, resolve_signing_key, sign_payload_hash, signatures_match, SIG_ALG_HMAC_SHA256,
};

use super::types::{
    CanonicalHeuristicPackBody, HeuristicPackFile, HeuristicPackLoadOptions,
    HeuristicPackVerifyReport, ENV_HPACK_SIGNING_KEY, HEURISTIC_PACK_SCHEMA,
};

/// Resolve signing key for heuristic-packs:
/// 1. explicit key file path
/// 2. `BLACKLINK_HPACK_SIGNING_KEY`
/// 3. fallback `BLACKLINK_TIP_SIGNING_KEY` (shared enterprise secret)
pub fn resolve_hpack_signing_key(key_file: Option<&str>) -> anyhow::Result<Option<Vec<u8>>> {
    if let Some(path) = key_file.map(str::trim).filter(|p| !p.is_empty()) {
        return Ok(Some(package_sign::load_key_file(Path::new(path))?));
    }
    match std::env::var(ENV_HPACK_SIGNING_KEY) {
        Ok(value) => {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Ok(Some(trimmed.as_bytes().to_vec()));
            }
        }
        Err(_) => {}
    }
    resolve_signing_key(None)
}

pub fn compute_payload_sha256(file: &HeuristicPackFile) -> anyhow::Result<String> {
    let body = CanonicalHeuristicPackBody {
        schema: &file.schema,
        id: &file.id,
        description: &file.description,
        rules: &file.rules,
    };
    let bytes = serde_json::to_vec(&body)
        .map_err(|e| anyhow::anyhow!("serialize heuristic-pack body for hash: {e}"))?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

/// Attach `payload_sha256` and optional HMAC signature; write pretty JSON.
pub fn sign_heuristic_pack_file(
    input: &Path,
    output: &Path,
    signing_key: Option<&[u8]>,
) -> anyhow::Result<HeuristicPackFile> {
    let raw = std::fs::read_to_string(input)
        .map_err(|e| anyhow::anyhow!("read heuristic-pack {}: {}", input.display(), e))?;
    let mut file: HeuristicPackFile = serde_json::from_str(&raw)
        .map_err(|e| anyhow::anyhow!("parse heuristic-pack JSON: {e}"))?;
    if file.schema != HEURISTIC_PACK_SCHEMA {
        anyhow::bail!(
            "unsupported heuristic-pack schema '{}' (expected {})",
            file.schema,
            HEURISTIC_PACK_SCHEMA
        );
    }
    let hash = compute_payload_sha256(&file)?;
    file.payload_sha256 = Some(hash.clone());
    if let Some(key) = signing_key {
        file.signature_alg = Some(SIG_ALG_HMAC_SHA256.to_string());
        file.signature = Some(sign_payload_hash(key, &hash));
    } else {
        file.signature_alg = None;
        file.signature = None;
    }
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let pretty = serde_json::to_string_pretty(&file)
        .map_err(|e| anyhow::anyhow!("serialize signed heuristic-pack: {e}"))?;
    std::fs::write(output, pretty + "\n")
        .map_err(|e| anyhow::anyhow!("write {}: {}", output.display(), e))?;
    Ok(file)
}

pub fn verify_heuristic_pack_file(
    path: &Path,
    options: &HeuristicPackLoadOptions,
) -> anyhow::Result<HeuristicPackVerifyReport> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("read heuristic-pack {}: {}", path.display(), e))?;
    let file: HeuristicPackFile = serde_json::from_str(&raw)
        .map_err(|e| anyhow::anyhow!("parse heuristic-pack JSON: {e}"))?;
    verify_heuristic_pack_parsed(path, &file, options)
}

pub(super) fn verify_heuristic_pack_parsed(
    path: &Path,
    file: &HeuristicPackFile,
    options: &HeuristicPackLoadOptions,
) -> anyhow::Result<HeuristicPackVerifyReport> {
    let mut notes = Vec::new();
    if file.schema != HEURISTIC_PACK_SCHEMA {
        notes.push(format!(
            "unsupported schema '{}' (expected {})",
            file.schema, HEURISTIC_PACK_SCHEMA
        ));
        return Ok(HeuristicPackVerifyReport {
            path: path.display().to_string(),
            pack_id: file.id.clone(),
            schema: file.schema.clone(),
            payload_sha256: file.payload_sha256.clone(),
            payload_hash_ok: false,
            signature_alg: file.signature_alg.clone(),
            signature_present: file
                .signature
                .as_ref()
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false),
            signature_valid: None,
            require_signature: options.require_signature,
            overall_ok: false,
            notes,
        });
    }

    let computed = compute_payload_sha256(file)?;
    let payload_sha256 = file.payload_sha256.clone();
    let mut payload_hash_ok = true;
    if let Some(expected) = &payload_sha256 {
        if !expected.eq_ignore_ascii_case(&computed) {
            payload_hash_ok = false;
            notes.push("payload_sha256 mismatch (pack tampered or corrupt)".into());
        }
    } else {
        notes.push("pack has no payload_sha256 (unsigned integrity field)".into());
        // Legacy packs without hash still load; hash is advisory unless signature required.
        payload_hash_ok = true;
    }

    let signature_present = file
        .signature
        .as_ref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let signature_alg = file.signature_alg.clone();
    let mut signature_valid: Option<bool> = None;

    if signature_present {
        if let Some(key) = options.signing_key.as_deref() {
            let alg = signature_alg
                .as_deref()
                .unwrap_or(SIG_ALG_HMAC_SHA256)
                .to_ascii_lowercase();
            if alg != SIG_ALG_HMAC_SHA256 {
                signature_valid = Some(false);
                notes.push(format!("unsupported signature algorithm: {alg}"));
            } else {
                let hash_for_sig = payload_sha256
                    .clone()
                    .filter(|h| !h.trim().is_empty())
                    .unwrap_or(computed.clone());
                // Prefer declared hash only when it matches body; else use computed.
                let hash_for_sig = if payload_sha256
                    .as_ref()
                    .map(|h| h.eq_ignore_ascii_case(&computed))
                    .unwrap_or(false)
                {
                    computed.clone()
                } else if payload_sha256.is_some() {
                    // Mismatch already recorded; still attempt with declared for diagnostics.
                    hash_for_sig
                } else {
                    computed.clone()
                };
                let expected = sign_payload_hash(key, &hash_for_sig);
                let actual = file.signature.as_deref().unwrap_or("");
                let ok = signatures_match(&expected, actual);
                signature_valid = Some(ok);
                if !ok {
                    notes.push("HMAC signature invalid".into());
                }
            }
        } else {
            notes.push("signature present but no signing key provided (not verified)".into());
        }
    } else if options.require_signature {
        notes.push("signature required but pack is unsigned".into());
    }

    let signature_gate_ok = if options.require_signature {
        matches!(signature_valid, Some(true))
    } else {
        // Soft mode: invalid signature (when checked) fails; missing signature ok.
        !matches!(signature_valid, Some(false))
    };

    // If a hash is present it must match; legacy without hash is ok in soft mode.
    let hash_gate_ok = if file.payload_sha256.is_some() {
        payload_hash_ok
    } else {
        true
    };

    let overall_ok = hash_gate_ok && signature_gate_ok && file.schema == HEURISTIC_PACK_SCHEMA;

    Ok(HeuristicPackVerifyReport {
        path: path.display().to_string(),
        pack_id: if file.id.is_empty() {
            "unnamed".into()
        } else {
            file.id.clone()
        },
        schema: file.schema.clone(),
        payload_sha256: file.payload_sha256.clone().or(Some(computed)),
        payload_hash_ok: if file.payload_sha256.is_some() {
            payload_hash_ok
        } else {
            true
        },
        signature_alg,
        signature_present,
        signature_valid,
        require_signature: options.require_signature,
        overall_ok,
        notes,
    })
}
