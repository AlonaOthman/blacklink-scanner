//! HTTP connection handling and response writers for the local API.
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use serde_json::json;

use super::{route, ApiServerConfig, SharedState, API_SCHEMA};

pub(super) fn handle_client(mut stream: TcpStream, state: Arc<SharedState>) -> Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0usize;
    // Read until headers complete or buffer full
    loop {
        let n = stream.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
        if total >= 4 && buf[..total].windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        if total >= buf.len() {
            break;
        }
    }
    if total == 0 {
        return Ok(());
    }

    let raw = String::from_utf8_lossy(&buf[..total]);
    let (header_part, body_start) = match raw.find("\r\n\r\n") {
        Some(i) => (&raw[..i], i + 4),
        None => (raw.as_ref(), raw.len()),
    };
    let mut lines = header_part.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_ascii_uppercase();
    let path = parts.next().unwrap_or("/");

    let mut headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let content_len: usize = headers
        .get("content-length")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut body = if body_start < total {
        buf[body_start..total].to_vec()
    } else {
        Vec::new()
    };
    while body.len() < content_len {
        let mut chunk = vec![0u8; (content_len - body.len()).min(64 * 1024)];
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    if body.len() > content_len {
        body.truncate(content_len);
    }
    let body_str = String::from_utf8_lossy(&body).to_string();

    state.requests.fetch_add(1, Ordering::Relaxed);

    // Peer loopback soft-check (defense in depth if mis-bound)
    if let Ok(peer) = stream.peer_addr() {
        if !state.cfg.allow_non_loopback && !peer.ip().is_loopback() {
            return write_json(
                &mut stream,
                403,
                &json!({"ok": false, "error": "non-loopback peer rejected"}),
            );
        }
    }

    if !authorize(&state.cfg, &headers) {
        return write_json(
            &mut stream,
            401,
            &json!({
                "ok": false,
                "error": "unauthorized",
                "hint": "send Authorization: Bearer <token> or X-BlackLink-Token"
            }),
        );
    }

    // Pipeline export handoff (CLI case export / GUI History parity) may return raw bodies.
    if method == "GET" {
        if let Some(result) = route::try_case_export_route(path) {
            return match result {
                Ok((code, content_type, body, format, case_id)) => {
                    write_raw(&mut stream, code, content_type, &body, format, &case_id)
                }
                Err(e) => write_json(
                    &mut stream,
                    500,
                    &json!({"ok": false, "error": e.to_string()}),
                ),
            };
        }
    }

    let response = route::route(&state, &method, path, &body_str);
    match response {
        Ok((code, value)) => write_json(&mut stream, code, &value),
        Err(e) => write_json(
            &mut stream,
            500,
            &json!({"ok": false, "error": e.to_string()}),
        ),
    }
}

pub(super) fn authorize(cfg: &ApiServerConfig, headers: &HashMap<String, String>) -> bool {
    let Some(expected) = cfg
        .token
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    else {
        return true;
    };
    if let Some(auth) = headers.get("authorization") {
        let auth = auth.trim();
        if let Some(rest) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        {
            if constant_time_eq(rest.trim().as_bytes(), expected.as_bytes()) {
                return true;
            }
        }
    }
    if let Some(tok) = headers.get("x-blacklink-token") {
        if constant_time_eq(tok.trim().as_bytes(), expected.as_bytes()) {
            return true;
        }
    }
    false
}

pub(super) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        v |= x ^ y;
    }
    v == 0
}

pub(super) fn parse_query(q: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    if q.is_empty() {
        return m;
    }
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        let key = urlencoding_decode(k).to_ascii_lowercase();
        let val = urlencoding_decode(v);
        if !key.is_empty() {
            m.insert(key, val);
        }
    }
    m
}

/// Minimal percent-decoding for query values (ASCII-focused; IR automation).
pub(super) fn urlencoding_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let h = || -> Option<u8> {
                    let hi = (bytes[i + 1] as char).to_digit(16)? as u8;
                    let lo = (bytes[i + 2] as char).to_digit(16)? as u8;
                    Some((hi << 4) | lo)
                };
                if let Some(b) = h() {
                    out.push(b);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(super) fn write_raw(
    stream: &mut TcpStream,
    code: u16,
    content_type: &str,
    body: &str,
    format: &str,
    case_id: &str,
) -> Result<()> {
    let reason = match code {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "OK",
    };
    let disposition = if code == 200 {
        let filename = match format {
            "sarif" => format!("case_{case_id}.sarif"),
            "html" => format!("case_{case_id}.html"),
            "ir" => format!("case_{case_id}.md"),
            "blcase" => format!("case_{case_id}.blcase"),
            _ => format!("case_{case_id}.json"),
        };
        format!("Content-Disposition: attachment; filename=\"{filename}\"\r\n")
    } else {
        String::new()
    };
    let header = format!(
        "HTTP/1.1 {code} {reason}\r\n\
Content-Type: {content_type}\r\n\
Content-Length: {}\r\n\
{disposition}\
Connection: close\r\n\
Access-Control-Allow-Origin: null\r\n\
X-Content-Type-Options: nosniff\r\n\
X-BlackLink-Api: {API_SCHEMA}\r\n\
X-BlackLink-Export-Format: {format}\r\n\
X-BlackLink-Case-Id: {case_id}\r\n\
\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !body.is_empty() {
        stream.write_all(body.as_bytes())?;
    }
    stream.flush()?;
    Ok(())
}

pub(super) fn write_json(stream: &mut TcpStream, code: u16, value: &serde_json::Value) -> Result<()> {
    let body = if code == 204 {
        String::new()
    } else {
        serde_json::to_string(value)?
    };
    let reason = match code {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "OK",
    };
    let header = format!(
        "HTTP/1.1 {code} {reason}\r\n\
Content-Type: application/json; charset=utf-8\r\n\
Content-Length: {}\r\n\
Connection: close\r\n\
Access-Control-Allow-Origin: null\r\n\
X-Content-Type-Options: nosniff\r\n\
X-BlackLink-Api: {API_SCHEMA}\r\n\
\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !body.is_empty() {
        stream.write_all(body.as_bytes())?;
    }
    stream.flush()?;
    Ok(())
}

