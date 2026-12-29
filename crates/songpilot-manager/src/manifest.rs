use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::paths::Platform;

pub const DEFAULT_MANIFEST_URL: &str = "https://songpilot.ai/plugins/manifest.json";
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/SongPilotAI/songpilot-plugins/releases/latest";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AssetEntry {
    pub filename: String,
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginEntry {
    pub id: String,
    pub name: String,
    pub bundle: String,
    pub category: String,
    pub code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReleaseManifest {
    pub version: String,
    #[serde(default)]
    pub released_at: Option<String>,
    #[serde(default)]
    pub release_url: Option<String>,
    #[serde(default)]
    pub plugins: Vec<PluginEntry>,
    #[serde(default)]
    pub plugin_assets: BTreeMap<String, AssetEntry>,
    #[serde(default)]
    pub manager_assets: BTreeMap<String, AssetEntry>,
}

impl ReleaseManifest {
    pub fn plugin_asset_for(&self, platform: Platform) -> Option<&AssetEntry> {
        let keys: &[&str] = match platform {
            Platform::Linux => &["linux-x86_64", "linux"],
            Platform::MacOs => &["macos-universal", "macos"],
            Platform::Windows => &["windows-x86_64", "windows"],
        };
        keys.iter().find_map(|k| self.plugin_assets.get(*k))
    }
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: Option<&str>) -> bool {
    let Some(latest_v) = parse_semver(latest) else {
        return false;
    };
    match current.and_then(parse_semver) {
        Some(curr_v) => latest_v > curr_v,
        None => true,
    }
}

pub fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(60))
        .user_agent(&format!("songpilot-audio-manager/{}", env!("CARGO_PKG_VERSION")))
        .build()
}

pub fn fetch_manifest(override_url: Option<&str>) -> Result<ReleaseManifest, String> {
    let env_url = std::env::var("SONGPILOT_MANIFEST_URL").ok();
    let explicit = override_url.or(env_url.as_deref());
    if let Some(url) = explicit {
        return load_manifest_from_location(url);
    }

    match load_manifest_from_location(DEFAULT_MANIFEST_URL) {
        Ok(m) => Ok(m),
        Err(primary_err) => fetch_github_fallback().map_err(|fb_err| {
            format!("Primary manifest failed ({primary_err}); GitHub fallback failed ({fb_err})")
        }),
    }
}

pub fn load_manifest_from_location(location: &str) -> Result<ReleaseManifest, String> {
    let raw = if let Some(path) = location.strip_prefix("file://") {
        fs::read_to_string(path).map_err(|e| format!("Failed reading {path}: {e}"))?
    } else if Path::new(location).is_file() {
        fs::read_to_string(location).map_err(|e| format!("Failed reading {location}: {e}"))?
    } else {
        let resp = http_agent()
            .get(location)
            .call()
            .map_err(|e| format!("Request to {location} failed: {e}"))?;
        resp.into_string()
            .map_err(|e| format!("Failed reading manifest body: {e}"))?
    };
    serde_json::from_str::<ReleaseManifest>(&raw)
        .map_err(|e| format!("Invalid manifest JSON from {location}: {e}"))
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

pub fn parse_sha256sums(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let clean_name = name.trim_start_matches('*');
        if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            map.insert(clean_name.to_string(), hash.to_ascii_lowercase());
        }
    }
    map
}

fn fetch_github_fallback() -> Result<ReleaseManifest, String> {
    let agent = http_agent();
    let release: GhRelease = agent
        .get(GITHUB_LATEST_RELEASE_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub release lookup failed: {e}"))?
        .into_json()
        .map_err(|e| format!("GitHub release JSON invalid: {e}"))?;

    if let Some(manifest_asset) = release.assets.iter().find(|a| a.name == "manifest.json") {
        return load_manifest_from_location(&manifest_asset.browser_download_url);
    }

    let sums_asset = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt")
        .ok_or_else(|| "Release is missing manifest.json and SHA256SUMS.txt".to_string())?;
    let sums_text = agent
        .get(&sums_asset.browser_download_url)
        .call()
        .map_err(|e| format!("Failed downloading SHA256SUMS.txt: {e}"))?
        .into_string()
        .map_err(|e| format!("Failed reading SHA256SUMS.txt: {e}"))?;
    let sums = parse_sha256sums(&sums_text);

    let mut plugin_assets = BTreeMap::new();
    let mut manager_assets = BTreeMap::new();
    for asset in &release.assets {
        let Some(sha256) = sums.get(&asset.name) else {
            continue;
        };
        let entry = AssetEntry {
            filename: asset.name.clone(),
            url: asset.browser_download_url.clone(),
            sha256: sha256.clone(),
            size_bytes: asset.size,
        };
        if asset.name.starts_with("songpilot-plugins-") && asset.name.ends_with("-linux-x86_64.tar.gz") {
            plugin_assets.insert("linux-x86_64".into(), entry);
        } else if asset.name.starts_with("songpilot-plugins-") && asset.name.ends_with("-macos-universal.zip") {
            plugin_assets.insert("macos-universal".into(), entry);
        } else if asset.name.starts_with("songpilot-plugins-") && asset.name.ends_with("-windows-x86_64.zip") {
            plugin_assets.insert("windows-x86_64".into(), entry);
        } else if asset.name.starts_with("songpilot-audio-manager-") && asset.name.ends_with("-linux-x86_64.tar.gz") {
            manager_assets.insert("linux-x86_64".into(), entry);
        } else if asset.name.starts_with("songpilot-audio-manager-") && asset.name.ends_with("-macos-universal.zip") {
            manager_assets.insert("macos-universal".into(), entry);
        } else if asset.name.starts_with("songpilot-audio-manager-") && asset.name.ends_with("-windows-x86_64.exe") {
            manager_assets.insert("windows-x86_64-exe".into(), entry);
        } else if asset.name.starts_with("songpilot-audio-manager-") && asset.name.ends_with("-windows-x86_64.zip") {
            manager_assets.insert("windows-x86_64".into(), entry);
        }
    }

    Ok(ReleaseManifest {
        version: release.tag_name.trim_start_matches('v').to_string(),
        released_at: release.published_at,
        release_url: release.html_url,
        plugins: Vec::new(),
        plugin_assets,
        manager_assets,
    })
}
