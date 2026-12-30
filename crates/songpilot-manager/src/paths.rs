use std::path::{Path, PathBuf};

/// Canonical bundle stems for all 11 SongPilot audio plugins.
pub const PLUGIN_NAMES: &[&str] = &[
    "PassiveAggressive",
    "PanicAttack",
    "Uncultured",
    "RedTape",
    "DeadWeight",
    "HeavyCream",
    "GlueFactory",
    "ShortFuse",
    "LowBlow",
    "BlueCollar",
    "ChannelNine",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::MacOs => "macos",
            Self::Windows => "windows",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Linux => "Linux / Omarchy",
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
        }
    }

    pub fn signup_platform_id(self) -> &'static str {
        match self {
            Self::Linux => {
                if Path::new("/etc/omarchy-release").exists()
                    || std::env::var_os("OMARCHY_PATH").is_some()
                {
                    "omarchy"
                } else {
                    "linux"
                }
            }
            Self::MacOs => "macos",
            Self::Windows => "windows",
        }
    }

    pub fn default_formats(self) -> Vec<String> {
        match self {
            Self::MacOs => vec!["clap".into(), "vst3".into(), "au".into()],
            Self::Linux | Self::Windows => vec!["clap".into(), "vst3".into()],
        }
    }

    pub fn supported_formats(self) -> &'static [&'static str] {
        match self {
            Self::MacOs => &["clap", "vst3", "au"],
            Self::Linux | Self::Windows => &["clap", "vst3"],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallScope {
    User,
    System,
    Prefix(PathBuf),
}

impl InstallScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::System => "system",
            Self::Prefix(_) => "prefix",
        }
    }

    pub fn from_parts(scope: &str, custom_prefix: Option<&str>) -> Self {
        match scope {
            "system" => Self::System,
            "prefix" => {
                if let Some(p) = custom_prefix {
                    if !p.trim().is_empty() {
                        return Self::Prefix(PathBuf::from(p));
                    }
                }
                Self::User
            }
            _ => Self::User,
        }
    }
}

pub fn home_dir() -> PathBuf {
    if let Some(override_home) = std::env::var_os("SONGPILOT_MANAGER_HOME") {
        return PathBuf::from(override_home);
    }
    if cfg!(target_os = "windows") {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn config_dir(platform: Platform) -> PathBuf {
    if let Some(override_home) = std::env::var_os("SONGPILOT_MANAGER_HOME") {
        return PathBuf::from(override_home);
    }
    match platform {
        Platform::Linux => std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".config"))
            .join("songpilot-audio-manager"),
        Platform::MacOs => home_dir()
            .join("Library")
            .join("Application Support")
            .join("SongPilot Audio Manager"),
        Platform::Windows => std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("AppData").join("Roaming"))
            .join("SongPilot Audio Manager"),
    }
}

pub fn state_file_path(platform: Platform) -> PathBuf {
    config_dir(platform).join("state.json")
}

pub fn format_dir(platform: Platform, scope: &InstallScope, format: &str) -> Result<PathBuf, String> {
    if let InstallScope::Prefix(prefix) = scope {
        return match format {
            "clap" => Ok(prefix.join("clap")),
            "vst3" => Ok(prefix.join("vst3")),
            "au" => Ok(prefix.join("au")),
            other => Err(format!("Unsupported plugin format: {other}")),
        };
    }

    match (platform, scope, format) {
        (Platform::Linux, InstallScope::User, "clap") => Ok(home_dir().join(".clap")),
        (Platform::Linux, InstallScope::User, "vst3") => Ok(home_dir().join(".vst3")),
        (Platform::Linux, InstallScope::System, "clap") => Ok(PathBuf::from("/usr/lib/clap")),
        (Platform::Linux, InstallScope::System, "vst3") => Ok(PathBuf::from("/usr/lib/vst3")),

        (Platform::MacOs, InstallScope::User, "clap") => {
            Ok(home_dir().join("Library/Audio/Plug-Ins/CLAP"))
        }
        (Platform::MacOs, InstallScope::User, "vst3") => {
            Ok(home_dir().join("Library/Audio/Plug-Ins/VST3"))
        }
        (Platform::MacOs, InstallScope::User, "au") => {
            Ok(home_dir().join("Library/Audio/Plug-Ins/Components"))
        }
        (Platform::MacOs, InstallScope::System, "clap") => {
            Ok(PathBuf::from("/Library/Audio/Plug-Ins/CLAP"))
        }
        (Platform::MacOs, InstallScope::System, "vst3") => {
            Ok(PathBuf::from("/Library/Audio/Plug-Ins/VST3"))
        }
        (Platform::MacOs, InstallScope::System, "au") => {
            Ok(PathBuf::from("/Library/Audio/Plug-Ins/Components"))
        }

        (Platform::Windows, InstallScope::User, "clap") => Ok(local_app_data()
            .join("Programs")
            .join("Common")
            .join("CLAP")),
        (Platform::Windows, InstallScope::User, "vst3") => Ok(local_app_data()
            .join("Programs")
            .join("Common")
            .join("VST3")),
        (Platform::Windows, InstallScope::System, "clap") => {
            Ok(PathBuf::from(r"C:\Program Files\Common Files\CLAP"))
        }
        (Platform::Windows, InstallScope::System, "vst3") => {
            Ok(PathBuf::from(r"C:\Program Files\Common Files\VST3"))
        }

        (_, _, other) => Err(format!("Unsupported format '{other}' for {}", platform.label())),
    }
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join("AppData").join("Local"))
}

pub fn bundle_filename(name: &str, format: &str) -> Result<String, String> {
    match format {
        "clap" => Ok(format!("{name}.clap")),
        "vst3" => Ok(format!("{name}.vst3")),
        "au" => Ok(format!("{name}.component")),
        other => Err(format!("Unsupported plugin format: {other}")),
    }
}

pub fn archive_subdir(format: &str) -> Result<&'static str, String> {
    match format {
        "clap" => Ok("clap"),
        "vst3" => Ok("vst3"),
        "au" => Ok("au"),
        other => Err(format!("Unsupported plugin format: {other}")),
    }
}

pub fn normalize_formats(input: &[String], platform: Platform, scope: &InstallScope) -> Vec<String> {
    let mut out = Vec::new();
    for raw in input {
        let f = raw.trim().to_ascii_lowercase();
        let f = match f.as_str() {
            "auv2" | "component" | "components" => "au",
            other => other,
        };
        let allowed = matches!(scope, InstallScope::Prefix(_))
            || platform.supported_formats().contains(&f);
        if allowed && matches!(f, "clap" | "vst3" | "au") && !out.iter().any(|x: &String| x == f) {
            out.push(f.to_string());
        }
    }
    if out.is_empty() {
        platform.default_formats()
    } else {
        out
    }
}
