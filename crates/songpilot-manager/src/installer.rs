use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use tar::Archive;
use zip::ZipArchive;

use crate::manifest::{http_agent, AssetEntry, ReleaseManifest};
use crate::paths::{
    archive_subdir, bundle_filename, format_dir, normalize_formats, InstallScope, Platform,
    PLUGIN_NAMES,
};
use crate::state::{now_unix_string, ManagerState};

#[derive(Clone, Debug)]
pub struct InstallReport {
    pub version: String,
    pub formats: Vec<String>,
    pub installed_plugins: Vec<String>,
    pub target_dirs: Vec<String>,
}

pub fn compute_sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed opening {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(to_hex(&hasher.finalize()))
}

pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn download_and_verify(asset: &AssetEntry, dest_path: &Path) -> Result<(), String> {
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating temp directory: {e}"))?;
    }

    let mut hasher = Sha256::new();
    let mut out = File::create(dest_path)
        .map_err(|e| format!("Failed creating {}: {e}", dest_path.display()))?;

    let mut reader: Box<dyn Read> = if let Some(local_path) = asset.url.strip_prefix("file://") {
        let f = File::open(local_path)
            .map_err(|e| format!("Failed opening local archive {local_path}: {e}"))?;
        Box::new(f)
    } else {
        let resp = http_agent()
            .get(&asset.url)
            .call()
            .map_err(|e| format!("Download failed from {}: {e}", asset.url))?;
        Box::new(resp.into_reader())
    };

    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Failed reading archive stream: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        out.write_all(&buf[..n])
            .map_err(|e| format!("Failed writing archive: {e}"))?;
    }
    out.flush()
        .map_err(|e| format!("Failed flushing archive: {e}"))?;
    drop(out);

    let actual = to_hex(&hasher.finalize());
    let expected = asset.sha256.trim().to_ascii_lowercase();
    if expected.len() != 64 || actual != expected {
        let _ = fs::remove_file(dest_path);
        return Err(format!(
            "SHA-256 verification failed for {} (expected {expected}, got {actual})",
            asset.filename
        ));
    }
    Ok(())
}

fn is_safe_relative(path: &Path) -> bool {
    !path.is_absolute()
        && path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

pub fn extract_tar_gz(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file =
        File::open(archive_path).map_err(|e| format!("Failed opening tar.gz archive: {e}"))?;
    let dec = GzDecoder::new(file);
    let mut archive = Archive::new(dec);
    for entry in archive
        .entries()
        .map_err(|e| format!("Failed reading tar.gz entries: {e}"))?
    {
        let mut entry = entry.map_err(|e| format!("Invalid tar entry: {e}"))?;
        let rel = entry
            .path()
            .map_err(|e| format!("Invalid tar entry path: {e}"))?
            .into_owned();
        if !is_safe_relative(&rel) {
            return Err(format!(
                "Refusing unsafe path in archive: {}",
                rel.display()
            ));
        }
        let target = dest_dir.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
        }
        entry
            .unpack(&target)
            .map_err(|e| format!("Failed extracting {}: {e}", rel.display()))?;
    }
    Ok(())
}

pub fn extract_zip(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = File::open(archive_path).map_err(|e| format!("Failed opening zip archive: {e}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| format!("Failed reading zip archive: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading zip entry {i}: {e}"))?;
        let Some(rel) = entry.enclosed_name() else {
            return Err(format!("Refusing unsafe path in zip entry: {}", entry.name()));
        };
        let target = dest_dir.join(&rel);
        if entry.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("Failed creating {}: {e}", target.display()))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
            }
            let mut out = File::create(&target)
                .map_err(|e| format!("Failed creating {}: {e}", target.display()))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Failed extracting {}: {e}", rel.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = entry.unix_mode() {
                    let _ = fs::set_permissions(&target, fs::Permissions::from_mode(mode));
                }
            }
        }
    }
    Ok(())
}

fn copy_tree(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_dir() {
        fs::create_dir_all(dst)
            .map_err(|e| format!("Failed creating directory {}: {e}", dst.display()))?;
        for entry in fs::read_dir(src)
            .map_err(|e| format!("Failed reading directory {}: {e}", src.display()))?
        {
            let entry = entry.map_err(|e| format!("Failed reading dir entry: {e}"))?;
            copy_tree(&entry.path(), &dst.join(entry.file_name()))?;
        }
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating directory {}: {e}", parent.display()))?;
        }
        fs::copy(src, dst)
            .map_err(|e| format!("Failed copying {} to {}: {e}", src.display(), dst.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let meta = fs::metadata(src).ok();
            let mode = meta
                .map(|m| m.permissions().mode())
                .unwrap_or(0o755);
            if mode & 0o111 != 0 || dst.extension().and_then(|s| s.to_str()) == Some("clap") {
                let _ = fs::set_permissions(dst, fs::Permissions::from_mode(0o755));
            }
        }
    }
    Ok(())
}

fn install_bundle(src: &Path, dst: &Path) -> Result<(), String> {
    let parent = dst
        .parent()
        .ok_or_else(|| format!("Invalid destination path: {}", dst.display()))?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("Failed creating plugin directory {}: {e}", parent.display()))?;

    let tmp_name = format!(
        ".{}.sp_tmp",
        dst.file_name().and_then(|s| s.to_str()).unwrap_or("plugin")
    );
    let tmp_dst = parent.join(tmp_name);
    if tmp_dst.exists() {
        let _ = remove_any(&tmp_dst);
    }

    copy_tree(src, &tmp_dst)?;

    if dst.exists() {
        remove_any(dst)?;
    }
    fs::rename(&tmp_dst, dst)
        .map_err(|e| format!("Failed placing bundle at {}: {e}", dst.display()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if dst.is_file() {
            let _ = fs::set_permissions(dst, fs::Permissions::from_mode(0o755));
        } else {
            let macos_bin_dir = dst.join("Contents").join("MacOS");
            if macos_bin_dir.is_dir() {
                if let Ok(rd) = fs::read_dir(&macos_bin_dir) {
                    for ent in rd.flatten() {
                        let p = ent.path();
                        if p.is_file() {
                            let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o755));
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(dst)
            .status();
    }

    Ok(())
}

fn remove_any(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    if path.is_dir() {
        fs::remove_dir_all(path)
            .map_err(|e| format!("Failed removing directory {}: {e}", path.display()))
    } else {
        fs::remove_file(path)
            .map_err(|e| format!("Failed removing file {}: {e}", path.display()))
    }
}

fn refresh_macos_audio_units() {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("killall")
            .args(["-9", "AudioComponentRegistrar"])
            .status();
    }
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut rand = [0u8; 8];
    let _ = getrandom::fill(&mut rand);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("songpilot-{label}-{pid}-{}", to_hex(&rand)))
}

pub fn install_from_manifest(
    manifest: &ReleaseManifest,
    platform: Platform,
    scope: &InstallScope,
    requested_formats: &[String],
) -> Result<InstallReport, String> {
    let asset = manifest
        .plugin_asset_for(platform)
        .ok_or_else(|| format!("No release archive found for {}", platform.label()))?;
    let formats = normalize_formats(requested_formats, platform, scope);

    let stage_root = unique_temp_dir("install");
    let archive_path = stage_root.join(&asset.filename);
    let extract_dir = stage_root.join("extracted");

    let result = (|| {
        download_and_verify(asset, &archive_path)?;
        fs::create_dir_all(&extract_dir)
            .map_err(|e| format!("Failed creating extraction dir: {e}"))?;

        if asset.filename.ends_with(".tar.gz") || asset.filename.ends_with(".tgz") {
            extract_tar_gz(&archive_path, &extract_dir)?;
        } else if asset.filename.ends_with(".zip") {
            extract_zip(&archive_path, &extract_dir)?;
        } else {
            return Err(format!("Unsupported archive format: {}", asset.filename));
        }

        // Verify all 11 plugins exist for every requested format before modifying target dirs.
        for fmt in &formats {
            let sub = archive_subdir(fmt)?;
            for name in PLUGIN_NAMES {
                let fname = bundle_filename(name, fmt)?;
                let src = extract_dir.join(sub).join(&fname);
                if !src.exists() {
                    return Err(format!("Archive is missing expected bundle {sub}/{fname}"));
                }
            }
        }

        let mut target_dirs = Vec::new();
        let mut installed_au = false;
        for fmt in &formats {
            let sub = archive_subdir(fmt)?;
            let dir = format_dir(platform, scope, fmt)?;
            target_dirs.push(dir.display().to_string());
            if fmt == "au" {
                installed_au = true;
            }
            for name in PLUGIN_NAMES {
                let fname = bundle_filename(name, fmt)?;
                let src = extract_dir.join(sub).join(&fname);
                let dst = dir.join(&fname);
                install_bundle(&src, &dst)?;
            }
        }

        if installed_au {
            refresh_macos_audio_units();
        }

        let mut state = ManagerState::load(platform);
        state.installed_version = Some(manifest.version.clone());
        state.formats = formats.clone();
        state.install_scope = scope.as_str().to_string();
        state.custom_prefix = match scope {
            InstallScope::Prefix(p) => Some(p.display().to_string()),
            _ => None,
        };
        state.last_checked_at = Some(now_unix_string());
        state.installed_plugins = PLUGIN_NAMES.iter().map(|s| (*s).to_string()).collect();
        state.save(platform)?;

        Ok(InstallReport {
            version: manifest.version.clone(),
            formats,
            installed_plugins: state.installed_plugins,
            target_dirs,
        })
    })();

    let _ = fs::remove_dir_all(&stage_root);
    result
}

pub fn uninstall_plugins(
    platform: Platform,
    scope: &InstallScope,
    requested_formats: &[String],
) -> Result<Vec<String>, String> {
    let formats = normalize_formats(requested_formats, platform, scope);
    let mut removed = Vec::new();
    let mut removed_au = false;
    for fmt in &formats {
        let dir = format_dir(platform, scope, fmt)?;
        if fmt == "au" {
            removed_au = true;
        }
        for name in PLUGIN_NAMES {
            let fname = bundle_filename(name, fmt)?;
            let target = dir.join(&fname);
            if target.exists() {
                remove_any(&target)?;
                removed.push(target.display().to_string());
            }
        }
    }
    if removed_au && !removed.is_empty() {
        refresh_macos_audio_units();
    }

    let mut state = ManagerState::load(platform);
    state.formats = formats;
    state.install_scope = scope.as_str().to_string();
    state.custom_prefix = match scope {
        InstallScope::Prefix(p) => Some(p.display().to_string()),
        _ => None,
    };
    state.installed_plugins = state.scan_installed(platform);
    if state.installed_plugins.is_empty() {
        state.installed_version = None;
    }
    state.save(platform)?;
    Ok(removed)
}

#[allow(dead_code)]
fn _keep_command_used() -> Command {
    Command::new("true")
}
