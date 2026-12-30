use std::env;
use std::process::ExitCode;

use songpilot_manager::installer::{install_from_manifest, uninstall_plugins};
use songpilot_manager::manifest::{fetch_manifest, is_newer};
use songpilot_manager::notify::{send_update_notification, should_notify};
use songpilot_manager::paths::{normalize_formats, InstallScope, Platform, PLUGIN_NAMES};
use songpilot_manager::scheduler;
use songpilot_manager::state::{now_unix_string, ManagerState};
use songpilot_manager::ui::run_ui;

fn print_help() {
    println!(
        "SongPilot Audio Manager v{}

Usage: songpilot-audio-manager [command] [options]

Commands:
  ui [--no-open] [--port <port>] [--no-auto-update]   Launch local web UI (default)
  install [options]                       Download, verify, and install all 11 plugins
  update [--manifest <url>]               Update installed plugins to latest release
  status [--json] [--manifest <url>]      Show installed and latest versions
  check-updates [--notify] [--force]      Check for updates and optionally notify OS
  schedule <enable|disable|status>        Manage daily update notification checks
  uninstall [options]                     Remove installed SongPilot plugin bundles
  --version                               Print manager version
  --help                                  Show this help text

Install / Uninstall options:
  --formats <csv>                         Subset of clap,vst3,au (au on macOS)
  --system                                Use system-wide plugin folders
  --prefix <dir>                          Install into <dir>/clap, <dir>/vst3, <dir>/au
  --manifest <url|path>                   Override release manifest URL or local file",
        env!("CARGO_PKG_VERSION")
    );
}

fn take_opt(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
}

fn parse_scope(args: &[String], state: &ManagerState) -> InstallScope {
    if let Some(prefix) = take_opt(args, "--prefix") {
        InstallScope::Prefix(prefix.into())
    } else if args.iter().any(|a| a == "--system") {
        InstallScope::System
    } else if args.iter().any(|a| a == "--user") {
        InstallScope::User
    } else {
        state.scope()
    }
}

fn parse_formats(args: &[String], platform: Platform, scope: &InstallScope, state: &ManagerState) -> Vec<String> {
    if let Some(csv) = take_opt(args, "--formats") {
        let items: Vec<String> = csv.split(',').map(|s| s.to_string()).collect();
        normalize_formats(&items, platform, scope)
    } else if state.formats.is_empty() {
        platform.default_formats()
    } else {
        normalize_formats(&state.formats, platform, scope)
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let platform = Platform::current();

    if args.is_empty() || args[0] == "ui" {
        let no_open = args.iter().any(|a| a == "--no-open");
        let port = take_opt(&args, "--port").and_then(|p| p.parse::<u16>().ok());
        let auto_update = !args.iter().any(|a| a == "--no-auto-update");
        return run_ui(!no_open, port, auto_update);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "-V" | "--version" | "version" => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "install" => {
            let state = ManagerState::load(platform);
            let scope = parse_scope(&args[1..], &state);
            let formats = parse_formats(&args[1..], platform, &scope, &state);
            let manifest_url = take_opt(&args[1..], "--manifest");
            let manifest = fetch_manifest(manifest_url.as_deref())?;
            let report = install_from_manifest(&manifest, platform, &scope, &formats)?;
            println!(
                "Installed SongPilot Audio v{} ({} plugins) [{}] to {}",
                report.version,
                report.installed_plugins.len(),
                report.formats.join(", "),
                report.target_dirs.join(", ")
            );
            Ok(())
        }
        "update" => {
            let state = ManagerState::load(platform);
            let scope = parse_scope(&args[1..], &state);
            let formats = parse_formats(&args[1..], platform, &scope, &state);
            let manifest_url = take_opt(&args[1..], "--manifest");
            let manifest = fetch_manifest(manifest_url.as_deref())?;
            let installed_ver = state.effective_installed_version(platform);
            let installed_count = state.scan_installed(platform).len();
            if !is_newer(&manifest.version, installed_ver.as_deref())
                && installed_count >= PLUGIN_NAMES.len()
                && !args.iter().any(|a| a == "--force")
            {
                println!("Already up to date (v{}).", manifest.version);
                return Ok(());
            }
            let report = install_from_manifest(&manifest, platform, &scope, &formats)?;
            println!(
                "Updated SongPilot Audio to v{} [{}]",
                report.version,
                report.formats.join(", ")
            );
            Ok(())
        }
        "status" => {
            let mut state = ManagerState::load(platform);
            let installed_plugins = state.scan_installed(platform);
            let installed_ver = state.effective_installed_version(platform);
            state.installed_plugins = installed_plugins.clone();
            let sched = scheduler::status(platform);
            let manifest_url = take_opt(&args[1..], "--manifest");
            let manifest = fetch_manifest(manifest_url.as_deref()).ok();
            let latest = manifest.as_ref().map(|m| m.version.clone());
            let update_avail = latest
                .as_deref()
                .map(|l| is_newer(l, installed_ver.as_deref()) || installed_plugins.len() < PLUGIN_NAMES.len())
                .unwrap_or(false);

            if args.iter().any(|a| a == "--json") {
                let obj = serde_json::json!({
                    "platform": platform.id(),
                    "managerVersion": env!("CARGO_PKG_VERSION"),
                    "installedVersion": installed_ver,
                    "installedCount": installed_plugins.len(),
                    "installedPlugins": installed_plugins,
                    "formats": state.formats,
                    "scope": state.install_scope,
                    "latestVersion": latest,
                    "updateAvailable": update_avail,
                    "notificationsEnabled": sched.enabled,
                    "notificationsDetail": sched.detail,
                });
                println!("{}", serde_json::to_string_pretty(&obj).unwrap_or_default());
            } else {
                println!("SongPilot Audio Manager v{} ({})", env!("CARGO_PKG_VERSION"), platform.label());
                println!(
                    "Installed: {} ({} plugins, formats: {})",
                    installed_ver.as_deref().unwrap_or("none"),
                    installed_plugins.len(),
                    state.formats.join(", ")
                );
                if let Some(l) = latest {
                    println!("Latest:    v{l}{}", if update_avail { " (update available)" } else { "" });
                }
                println!("Notify:    {}", sched.detail);
            }
            Ok(())
        }
        "check-updates" => {
            let manifest_url = take_opt(&args[1..], "--manifest");
            let notify = args.iter().any(|a| a == "--notify");
            let force = args.iter().any(|a| a == "--force");
            let manifest = fetch_manifest(manifest_url.as_deref())?;
            let mut state = ManagerState::load(platform);
            let installed_ver = state.effective_installed_version(platform);
            state.last_checked_at = Some(now_unix_string());
            let update_avail = is_newer(&manifest.version, installed_ver.as_deref())
                || state.scan_installed(platform).len() < PLUGIN_NAMES.len();
            if update_avail {
                println!("Update available: v{}", manifest.version);
                if notify && should_notify(&state, &manifest.version, force) {
                    if let Err(e) = send_update_notification(platform, &manifest.version) {
                        eprintln!("Notification warning: {e}");
                    } else {
                        state.last_notified_version = Some(manifest.version.clone());
                    }
                }
            } else {
                println!("Up to date (v{}).", manifest.version);
            }
            state.save(platform)?;
            Ok(())
        }
        "schedule" => {
            let action = args.get(1).map(|s| s.as_str()).unwrap_or("status");
            match action {
                "enable" => {
                    let s = scheduler::enable(platform)?;
                    println!("Enabled: {}", s.detail);
                }
                "disable" => {
                    let s = scheduler::disable(platform)?;
                    println!("Disabled: {}", s.detail);
                }
                "status" => {
                    let s = scheduler::status(platform);
                    println!("{}: {}", if s.enabled { "enabled" } else { "disabled" }, s.detail);
                }
                other => return Err(format!("Unknown schedule action '{other}' (expected enable|disable|status)")),
            }
            Ok(())
        }
        "uninstall" => {
            let state = ManagerState::load(platform);
            let scope = parse_scope(&args[1..], &state);
            let formats = parse_formats(&args[1..], platform, &scope, &state);
            let removed = uninstall_plugins(platform, &scope, &formats)?;
            println!("Removed {} plugin bundle(s).", removed.len());
            Ok(())
        }
        other => Err(format!("Unknown command '{other}'. Run with --help for usage.")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("songpilot-audio-manager: {err}");
            ExitCode::FAILURE
        }
    }
}
