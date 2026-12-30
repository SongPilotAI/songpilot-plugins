use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::manifest::parse_semver;
use crate::paths::{
    bundle_filename, format_dir, state_file_path, InstallScope, Platform, PLUGIN_NAMES,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ManagerState {
    pub installed_version: Option<String>,
    pub installed_plugins: Vec<String>,
    pub formats: Vec<String>,
    pub install_scope: String,
    pub custom_prefix: Option<String>,
    pub last_checked_at: Option<String>,
    pub last_notified_version: Option<String>,
    pub notifications_enabled: bool,
    pub account_email: Option<String>,
}

impl Default for ManagerState {
    fn default() -> Self {
        let platform = Platform::current();
        Self {
            installed_version: None,
            installed_plugins: Vec::new(),
            formats: platform.default_formats(),
            install_scope: "user".into(),
            custom_prefix: None,
            last_checked_at: None,
            last_notified_version: None,
            notifications_enabled: false,
            account_email: None,
        }
    }
}

impl ManagerState {
    pub fn scope(&self) -> InstallScope {
        InstallScope::from_parts(&self.install_scope, self.custom_prefix.as_deref())
    }

    pub fn load(platform: Platform) -> Self {
        let path = state_file_path(platform);
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ManagerState>(&s).ok())
            .unwrap_or_else(|| Self {
                formats: platform.default_formats(),
                ..Self::default()
            })
    }

    pub fn save(&self, platform: Platform) -> Result<(), String> {
        let path = state_file_path(platform);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating state directory {}: {e}", parent.display()))?;
        }
        let tmp = path.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed serializing manager state: {e}"))?;
        fs::write(&tmp, format!("{payload}\n"))
            .map_err(|e| format!("Failed writing {}: {e}", tmp.display()))?;
        fs::rename(&tmp, &path)
            .map_err(|e| format!("Failed saving {}: {e}", path.display()))?;
        Ok(())
    }

    /// Scans the configured directories on disk so reported plugins match reality.
    pub fn scan_installed(&self, platform: Platform) -> Vec<String> {
        let scope = self.scope();
        let mut present = Vec::new();
        for name in PLUGIN_NAMES {
            let mut found = false;
            for fmt in &self.formats {
                if let (Ok(dir), Ok(fname)) = (format_dir(platform, &scope, fmt), bundle_filename(name, fmt)) {
                    let target = dir.join(fname);
                    if target_exists(&target) {
                        found = true;
                        break;
                    }
                }
            }
            if found {
                present.push((*name).to_string());
            }
        }
        present
    }

    /// Reads embedded plugin metadata to detect the lowest installed plugin version on disk.
    pub fn detect_installed_version(&self, platform: Platform) -> Option<String> {
        let scope = self.scope();
        let mut lowest: Option<((u64, u64, u64), String)> = None;

        for name in PLUGIN_NAMES {
            for fmt in &self.formats {
                let (Ok(dir), Ok(fname)) = (format_dir(platform, &scope, fmt), bundle_filename(name, fmt)) else {
                    continue;
                };
                let target = dir.join(fname);
                if !target_exists(&target) {
                    continue;
                }
                let detected = detect_bundle_version(&target, name);
                if let (Some(ver), Some(parsed)) = (detected.as_deref(), detected.as_deref().and_then(parse_semver)) {
                    match &lowest {
                        Some((cur, _)) if parsed >= *cur => {}
                        _ => lowest = Some((parsed, ver.to_string())),
                    }
                }
            }
        }

        lowest.map(|(_, v)| v)
    }

    /// Returns the detected on-disk plugin version, falling back to saved state only if plugins exist.
    pub fn effective_installed_version(&self, platform: Platform) -> Option<String> {
        if self.scan_installed(platform).is_empty() {
            return None;
        }
        self.detect_installed_version(platform)
            .or_else(|| self.installed_version.clone())
    }
}

fn detect_bundle_version(target: &Path, name: &str) -> Option<String> {
    let plist = target.join("Contents").join("Info.plist");
    if plist.is_file() {
        if let Ok(text) = fs::read_to_string(&plist) {
            if let Some(ver) = extract_version_from_plist(&text) {
                return Some(ver);
            }
        }
    }

    let candidates = [
        target.to_path_buf(),
        target.join("Contents").join("x86_64-linux").join(format!("{name}.so")),
        target.join("Contents").join("aarch64-linux").join(format!("{name}.so")),
        target.join("Contents").join("x86_64-win").join(format!("{name}.vst3")),
        target.join("Contents").join("MacOS").join(name),
    ];

    for path in candidates {
        if path.is_file() {
            if let Ok(bytes) = fs::read(&path) {
                if let Some(ver) = extract_version_from_binary(&bytes) {
                    return Some(ver);
                }
            }
        }
    }
    None
}

/// Extracts the plugin descriptor semver following `https://songpilot.ai` in a compiled plugin binary.
pub fn extract_version_from_binary(bytes: &[u8]) -> Option<String> {
    const MARKER: &[u8] = b"https://songpilot.ai";
    const WINDOW: usize = 220;

    let mut offset = 0;
    while offset + MARKER.len() <= bytes.len() {
        let rel = bytes[offset..]
            .windows(MARKER.len())
            .position(|w| w == MARKER)?;
        let start = offset + rel + MARKER.len();
        let end = (start + WINDOW).min(bytes.len());
        let slice = &bytes[start..end];
        if let Some(ver) = find_ascii_semver(slice) {
            return Some(ver);
        }
        offset = start;
    }
    None
}

fn find_ascii_semver(slice: &[u8]) -> Option<String> {
    let is_ver_char = |b: u8| b.is_ascii_digit() || b == b'.';
    let mut i = 0;
    while i < slice.len() {
        if !slice[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let prev_ok = i == 0 || !is_ver_char(slice[i - 1]);
        let mut j = i;
        while j < slice.len() && is_ver_char(slice[j]) {
            j += 1;
        }
        let next_ok = j == slice.len() || !is_ver_char(slice[j]);
        if prev_ok && next_ok {
            if let Ok(cand) = std::str::from_utf8(&slice[i..j]) {
                if parse_semver(cand).is_some() {
                    return Some(cand.to_string());
                }
            }
        }
        i = j;
    }
    None
}

/// Extracts `CFBundleShortVersionString` from a macOS `Info.plist`.
pub fn extract_version_from_plist(text: &str) -> Option<String> {
    let key = "<key>CFBundleShortVersionString</key>";
    let after_key = text.split_once(key)?.1;
    let after_open = after_key.split_once("<string>")?.1;
    let ver = after_open.split_once("</string>")?.0.trim();
    parse_semver(ver).map(|_| ver.to_string())
}

fn target_exists(path: &Path) -> bool {
    path.exists()
}

pub fn now_unix_string() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}
