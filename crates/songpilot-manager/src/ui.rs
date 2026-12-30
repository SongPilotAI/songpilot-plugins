use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use serde::Deserialize;

use crate::installer::{install_from_manifest, to_hex, uninstall_plugins};
use crate::manifest::{fetch_manifest, is_newer};
use crate::notify::{send_update_notification, should_notify};
use crate::paths::{normalize_formats, InstallScope, Platform, PLUGIN_NAMES};
use crate::scheduler;
use crate::signup::signup_url;
use crate::state::{now_unix_string, ManagerState};

const UI_HTML: &str = include_str!("ui.html");

pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 16];
    let _ = getrandom::fill(&mut bytes);
    to_hex(&bytes)
}

pub fn run_ui(open_browser: bool, requested_port: Option<u16>, auto_update: bool) -> Result<(), String> {
    let port = requested_port.unwrap_or(0);
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("Failed binding local UI server: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("Failed reading local address: {e}"))?;
    let token = generate_session_token();
    let url = format!("http://127.0.0.1:{}/?token={token}", local_addr.port());

    println!("SongPilot Audio Manager UI running at {url}");
    if open_browser {
        let _ = open_in_browser(&url);
    }

    let quit = Arc::new(AtomicBool::new(false));
    for incoming in listener.incoming() {
        if quit.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(stream) = incoming {
            let _ = handle_connection_with_options(stream, &token, None, &quit, auto_update);
        }
        if quit.load(Ordering::SeqCst) {
            break;
        }
    }
    Ok(())
}

/// Processes a single HTTP request (exposed for integration testing).
pub fn handle_connection(
    stream: TcpStream,
    token: &str,
    manifest_override: Option<&str>,
    quit: &AtomicBool,
) -> Result<(), String> {
    handle_connection_with_options(stream, token, manifest_override, quit, true)
}

pub fn handle_connection_with_options(
    mut stream: TcpStream,
    token: &str,
    manifest_override: Option<&str>,
    quit: &AtomicBool,
    auto_update: bool,
) -> Result<(), String> {
    let mut reader = BufReader::new(
        stream
            .try_clone()
            .map_err(|e| format!("Failed cloning stream: {e}"))?,
    );
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return Ok(());
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");

    let mut content_len: usize = 0;
    let mut req_token: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if key == "content-length" {
                content_len = val.parse::<usize>().unwrap_or(0).min(1024 * 1024);
            } else if key == "x-manager-token" {
                req_token = Some(val.to_string());
            }
        }
    }

    let mut body = vec![0u8; content_len];
    if content_len > 0 {
        let _ = reader.read_exact(&mut body);
    }

    let (status, content_type, resp_body) = route(
        method,
        path,
        req_token.as_deref(),
        token,
        &body,
        manifest_override,
        quit,
        auto_update,
    );

    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        resp_body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&resp_body);
    let _ = stream.flush();
    Ok(())
}

#[derive(Deserialize, Default)]
struct InstallPayload {
    #[serde(default)]
    formats: Vec<String>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    prefix: Option<String>,
}

#[derive(Deserialize)]
struct SchedulePayload {
    enabled: bool,
}

fn json_bytes(v: serde_json::Value) -> Vec<u8> {
    serde_json::to_vec(&v).unwrap_or_else(|_| b"{}".to_vec())
}

fn status_json(
    platform: Platform,
    manifest_override: Option<&str>,
    check_remote: bool,
    auto_update: bool,
) -> serde_json::Value {
    let mut state = ManagerState::load(platform);
    let installed_plugins = state.scan_installed(platform);
    let effective_version = state.effective_installed_version(platform);
    state.installed_plugins = installed_plugins.clone();
    let sched = scheduler::status(platform);

    let mut latest_version: Option<String> = None;
    let mut remote_error: Option<String> = None;
    let mut update_available = false;

    if check_remote {
        match fetch_manifest(manifest_override) {
            Ok(m) => {
                update_available = is_newer(&m.version, effective_version.as_deref())
                    || installed_plugins.len() < PLUGIN_NAMES.len();
                latest_version = Some(m.version);
                state.last_checked_at = Some(now_unix_string());
                let _ = state.save(platform);
            }
            Err(e) => remote_error = Some(e),
        }
    }

    serde_json::json!({
        "platform": platform.id(),
        "platformLabel": platform.label(),
        "supportedFormats": platform.supported_formats(),
        "managerVersion": env!("CARGO_PKG_VERSION"),
        "installedVersion": effective_version,
        "installedPlugins": installed_plugins,
        "allPlugins": PLUGIN_NAMES,
        "formats": state.formats,
        "scope": state.install_scope,
        "customPrefix": state.custom_prefix,
        "latestVersion": latest_version,
        "updateAvailable": update_available,
        "autoUpdate": auto_update,
        "lastCheckedAt": state.last_checked_at,
        "notificationsEnabled": sched.enabled,
        "notificationsDetail": sched.detail,
        "accountEmail": state.account_email,
        "signupUrl": signup_url(),
        "remoteError": remote_error,
    })
}

fn route(
    method: &str,
    path: &str,
    req_token: Option<&str>,
    expected_token: &str,
    body: &[u8],
    manifest_override: Option<&str>,
    quit: &AtomicBool,
    auto_update: bool,
) -> (&'static str, &'static str, Vec<u8>) {
    let platform = Platform::current();

    if method == "GET" && (path == "/" || path == "/index.html") {
        let html = UI_HTML.replace("__SESSION_TOKEN__", expected_token);
        return ("200 OK", "text/html; charset=utf-8", html.into_bytes());
    }

    if method == "GET" && path == "/api/status" {
        return (
            "200 OK",
            "application/json",
            json_bytes(status_json(platform, manifest_override, false, auto_update)),
        );
    }

    if method == "POST" {
        if req_token != Some(expected_token) {
            return (
                "403 Forbidden",
                "application/json",
                json_bytes(serde_json::json!({ "ok": false, "error": "Invalid session token." })),
            );
        }

        return match path {
            "/api/check-updates" => {
                let data = status_json(platform, manifest_override, true, auto_update);
                if let Some(ver) = data.get("latestVersion").and_then(|v| v.as_str()) {
                    let update = data.get("updateAvailable").and_then(|v| v.as_bool()).unwrap_or(false);
                    if update {
                        let mut st = ManagerState::load(platform);
                        if should_notify(&st, ver, false) && send_update_notification(platform, ver).is_ok() {
                            st.last_notified_version = Some(ver.to_string());
                            let _ = st.save(platform);
                        }
                    }
                }
                ("200 OK", "application/json", json_bytes(serde_json::json!({ "ok": true, "status": data })))
            }
            "/api/install" | "/api/update" => {
                let payload: InstallPayload = serde_json::from_slice(body).unwrap_or_default();
                let st = ManagerState::load(platform);
                let scope = match payload.scope.as_deref() {
                    Some(s) => InstallScope::from_parts(s, payload.prefix.as_deref()),
                    None => st.scope(),
                };
                let fmts = if payload.formats.is_empty() {
                    st.formats.clone()
                } else {
                    normalize_formats(&payload.formats, platform, &scope)
                };
                match fetch_manifest(manifest_override)
                    .and_then(|m| install_from_manifest(&m, platform, &scope, &fmts))
                {
                    Ok(report) => (
                        "200 OK",
                        "application/json",
                        json_bytes(serde_json::json!({
                            "ok": true,
                            "version": report.version,
                            "formats": report.formats,
                            "targetDirs": report.target_dirs,
                            "status": status_json(platform, manifest_override, false, auto_update),
                        })),
                    ),
                    Err(e) => (
                        "500 Internal Server Error",
                        "application/json",
                        json_bytes(serde_json::json!({ "ok": false, "error": e })),
                    ),
                }
            }
            "/api/uninstall" => {
                let payload: InstallPayload = serde_json::from_slice(body).unwrap_or_default();
                let st = ManagerState::load(platform);
                let scope = match payload.scope.as_deref() {
                    Some(s) => InstallScope::from_parts(s, payload.prefix.as_deref()),
                    None => st.scope(),
                };
                let fmts = if payload.formats.is_empty() {
                    st.formats.clone()
                } else {
                    normalize_formats(&payload.formats, platform, &scope)
                };
                match uninstall_plugins(platform, &scope, &fmts) {
                    Ok(removed) => (
                        "200 OK",
                        "application/json",
                        json_bytes(serde_json::json!({
                            "ok": true,
                            "removedCount": removed.len(),
                            "status": status_json(platform, manifest_override, false, auto_update),
                        })),
                    ),
                    Err(e) => (
                        "500 Internal Server Error",
                        "application/json",
                        json_bytes(serde_json::json!({ "ok": false, "error": e })),
                    ),
                }
            }
            "/api/schedule" => {
                let payload: Result<SchedulePayload, _> = serde_json::from_slice(body);
                let Ok(p) = payload else {
                    return (
                        "400 Bad Request",
                        "application/json",
                        json_bytes(serde_json::json!({ "ok": false, "error": "Invalid JSON body." })),
                    );
                };
                let res = if p.enabled {
                    scheduler::enable(platform)
                } else {
                    scheduler::disable(platform)
                };
                match res {
                    Ok(s) => (
                        "200 OK",
                        "application/json",
                        json_bytes(serde_json::json!({
                            "ok": true,
                            "enabled": s.enabled,
                            "detail": s.detail,
                            "status": status_json(platform, manifest_override, false, auto_update),
                        })),
                    ),
                    Err(e) => (
                        "500 Internal Server Error",
                        "application/json",
                        json_bytes(serde_json::json!({ "ok": false, "error": e })),
                    ),
                }
            }
            "/api/open-signup" => {
                let url = signup_url();
                if std::env::var_os("SONGPILOT_MANAGER_NO_BROWSER").is_none() {
                    if let Err(e) = open_in_browser(&url) {
                        return (
                            "500 Internal Server Error",
                            "application/json",
                            json_bytes(serde_json::json!({ "ok": false, "error": e })),
                        );
                    }
                }
                (
                    "200 OK",
                    "application/json",
                    json_bytes(serde_json::json!({ "ok": true, "url": url })),
                )
            }
            "/api/quit" => {
                quit.store(true, Ordering::SeqCst);
                (
                    "200 OK",
                    "application/json",
                    json_bytes(serde_json::json!({ "ok": true })),
                )
            }
            _ => (
                "404 Not Found",
                "application/json",
                json_bytes(serde_json::json!({ "ok": false, "error": "Not found." })),
            ),
        };
    }

    (
        "404 Not Found",
        "application/json",
        json_bytes(serde_json::json!({ "ok": false, "error": "Not found." })),
    )
}

fn open_in_browser(url: &str) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn().map_err(|e| e.to_string())?;
    } else if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map_err(|e| e.to_string())?;
    } else {
        Command::new("xdg-open").arg(url).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}
