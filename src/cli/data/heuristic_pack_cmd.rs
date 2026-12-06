//! CLI `data heuristic-pack` sign/verify.
use super::super::{HeuristicPackCommand, Lang};

pub(super) fn run_heuristic_pack_command(command: HeuristicPackCommand, lang: Lang) -> anyhow::Result<()> {
    match command {
        HeuristicPackCommand::Sign {
            file,
            output,
            signing_key,
        } => run_hpack_sign(&file, output.as_deref(), signing_key.as_deref(), lang),
        HeuristicPackCommand::Verify {
            file,
            signing_key,
            require_signature,
        } => run_hpack_verify(&file, signing_key.as_deref(), require_signature, lang),
    }
}

fn run_hpack_sign(
    file: &str,
    output: Option<&str>,
    signing_key: Option<&str>,
    lang: Lang,
) -> anyhow::Result<()> {
    use crate::detector::heuristic_pack::{resolve_hpack_signing_key, sign_heuristic_pack_file};
    use std::path::Path;

    let out = output.unwrap_or(file);
    let key = resolve_hpack_signing_key(signing_key)?;
    let signed = sign_heuristic_pack_file(Path::new(file), Path::new(out), key.as_deref())?;
    println!(
        "[1;32m[OK][0m {}: {}",
        lang.t("启发式规则包已签名/加固状态", "Heuristic-Pack Signed/Hardened Status"),
        out
    );
    println!("  id: {}", signed.id);
    println!(
        "  payload_sha256: {}",
        signed.payload_sha256.as_deref().unwrap_or("-")
    );
    println!(
        "  {}: {}",
        lang.t("签名", "Signature"),
        if key.is_some() {
            lang.t("已附加 HMAC-SHA256状态", "HMAC-SHA256 Attached Status")
        } else {
            lang.t(
                "仅写入 payload_sha256（未签名）",
                "payload_sha256 only (unsigned)",
            )
        }
    );
    println!(
        "  blacklink-scanner data heuristic-pack verify {}{}",
        out,
        if key.is_some() {
            " --signing-key <KEYFILE> --require-signature"
        } else {
            ""
        }
    );
    Ok(())
}

fn run_hpack_verify(
    file: &str,
    signing_key: Option<&str>,
    require_signature: bool,
    lang: Lang,
) -> anyhow::Result<()> {
    use crate::detector::heuristic_pack::{
        resolve_hpack_signing_key, verify_heuristic_pack_file, HeuristicPackLoadOptions,
    };
    use std::path::Path;

    let key = resolve_hpack_signing_key(signing_key)?;
    let options = HeuristicPackLoadOptions {
        signing_key: key,
        require_signature,
    };
    let report = verify_heuristic_pack_file(Path::new(file), &options)?;
    let ok_label = if report.overall_ok {
        "[1;32m[OK][0m"
    } else {
        "[1;31m[FAIL][0m"
    };
    println!(
        "{} {}",
        ok_label,
        lang.t("启发式规则包校验结果", "Heuristic-Pack Verification Heading")
    );
    println!("----------------------------------------");
    println!("  {}: {}", lang.t("文件", "File"), report.path);
    println!("  pack_id: {}", report.pack_id);
    println!("  schema: {}", report.schema);
    println!(
        "  payload_sha256: {}",
        report.payload_sha256.as_deref().unwrap_or("-")
    );
    println!(
        "  {}: {}",
        lang.t("哈希", "Hash"),
        if report.payload_hash_ok { "OK" } else { "FAIL" }
    );
    println!(
        "  {}: {}",
        lang.t("签名存在状态", "Signature Present Status"),
        report.signature_present
    );
    if let Some(alg) = &report.signature_alg {
        println!("  signature_alg: {}", alg);
    }
    if let Some(v) = report.signature_valid {
        println!(
            "  {}: {}",
            lang.t("签名校验状态", "Signature Valid Status"),
            if v { "OK" } else { "FAIL" }
        );
    }
    if !report.notes.is_empty() {
        println!("  {}:", lang.t("备注", "Notes"));
        for n in &report.notes {
            println!("    - {}", n);
        }
    }
    if !report.overall_ok {
        anyhow::bail!(lang.t(
            "启发式规则包校验未通过",
            "heuristic-pack verification failed",
        ));
    }
    Ok(())
}
