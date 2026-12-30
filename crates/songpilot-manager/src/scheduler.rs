use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::paths::{home_dir, Platform};
use crate::state::ManagerState;

#[derive(Clone, Debug)]
pub struct ScheduleStatus {
    pub enabled: bool,
    pub detail: String,
    pub unit_path: Option<String>,
}

fn linux_unit_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
        .join("systemd")
        .join("user")
}

fn linux_desktop_path() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local").join("share"))
        .join("applications")
        .join("songpilot-audio-manager.desktop")
}

fn macos_plist_path() -> PathBuf {
    home_dir()
        .join("Library")
        .join("LaunchAgents")
        .join("ai.songpilot.audio-manager.plist")
}

pub fn enable(platform: Platform) -> Result<ScheduleStatus, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Failed locating manager executable: {e}"))?;
    let exe_str = exe.display().to_string();

    let status = match platform {
        Platform::Linux => {
            let dir = linux_unit_dir();
            fs::create_dir_all(&dir)
                .map_err(|e| format!("Failed creating systemd user dir {}: {e}", dir.display()))?;
            let service_path = dir.join("songpilot-audio-manager.service");
            let timer_path = dir.join("songpilot-audio-manager.timer");

            let service_body = format!(
                "[Unit]\nDescription=SongPilot Audio Manager update check\n\n[Service]\nType=oneshot\nExecStart=\"{exe_str}\" check-updates --notify\n"
            );
            let timer_body = "[Unit]\nDescription=Daily SongPilot Audio plugin update check\n\n[Timer]\nOnStartupSec=5m\nOnUnitActiveSec=24h\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n";

            fs::write(&service_path, service_body)
                .map_err(|e| format!("Failed writing {}: {e}", service_path.display()))?;
            fs::write(&timer_path, timer_body)
                .map_err(|e| format!("Failed writing {}: {e}", timer_path.display()))?;

            // Write desktop entry for Omarchy (Walker/Rofi) and GNOME/KDE launchers.
            let desktop = linux_desktop_path();
            if let Some(parent) = desktop.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(
                &desktop,
                format!(
                    "[Desktop Entry]\nType=Application\nName=SongPilot Audio Manager\nComment=Install and update SongPilot free audio plugins\nExec=\"{exe_str}\" ui\nIcon=audio-card\nTerminal=false\nCategories=AudioVideo;Audio;Music;\n"
                ),
            );

            let detail = match Command::new("systemctl")
                .args(["--user", "daemon-reload"])
                .status()
            {
                Ok(s) if s.success() => {
                    match Command::new("systemctl")
                        .args(["--user", "enable", "--now", "songpilot-audio-manager.timer"])
                        .status()
                    {
                        Ok(en) if en.success() => "systemd user timer enabled and running".into(),
                        _ => "unit files written; enable manually with systemctl --user enable --now songpilot-audio-manager.timer".into(),
                    }
                }
                _ => "unit files written; systemd user session unavailable in this environment".into(),
            };
            ScheduleStatus {
                enabled: true,
                detail,
                unit_path: Some(timer_path.display().to_string()),
            }
        }
        Platform::MacOs => {
            let plist = macos_plist_path();
            if let Some(parent) = plist.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed creating LaunchAgents dir: {e}"))?;
            }
            let body = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>ai.songpilot.audio-manager</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe_str}</string>
    <string>check-updates</string>
    <string>--notify</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>StartInterval</key><integer>86400</integer>
</dict></plist>
"#
            );
            fs::write(&plist, body)
                .map_err(|e| format!("Failed writing LaunchAgent plist: {e}"))?;
            let _ = Command::new("launchctl")
                .args(["load", "-w"])
                .arg(&plist)
                .status();
            ScheduleStatus {
                enabled: true,
                detail: "macOS LaunchAgent installed".into(),
                unit_path: Some(plist.display().to_string()),
            }
        }
        Platform::Windows => {
            let cmd = format!("\"{exe_str}\" check-updates --notify");
            let st = Command::new("schtasks")
                .args([
                    "/Create",
                    "/SC",
                    "DAILY",
                    "/TN",
                    "SongPilotAudioManagerUpdateCheck",
                    "/TR",
                    &cmd,
                    "/F",
                ])
                .status()
                .map_err(|e| format!("Failed running schtasks: {e}"))?;
            if !st.success() {
                return Err(format!("schtasks exited with status {st}"));
            }
            ScheduleStatus {
                enabled: true,
                detail: "Windows Scheduled Task created".into(),
                unit_path: Some("SongPilotAudioManagerUpdateCheck".into()),
            }
        }
    };

    let mut state = ManagerState::load(platform);
    state.notifications_enabled = true;
    state.save(platform)?;
    Ok(status)
}

pub fn disable(platform: Platform) -> Result<ScheduleStatus, String> {
    let status = match platform {
        Platform::Linux => {
            let _ = Command::new("systemctl")
                .args(["--user", "disable", "--now", "songpilot-audio-manager.timer"])
                .status();
            let dir = linux_unit_dir();
            let _ = fs::remove_file(dir.join("songpilot-audio-manager.timer"));
            let _ = fs::remove_file(dir.join("songpilot-audio-manager.service"));
            let _ = Command::new("systemctl")
                .args(["--user", "daemon-reload"])
                .status();
            ScheduleStatus {
                enabled: false,
                detail: "systemd user timer removed".into(),
                unit_path: None,
            }
        }
        Platform::MacOs => {
            let plist = macos_plist_path();
            if plist.exists() {
                let _ = Command::new("launchctl")
                    .args(["unload", "-w"])
                    .arg(&plist)
                    .status();
                let _ = fs::remove_file(&plist);
            }
            ScheduleStatus {
                enabled: false,
                detail: "macOS LaunchAgent removed".into(),
                unit_path: None,
            }
        }
        Platform::Windows => {
            let _ = Command::new("schtasks")
                .args(["/Delete", "/TN", "SongPilotAudioManagerUpdateCheck", "/F"])
                .status();
            ScheduleStatus {
                enabled: false,
                detail: "Windows Scheduled Task removed".into(),
                unit_path: None,
            }
        }
    };

    let mut state = ManagerState::load(platform);
    state.notifications_enabled = false;
    state.save(platform)?;
    Ok(status)
}

pub fn status(platform: Platform) -> ScheduleStatus {
    match platform {
        Platform::Linux => {
            let timer = linux_unit_dir().join("songpilot-audio-manager.timer");
            if timer.exists() {
                ScheduleStatus {
                    enabled: true,
                    detail: "Daily update timer installed".into(),
                    unit_path: Some(timer.display().to_string()),
                }
            } else {
                ScheduleStatus {
                    enabled: false,
                    detail: "Update notifications disabled".into(),
                    unit_path: None,
                }
            }
        }
        Platform::MacOs => {
            let plist = macos_plist_path();
            if plist.exists() {
                ScheduleStatus {
                    enabled: true,
                    detail: "Daily LaunchAgent installed".into(),
                    unit_path: Some(plist.display().to_string()),
                }
            } else {
                ScheduleStatus {
                    enabled: false,
                    detail: "Update notifications disabled".into(),
                    unit_path: None,
                }
            }
        }
        Platform::Windows => {
            let ok = Command::new("schtasks")
                .args(["/Query", "/TN", "SongPilotAudioManagerUpdateCheck"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            ScheduleStatus {
                enabled: ok,
                detail: if ok {
                    "Daily Scheduled Task installed".into()
                } else {
                    "Update notifications disabled".into()
                },
                unit_path: if ok {
                    Some("SongPilotAudioManagerUpdateCheck".into())
                } else {
                    None
                },
            }
        }
    }
}
