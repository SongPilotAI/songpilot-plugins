use std::process::Command;

use crate::paths::Platform;
use crate::state::ManagerState;

pub fn should_notify(state: &ManagerState, latest_version: &str, force: bool) -> bool {
    if force {
        return true;
    }
    state.last_notified_version.as_deref() != Some(latest_version)
}

pub fn send_update_notification(platform: Platform, version: &str) -> Result<(), String> {
    let title = format!("SongPilot Audio v{version} Available");
    let body = "Open SongPilot Audio Manager or run 'songpilot-audio-manager update' to update all 11 plugins.";

    match platform {
        Platform::Linux => {
            let status = Command::new("notify-send")
                .args([
                    "--app-name=SongPilot Audio Manager",
                    "--urgency=normal",
                    &title,
                    body,
                ])
                .status()
                .map_err(|e| format!("Failed invoking notify-send: {e}"))?;
            if !status.success() {
                return Err(format!("notify-send exited with status {status}"));
            }
            Ok(())
        }
        Platform::MacOs => {
            let script = format!(
                "display notification \"{}\" with title \"SongPilot Audio Manager\" subtitle \"{}\"",
                escape_applescript(body),
                escape_applescript(&title)
            );
            let status = Command::new("osascript")
                .args(["-e", &script])
                .status()
                .map_err(|e| format!("Failed invoking osascript: {e}"))?;
            if !status.success() {
                return Err(format!("osascript exited with status {status}"));
            }
            Ok(())
        }
        Platform::Windows => {
            let xml_title = escape_xml(&title);
            let xml_body = escape_xml(body);
            let ps = format!(
                "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
                 $xml = [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime]::new(); \
                 $xml.LoadXml('<toast><visual><binding template=\"ToastGeneric\"><text>{xml_title}</text><text>{xml_body}</text></binding></visual></toast>'); \
                 $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); \
                 [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('SongPilot Audio Manager').Show($toast)"
            );
            let status = Command::new("powershell")
                .args(["-NoProfile", "-Command", &ps])
                .status()
                .map_err(|e| format!("Failed invoking powershell toast notification: {e}"))?;
            if !status.success() {
                return Err(format!("powershell exited with status {status}"));
            }
            Ok(())
        }
    }
}

fn escape_applescript(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
