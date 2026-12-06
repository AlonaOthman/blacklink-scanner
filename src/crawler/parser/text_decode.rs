//! JS obfuscation expand + decode/inflate helpers (split from text.rs / #2137).
//!
//! Nested under `text` for `re_cache` access. Re-exported via
//! `pub(super) use text_decode::*` so callers keep `text::try_decode_*` paths.
//! **No new peels/patterns** — relocate only.

use super::re_cache;

/// Expand common JS / SEO blacklink obfuscation into plaintext for secondary extraction.
/// Expand common JS / SEO blacklink obfuscation into plaintext for secondary extraction.
///
/// Multi-pass with hard budgets (depth/size/token caps) so nested base64 / URI / fromCharCode
/// peels improve recall without unbounded CPU on hostile pages.
pub(in super::super) fn expand_obfuscated_javascript(content: &str) -> String {
    const MAX_PASSES: usize = 4;
    const MAX_OUT_BYTES: usize = crate::resource::MAX_PEEL_EXPAND_BYTES;
    // Fast path: skip expensive multipass when page has no obfuscation/compression cues.
    // Still allow HTML-entity / percent / bare base64 peels via a single light layer when needed.
    // Enterprise RSS: TLS lowercase; do not treat bare `+`/`==` as light-path always-hit.
    let (needs_heavy, needs_light) = crate::resource::with_ascii_lowercase(content, |lower| {
        // #166: reuse the same lowercase view; do not re-allocate via looks_still_obfuscated(content).
        let needs_heavy = looks_still_obfuscated_lower(lower)
            || lower.contains("gzinflate")
            || lower.contains("gzuncompress")
            || lower.contains("gzdecode")
            || lower.contains("hex2bin")
            || lower.contains("fromcharcode")
            || lower.contains("atob")
            || lower.contains("base64")
            || lower.contains("document.write")
            || lower.contains("eval(")
            || lower.contains("__webpack_public_path__")
            || lower.contains("history.pushstate")
            || lower.contains("history.replacestate")
            || lower.contains("router.push")
            || lower.contains("$router.push")
            || lower.contains("__webpack_require__")
            || lower.contains("webpackjsonp")
            || lower.contains("system.import")
            || lower.contains("assetprefix");
        let needs_light = content.contains("&#")
            || lower.contains("%3a%2f%2f")
            || lower.contains("%2f%2f")
            || lower.contains("\\x")
            || lower.contains("\\u00")
            || lower.contains("fromcharcode")
            || lower.contains("atob")
            || lower.contains("base64")
            || lower.contains("document.write")
            || lower.contains("eval(")
            || lower.contains("gzinflate")
            || lower.contains("str_rot13")
            || content.contains("\"+\"")
            || content.contains("'+'")
            || content.contains("\"http")
            || content.contains("'http");
        (needs_heavy, needs_light)
    });
    if !needs_heavy {
        if !needs_light {
            return String::new();
        }
        // One light peel for entity/percent/base64 URL dumps without full multipass.
        return expand_obfuscated_javascript_layer(content);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut frontier = vec![content.to_string()];
    let mut out = String::new();

    for _pass in 0..MAX_PASSES {
        if frontier.is_empty() || out.len() >= MAX_OUT_BYTES {
            break;
        }
        let batch = std::mem::take(&mut frontier);
        for chunk in batch {
            if out.len() >= MAX_OUT_BYTES {
                break;
            }
            let key = chunk.chars().take(512).collect::<String>();
            if !seen.insert(key) {
                continue;
            }
            let peeled = expand_obfuscated_javascript_layer(&chunk);
            if peeled.is_empty() {
                continue;
            }
            // Cap contribution size
            let take = peeled
                .chars()
                .take(MAX_OUT_BYTES.saturating_sub(out.len()))
                .collect::<String>();
            if take.trim().is_empty() {
                continue;
            }
            out.push_str(&take);
            out.push('\n');
            // Queue newly recovered material that still looks encoded/obfuscated.
            if looks_still_obfuscated(&take) && frontier.len() < 32 {
                frontier.push(take);
            }
        }
    }
    out
}
fn looks_still_obfuscated(s: &str) -> bool {
    // v3 #166: TLS lowercase memo / scratch instead of per-call String alloc.
    crate::resource::with_ascii_lowercase(s, looks_still_obfuscated_lower)
}
fn looks_still_obfuscated_lower(lower: &str) -> bool {
    lower.contains("fromcharcode")
        || lower.contains("atob(")
        || lower.contains("base64_decode")
        || lower.contains("gzinflate")
        || lower.contains("gzuncompress")
        || lower.contains("gzdecode")
        || lower.contains("hex2bin")
        || lower.contains("str_rot13")
        || lower.contains("%3a%2f%2f")
        || lower.contains("\\x")
        || lower.contains("\\u00")
        || lower.contains("document.write")
        || lower.contains("__webpack_public_path__")
        || lower.contains("history.pushstate")
        || lower.contains("history.replacestate")
        || lower.contains("router.push")
        || lower.contains("$router.push")
        || lower.contains("__webpack_require__")
        || lower.contains("webpackjsonp")
        || lower.contains("system.import")
        || (lower.chars().filter(|c| c.is_ascii_alphanumeric()).count() > 24
            && lower.contains("==")
            && !lower.contains("http://")
            && !lower.contains("https://"))
}
fn expand_obfuscated_javascript_layer(content: &str) -> String {
    let mut out = String::new();

    let from_char_re = &*re_cache::FROM_CHAR;
    for caps in from_char_re.captures_iter(content) {
        if let Some(nums) = caps.get(1) {
            if let Some(decoded) = decode_from_char_code_list(nums.as_str()) {
                if !decoded.is_empty() {
                    out.push_str(&decoded);
                    out.push('\n');
                }
            }
        }
    }

    let hex_re = &*re_cache::HEX_ESC;
    for m in hex_re.find_iter(content) {
        if let Some(decoded) = decode_hex_escape_run(m.as_str()) {
            out.push_str(&decoded);
            out.push('\n');
        }
    }

    let uni_re = &*re_cache::UNI_ESC;
    for m in uni_re.find_iter(content) {
        if let Some(decoded) = decode_unicode_escape_run(m.as_str()) {
            out.push_str(&decoded);
            out.push('\n');
        }
    }

    let b64_call_re = &*re_cache::B64_CALL;
    for caps in b64_call_re.captures_iter(content) {
        if let Some(b64) = caps.get(1) {
            if let Some(decoded) = try_decode_base64_to_utf8(b64.as_str()) {
                out.push_str(&decoded);
                out.push('\n');
            }
        }
    }

    // String concatenation URL rebuilds: "ht"+"tps://"+ "host" + "/path"
    let concat_re = &*re_cache::JS_CONCAT;
    for caps in concat_re.captures_iter(content) {
        if let Some(expr) = caps.get(1) {
            let joined = join_js_string_concat(expr.as_str());
            if joined.len() >= 8
                && (joined.contains("http://")
                    || joined.contains("https://")
                    || joined.contains("://")
                    || joined.contains(".bad.example")
                    || joined.contains(".php")
                    || joined.contains(".jsp")
                    || joined.contains(".asp")
                    || (joined.contains('.') && joined.contains('/')))
            {
                out.push_str(&joined);
                out.push('\n');
            }
        }
    }

    let write_re = &*re_cache::DOC_WRITE;
    for caps in write_re.captures_iter(content) {
        if let Some(payload) = caps.get(1) {
            let unescaped = payload
                .as_str()
                .replace("\\/", "/")
                .replace("\\n", "\n")
                .replace("\\r", "")
                .replace("\\\"", "\"")
                .replace("\\'", "'");
            out.push_str(&unescaped);
            out.push('\n');
            if let Some(nested) = expand_obfuscated_javascript_once(&unescaped) {
                out.push_str(&nested);
                out.push('\n');
            }
        }
    }

    // HTML numeric/hex entities often wrap injected URLs in PHP/static dumps.
    if let Some(entity_expanded) = decode_numeric_html_entities(content) {
        out.push_str(&entity_expanded);
        out.push('\n');
    }

    // Standalone base64 tokens that decode to absolute URLs (comment / body dumps).
    for decoded in peel_embedded_base64_urls(content) {
        out.push_str(&decoded);
        out.push('\n');
    }

    // PHP gzinflate / gzuncompress / gzdecode(base64_decode(...)) real compressed loaders
    // Gate on keyword presence first so multi-stack HTML without these loaders stays fast.
    if crate::resource::with_ascii_lowercase(content, |low| {
        low.contains("gzinflate") || low.contains("gzuncompress") || low.contains("gzdecode")
    }) {
        let gz_call_re = &*re_cache::GZ_CALL;
        for caps in gz_call_re.captures_iter(content) {
            let kind = caps
                .get(1)
                .map(|m| m.as_str().to_ascii_lowercase())
                .unwrap_or_default();
            let allow_raw = kind == "gzinflate";
            if let Some(b64) = caps.get(2) {
                if let Some(decoded) = try_decode_base64_layers_ex(b64.as_str(), allow_raw) {
                    out.push_str(&decoded);
                    out.push('\n');
                }
            }
        }
    }

    // PHP pack('H*') / hex2bin peels (often nested in eval loaders)
    let hex_call_re = &*re_cache::HEX_CALL;
    for caps in hex_call_re.captures_iter(content) {
        if let Some(hex) = caps.get(1).or_else(|| caps.get(2)) {
            if let Some(decoded) = try_decode_hex_to_utf8(hex.as_str()) {
                out.push_str(&decoded);
                out.push('\n');
            }
        }
    }

    // str_rot13("...") peels used by PHP CMS malware loaders
    let rot_re = &*re_cache::ROT13_CALL;
    for caps in rot_re.captures_iter(content) {
        if let Some(inner) = caps.get(1) {
            let decoded = rot13(inner.as_str());
            if !decoded.is_empty() {
                out.push_str(&decoded);
                out.push('\n');
            }
        }
    }

    // unescape / decodeURIComponent percent-encoded absolute URLs
    let uri_re = &*re_cache::URI_DECODE_CALL;
    for caps in uri_re.captures_iter(content) {
        if let Some(inner) = caps.get(1) {
            let decoded = percent_decode_light(inner.as_str());
            if !decoded.is_empty() {
                out.push_str(&decoded);
                out.push('\n');
            }
        }
    }

    // "....".split("").reverse().join("") style domain rebuilds
    let rev_re = &*re_cache::REV_JOIN;
    for caps in rev_re.captures_iter(content) {
        if let Some(inner) = caps.get(1) {
            let rev: String = inner.as_str().chars().rev().collect();
            if rev.contains("http") || rev.contains("://") || rev.contains('.') {
                out.push_str(&rev);
                out.push('\n');
            }
        }
    }

    // Bare reversed https protocol fragments: "moc.elpmaxe//:sptth".split... already covered;
    // also peel long alpha tokens that reverse to https://
    let bare_rev_re = &*re_cache::BARE_REV_TOKEN;
    let mut bare_n = 0usize;
    for caps in bare_rev_re.captures_iter(content) {
        if bare_n >= 16 {
            break;
        }
        let Some(inner) = caps.get(1) else { continue };
        let s = inner.as_str();
        if s.contains("http") || !s.chars().any(|c| c == '/' || c == ':' || c == '.') {
            continue;
        }
        let rev: String = s.chars().rev().collect();
        if rev.starts_with("http://") || rev.starts_with("https://") {
            out.push_str(&rev);
            out.push('\n');
            bare_n += 1;
        }
    }

    // ES6 template literals often carry injector URLs: `https://...`
    let mut tpl_n = 0usize;
    let tpl_re = &*re_cache::TPL_URL;
    for caps in tpl_re.captures_iter(content) {
        if tpl_n >= 24 {
            break;
        }
        if let Some(url) = caps.get(1) {
            out.push_str(url.as_str());
            out.push('\n');
            tpl_n += 1;
        }
    }
    // dynamic import("https://...") / import(`https://...`)
    for re in re_cache::IMPORT_URLS.iter() {
        for caps in re.captures_iter(content) {
            if let Some(url) = caps.get(1) {
                out.push_str(url.as_str());
                out.push('\n');
            }
        }
    }

    // DOM injection sinks: createElement.href / insertAdjacentHTML / innerHTML / setAttribute
    let mut dom_n = 0usize;
    for re in re_cache::DOM_SINKS.iter() {
        for caps in re.captures_iter(content) {
            if dom_n >= 40 {
                break;
            }
            if let Some(m) = caps.get(1) {
                let s = m.as_str();
                if s.contains("http://") || s.contains("https://") || s.contains("wss://") {
                    if s.starts_with("http://")
                        || s.starts_with("https://")
                        || s.starts_with("wss://")
                    {
                        out.push_str(s);
                        out.push('\n');
                    } else {
                        let url_re = &*re_cache::BARE_ABS_URL;
                        for u in url_re.find_iter(s) {
                            out.push_str(u.as_str());
                            out.push('\n');
                            dom_n += 1;
                            if dom_n >= 40 {
                                break;
                            }
                        }
                        continue;
                    }
                    dom_n += 1;
                }
            }
        }
    }

    // XHR / fetch / sendBeacon / Image / WebSocket sinks used by malware beacons & SEO injectors
    // Keep patterns bounded (no catastrophic backtracking on large HTML dumps).
    let mut sink_n = 0usize;
    for re in re_cache::NET_SINKS.iter() {
        for caps in re.captures_iter(content) {
            if sink_n >= 32 {
                break;
            }
            if let Some(url) = caps.get(1) {
                out.push_str(url.as_str());
                out.push('\n');
                sink_n += 1;
            }
        }
    }

    // Service worker / Worker / importScripts remote loaders
    for re in re_cache::SW_WORKER.iter() {
        let mut n = 0usize;
        for caps in re.captures_iter(content) {
            if n >= 24 {
                break;
            }
            if let Some(url) = caps.get(1) {
                out.push_str(url.as_str());
                out.push('\n');
                n += 1;
            }
        }
    }

    // SPA / webpack publicPath + remote chunk / System.import / Vite map URLs
    for re in [
        &*re_cache::SPA_PUBLIC_PATH,
        &*re_cache::SPA_NEXT_ASSET,
        &*re_cache::SPA_SYSTEM_IMPORT,
        &*re_cache::SPA_CHUNK_SRC,
        &*re_cache::SPA_JSONP_URL,
        &*re_cache::SPA_VITE_MAP_URL,
    ] {
        let mut n = 0usize;
        for caps in re.captures_iter(content) {
            if n >= 24 {
                break;
            }
            if let Some(url) = caps.get(1) {
                out.push_str(url.as_str());
                out.push('\n');
                n += 1;
            }
        }
    }

    // SPA client router / History API absolute sinks (expand layer recovery)
    for re in re_cache::SPA_ROUTER.iter() {
        let mut n = 0usize;
        for caps in re.captures_iter(content) {
            if n >= 24 {
                break;
            }
            if let Some(url) = caps.get(1) {
                out.push_str(url.as_str());
                out.push('\n');
                n += 1;
            }
        }
    }

    out
}
pub(in super::super) fn decode_numeric_html_entities(content: &str) -> Option<String> {
    let re = &*re_cache::HTML_ENTITY_NUM;
    if !re.is_match(content) {
        return None;
    }
    let mut out = String::with_capacity(content.len());
    let mut last = 0usize;
    let mut changed = false;
    for caps in re.captures_iter(content) {
        let Some(m) = caps.get(0) else {
            continue;
        };
        out.push_str(&content[last..m.start()]);
        let Some(num) = caps.get(1) else {
            out.push_str(m.as_str());
            last = m.end();
            continue;
        };
        let num = num.as_str();
        let value = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok()
        } else {
            num.parse::<u32>().ok()
        };
        if let Some(v) = value.and_then(char::from_u32) {
            out.push(v);
            changed = true;
        } else {
            out.push_str(m.as_str());
        }
        last = m.end();
    }
    out.push_str(&content[last..]);
    if changed {
        Some(out)
    } else {
        None
    }
}
fn peel_embedded_base64_urls(content: &str) -> Vec<String> {
    let re = &*re_cache::EMBEDDED_B64;
    let mut out = Vec::new();
    for caps in re.captures_iter(content) {
        let Some(token) = caps.get(1) else {
            continue;
        };
        if out.len() >= 32 {
            break;
        }
        if let Some(text) = try_decode_base64_to_utf8(token.as_str()) {
            if text.contains("http://") || text.contains("https://") || text.contains("//") {
                out.push(text);
            }
        }
    }
    out
}
fn expand_obfuscated_javascript_once(content: &str) -> Option<String> {
    let mut out = String::new();
    let from_char_re = &*re_cache::FROM_CHAR;
    for caps in from_char_re.captures_iter(content) {
        if let Some(nums) = caps.get(1) {
            if let Some(decoded) = decode_from_char_code_list(nums.as_str()) {
                out.push_str(&decoded);
                out.push('\n');
            }
        }
    }
    let b64_call_re = &*re_cache::B64_CALL_ONCE;
    for caps in b64_call_re.captures_iter(content) {
        if let Some(b64) = caps.get(1) {
            if let Some(decoded) = try_decode_base64_to_utf8(b64.as_str()) {
                out.push_str(&decoded);
                out.push('\n');
            }
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}
fn decode_from_char_code_list(list: &str) -> Option<String> {
    let mut out = String::new();
    for part in list.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let value = if let Some(hex) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            part.parse::<u32>().ok()?
        };
        out.push(char::from_u32(value)?);
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}
fn decode_hex_escape_run(raw: &str) -> Option<String> {
    let mut out = String::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 3 < bytes.len()
            && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
        {
            let hex = std::str::from_utf8(&bytes[i + 2..i + 4]).ok()?;
            let value = u8::from_str_radix(hex, 16).ok()?;
            out.push(value as char);
            i += 4;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    if out.len() >= 6 {
        Some(out)
    } else {
        None
    }
}
fn decode_unicode_escape_run(raw: &str) -> Option<String> {
    let mut out = String::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 5 < bytes.len()
            && (bytes[i + 1] == b'u' || bytes[i + 1] == b'U')
        {
            let hex = std::str::from_utf8(&bytes[i + 2..i + 6]).ok()?;
            let value = u32::from_str_radix(hex, 16).ok()?;
            out.push(char::from_u32(value)?);
            i += 6;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    if out.len() >= 6 {
        Some(out)
    } else {
        None
    }
}
fn join_js_string_concat(expr: &str) -> String {
    let piece_re = &*re_cache::JS_STR_PIECE;
    let mut out = String::new();
    for caps in piece_re.captures_iter(expr) {
        if let Some(piece) = caps.get(1) {
            out.push_str(piece.as_str());
        }
    }
    out.replace("\\/", "/")
}
pub(in super::super) fn try_decode_hex_to_utf8(input: &str) -> Option<String> {
    let compact: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if compact.len() < 16 || compact.len() % 2 != 0 {
        return None;
    }
    if !compact.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = Vec::with_capacity(compact.len() / 2);
    let b = compact.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = from_hex(b[i])?;
        let lo = from_hex(b[i + 1])?;
        bytes.push((hi << 4) | lo);
        i += 2;
    }
    let s = String::from_utf8(bytes).ok()?;
    if s.contains("http://") || s.contains("https://") || s.contains("wss://") {
        Some(s)
    } else {
        None
    }
}
/// Decode base64 with optional raw-DEFLATE (PHP `gzinflate`) attempt.
/// Raw DEFLATE is opt-in only: applying it to arbitrary tokens can hang multi-stack extract.
pub(in super::super) fn try_decode_base64_layers_ex(input: &str, allow_raw_deflate: bool) -> Option<String> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    // Skip tiny or huge tokens (inflate on megabyte dumps is not useful for IR extract).
    if cleaned.len() < 12 || cleaned.len() > 24_000 {
        return None;
    }
    let bytes = decode_base64_bytes(&cleaned)?;
    if bytes.len() < 8 || bytes.len() > 16_000 {
        return None;
    }

    // 1) plain UTF-8 / lossy text when it already contains URL-like material
    if let Some(text) = bytes_to_analyst_text(&bytes) {
        if text_has_url_signal(&text) {
            return Some(text);
        }
        let printable = text
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
            .count();
        if printable * 10 >= text.len() * 9 && text.len() >= 8 {
            let fallback = text;
            if looks_compressed_payload(&bytes) {
                if let Some(inflated_text) = inflate_bytes_to_text(&bytes, allow_raw_deflate) {
                    return Some(inflated_text);
                }
            }
            return Some(fallback);
        }
    }

    // 2) headered compression (gzip/zlib) used by PHP malware loaders
    if looks_compressed_payload(&bytes) {
        if let Some(inflated_text) = inflate_bytes_to_text(&bytes, allow_raw_deflate) {
            return Some(inflated_text);
        }
    }

    // 3) explicit gzinflate path only: short raw DEFLATE tokens
    if allow_raw_deflate && bytes.len() <= 160 {
        if let Some(inflated_text) = inflate_bytes_to_text(&bytes, true) {
            return Some(inflated_text);
        }
    }

    None
}
fn looks_compressed_payload(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    // gzip magic
    if bytes[0] == 0x1f && bytes[1] == 0x8b {
        return true;
    }
    // zlib header: CMF/FLG with CM=8 and header checksum
    if bytes.len() >= 2 {
        let cmf = bytes[0];
        let flg = bytes[1];
        if (cmf & 0x0f) == 8 && (((cmf as u16) << 8) + flg as u16) % 31 == 0 {
            return true;
        }
    }
    // Do NOT entropy-guess raw DEFLATE (pathological streams hang extract).
    // Raw DEFLATE is attempted only for short tokens (PHP gzinflate URL loaders).
    false
}
fn inflate_bytes_to_text(bytes: &[u8], allow_raw_deflate: bool) -> Option<String> {
    // Prefer formats with headers first (safe, non-pathological on random input).
    for inflated in [try_inflate_gzip(bytes), try_inflate_zlib(bytes)]
        .into_iter()
        .flatten()
    {
        if let Some(text) = bytes_to_analyst_text(&inflated) {
            if text_has_url_signal(&text) || text.len() >= 8 {
                return Some(text);
            }
        }
    }
    // Raw DEFLATE (PHP gzinflate) is opt-in and size-capped.
    if allow_raw_deflate && bytes.len() <= 160 {
        if let Some(inflated) = try_inflate_raw_deflate(bytes) {
            if let Some(text) = bytes_to_analyst_text(&inflated) {
                if text_has_url_signal(&text) || text.len() >= 8 {
                    return Some(text);
                }
            }
        }
    }
    None
}
fn text_has_url_signal(text: &str) -> bool {
    // v3 #166: avoid per-call lowercase allocation on decode/expand frontiers.
    crate::resource::with_ascii_lowercase(text, |lower| {
        lower.contains("http://")
            || lower.contains("https://")
            || lower.contains("wss://")
            || lower.contains("http%3a")
            || lower.contains("https%3a")
    })
}
fn bytes_to_analyst_text(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes).into_owned();
    let control = text
        .chars()
        .filter(|c| c.is_control() && *c != '\n' && *c != '\r' && *c != '\t')
        .count();
    if !text.is_empty() && control > text.len() / 5 {
        return None;
    }
    if text.trim().is_empty() {
        return None;
    }
    Some(text)
}
fn try_inflate_raw_deflate(bytes: &[u8]) -> Option<Vec<u8>> {
    use flate2::read::DeflateDecoder;
    use std::io::Read;
    // PHP gzinflate expects raw DEFLATE (no zlib header).
    // Cap both input consideration and output to avoid pathological streams.
    if bytes.len() > 8_000 {
        return None;
    }
    let mut decoder = DeflateDecoder::new(bytes).take(64 * 1024 + 1);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).ok()?;
    if out.is_empty() || out.len() > 64 * 1024 {
        return None;
    }
    Some(out)
}
fn try_inflate_zlib(bytes: &[u8]) -> Option<Vec<u8>> {
    use flate2::read::ZlibDecoder;
    use std::io::Read;
    // PHP gzuncompress expects zlib-wrapped deflate.
    if bytes.len() > 8_000 {
        return None;
    }
    let mut decoder = ZlibDecoder::new(bytes).take(64 * 1024 + 1);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).ok()?;
    if out.is_empty() || out.len() > 64 * 1024 {
        return None;
    }
    Some(out)
}
fn try_inflate_gzip(bytes: &[u8]) -> Option<Vec<u8>> {
    use flate2::read::GzDecoder;
    use std::io::Read;
    // PHP gzdecode expects gzip members.
    if bytes.len() > 8_000 {
        return None;
    }
    let mut decoder = GzDecoder::new(bytes).take(64 * 1024 + 1);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).ok()?;
    if out.is_empty() || out.len() > 64 * 1024 {
        return None;
    }
    Some(out)
}
pub(in super::super) fn try_decode_base64_to_utf8(input: &str) -> Option<String> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = decode_base64_bytes(&cleaned)?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let control = text
        .chars()
        .filter(|c| c.is_control() && *c != '\n' && *c != '\r' && *c != '\t')
        .count();
    if control > text.len() / 5 {
        return None;
    }
    Some(text)
}
pub(in super::super) fn decode_base64_bytes(input: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            b'=' => Some(0),
            _ => None,
        }
    }

    let mut s = input.to_string();
    while s.len() % 4 != 0 {
        s.push('=');
    }
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut i = 0;
    while i + 3 < bytes.len() {
        let a = val(bytes[i])?;
        let b = val(bytes[i + 1])?;
        let c = val(bytes[i + 2])?;
        let d = val(bytes[i + 3])?;
        out.push((a << 2) | (b >> 4));
        if bytes[i + 2] != b'=' {
            out.push((b << 4) | (c >> 2));
        }
        if bytes[i + 3] != b'=' {
            out.push((c << 6) | d);
        }
        i += 4;
    }
    Some(out)
}
pub(in super::super) fn percent_decode_light(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = bytes[i + 1];
            let h2 = bytes[i + 2];
            if let (Some(a), Some(b)) = (from_hex(h1), from_hex(h2)) {
                out.push((a << 4) | b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
pub(in super::super) fn from_hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}
pub(in super::super) fn rot13(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}
#[cfg(test)]
mod inflate_tests {
    use super::*;

    #[test]
    fn base64_layers_inflate_php_loader_payloads() {
        // raw DEFLATE of https://php-gzinf.bad.example/i
        let gzinflate_b64 = "yygpKSi20tcvyCjQTa/KzEvTS0pM0UutSMwtyEnVzwQA";
        let inflated = try_decode_base64_layers_ex(gzinflate_b64, true).expect("gzinflate layer");
        assert!(
            inflated.contains("https://php-gzinf.bad.example/i"),
            "got {inflated}"
        );

        // zlib of https://php-gzunc.real.bad.example/u
        let gzunc_b64 = "eNrLKCkpKLbS1y/IKNBNryrNS9YrSk3M0UtKTNFLrUjMLchJ1S8FAPYrDU0=";
        let unc = try_decode_base64_layers_ex(gzunc_b64, false).expect("gzuncompress layer");
        assert!(
            unc.contains("https://php-gzunc.real.bad.example/u"),
            "got {unc}"
        );

        // gzip of https://php-gzdec.bad.example/d
        let gzdec_b64 = "H4sIAAAAAAAC/8soKSkottLXL8go0E2vSklN1ktKTNFLrUjMLchJ1U8BAE3QKxEfAAAA";
        let dec = try_decode_base64_layers_ex(gzdec_b64, false).expect("gzdecode layer");
        assert!(dec.contains("https://php-gzdec.bad.example/d"), "got {dec}");

        // plain URL base64 still works
        let plain = try_decode_base64_layers_ex("aHR0cHM6Ly9wbGFpbi5iYWQuZXhhbXBsZS8=", false)
            .expect("plain");
        assert!(plain.contains("https://plain.bad.example/"));
    }
}
