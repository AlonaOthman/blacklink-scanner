//! API unit/integration tests.
use super::*;
use super::http::authorize;
use super::route::parse_status;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::model::FindingStatus;

#[test]
fn bind_rejects_non_loopback_by_default() {
    assert!(parse_bind_addr("0.0.0.0:8787", false).is_err());
    assert!(parse_bind_addr("127.0.0.1:8787", false).is_ok());
    assert!(parse_bind_addr("0.0.0.0:8787", true).is_ok());
}

#[test]
fn authorize_bearer_and_header() {
    let mut cfg = ApiServerConfig::default();
    cfg.token = Some("secret".into());
    let mut h = HashMap::new();
    assert!(!authorize(&cfg, &h));
    h.insert("authorization".into(), "Bearer secret".into());
    assert!(authorize(&cfg, &h));
    h.clear();
    h.insert("x-blacklink-token".into(), "secret".into());
    assert!(authorize(&cfg, &h));
    h.insert("x-blacklink-token".into(), "wrong".into());
    assert!(!authorize(&cfg, &h));
}

#[test]
fn authorize_open_when_no_token() {
    let cfg = ApiServerConfig::default();
    assert!(authorize(&cfg, &HashMap::new()));
}

#[test]
fn parse_status_aliases() {
    assert!(matches!(
        parse_status("fp").unwrap(),
        FindingStatus::FalsePositive
    ));
    assert!(matches!(
        parse_status("confirmed").unwrap(),
        FindingStatus::Confirmed
    ));
}

#[test]
fn try_case_export_route_parses_and_rejects() {
    assert!(route::try_case_export_route("/api/v1/cases").is_none());
    assert!(route::try_case_export_route("/api/v1/cases/abc").is_none());
    assert!(route::try_case_export_route("/api/v1/cases/abc/findings").is_none());
    // unknown format still hits export route
    let res = route::try_case_export_route("/api/v1/cases/missing-case/export?format=exe")
        .expect("export route")
        .expect("handled");
    assert_eq!(res.0, 400);
    assert!(res.2.contains("unsupported") || res.2.contains("hint"));
    let res = route::try_case_export_route("/api/v1/cases/missing-case/export?format=sarif")
        .expect("export route")
        .expect("handled");
    assert_eq!(res.0, 404);
}

#[test]
fn health_and_cases_over_loopback() {
    let port = {
        let l = TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0)).unwrap();
        l.local_addr().unwrap().port()
    };
    let bind = format!("127.0.0.1:{port}");
    let token = "unit-token".to_string();
    let cfg = ApiServerConfig {
        bind: bind.clone(),
        token: Some(token.clone()),
        allow_non_loopback: false,
        default_profile: "quick".into(),
    };
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        // minimal serve with stop via dropping listener: run serve in thread then connect
        let addr = parse_bind_addr(&cfg.bind, false).unwrap();
        let listener = TcpListener::bind(addr).unwrap();
        listener.set_nonblocking(true).ok();
        let state = Arc::new(SharedState {
            cfg,
            started: std::time::Instant::now(),
            requests: Arc::new(AtomicU64::new(0)),
            stop: stop2,
            scan_lock: Arc::new(Mutex::new(())),
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(8);
        while std::time::Instant::now() < deadline && !state.stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let st = Arc::clone(&state);
                    let _ = http::handle_client(stream, st);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(20));
                }
                Err(_) => break,
            }
        }
    });

    thread::sleep(Duration::from_millis(80));
    // Enterprise flaky-host resilience: Windows may abort loopback accepts under load (WSAECONNABORTED 10053).
    let health = {
        let mut last_err = None;
        let mut ok_body = None;
        for _ in 0..8 {
            match fetch_health(&format!("http://{bind}"), Some(&token)) {
                Ok(h) => {
                    ok_body = Some(h);
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                    thread::sleep(Duration::from_millis(40));
                }
            }
        }
        ok_body.unwrap_or_else(|| {
            panic!(
                "health: {}",
                last_err
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "unknown".into())
            )
        })
    };
    assert!(health.ok);
    assert_eq!(health.schema, API_SCHEMA);
    assert!(health.auth_required);

    // unauthorized without token
    assert!(
        fetch_health(&format!("http://{bind}"), None).is_err()
            || fetch_health(&format!("http://{bind}"), Some("bad")).is_err()
    );

    stop.store(true, Ordering::Relaxed);
    // poke accept
    let _ = TcpStream::connect(&bind);
    let _ = handle.join();
}
