use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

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
