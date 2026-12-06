//! Small HTTP clients for GUI/CLI smoke against the local API.
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use anyhow::{bail, Context, Result};

use super::ApiHealth;

pub fn fetch_health(base: &str, token: Option<&str>) -> Result<ApiHealth> {
    let url = if base.ends_with("/api/v1/health") {
        base.to_string()
    } else {
        format!("{}/api/v1/health", base.trim_end_matches('/'))
    };
    // Manual HTTP get via TcpStream for offline-friendly smoke without reqwest URL dependency path.
    let url = url::Url::parse(&url).context("parse API base URL")?;
    let host = url.host_str().unwrap_or("127.0.0.1");
    let port = url.port_or_known_default().unwrap_or(8787);
    let path = if url.path().is_empty() {
        "/api/v1/health"
    } else {
        url.path()
    };
    let mut addrs = format!("{host}:{port}")
        .to_socket_addrs()
        .with_context(|| format!("resolve API address {host}:{port}"))?;
    let sock_addr = addrs
        .next()
        .ok_or_else(|| anyhow::anyhow!("no socket address for {host}:{port}"))?;
    let mut stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(2))
        .context("connect local API (timeout 2s)")?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(t) = token.map(str::trim).filter(|s| !s.is_empty()) {
        req.push_str(&format!("Authorization: Bearer {t}\r\n"));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes())?;
    // Cap response size — health JSON is tiny; avoid unbounded UI-adjacent reads.
    let mut buf = vec![0u8; 16 * 1024];
    let mut total = 0usize;
    loop {
        match stream.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                if total >= buf.len() {
                    break;
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                break;
            }
            Err(e) => return Err(e.into()),
        }
    }
    let resp = String::from_utf8_lossy(&buf[..total]);
    let body = resp.split("\r\n\r\n").nth(1).unwrap_or("").trim();
    if body.is_empty() {
        bail!("empty health response from local API");
    }
    let health: ApiHealth = serde_json::from_str(body).context("parse health JSON")?;
    Ok(health)
}

