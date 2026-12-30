use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{atomic::AtomicBool, Mutex};
use std::thread;

use flate2::write::GzEncoder;
use flate2::Compression;
use tar::Builder;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use songpilot_manager::installer::{
    compute_sha256_file, download_and_verify, install_from_manifest, uninstall_plugins,
};
use songpilot_manager::manifest::{is_newer, parse_semver, parse_sha256sums, AssetEntry, ReleaseManifest};
use songpilot_manager::notify::should_notify;
use songpilot_manager::paths::{InstallScope, Platform, PLUGIN_NAMES};
use songpilot_manager::state::{
    extract_version_from_binary, extract_version_from_plist, ManagerState,
};
use songpilot_manager::ui::handle_connection;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn temp_dir(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("sp_mgr_test_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn make_tar_gz(path: &Path) {
    let f = File::create(path).unwrap();
    let enc = GzEncoder::new(f, Compression::default());
    let mut tar = Builder::new(enc);
    for name in PLUGIN_NAMES {
        let mut h = tar::Header::new_gnu();
        let data = b"fake-clap-binary";
        h.set_size(data.len() as u64);
        h.set_mode(0o755);
        h.set_cksum();
        tar.append_data(&mut h, format!("clap/{name}.clap"), &data[..]).unwrap();

        let mut h2 = tar::Header::new_gnu();
        let data2 = b"fake-vst3-binary";
        h2.set_size(data2.len() as u64);
        h2.set_mode(0o755);
        h2.set_cksum();
        tar.append_data(&mut h2, format!("vst3/{name}.vst3/Contents/x86_64-linux/{name}.so"), &data2[..]).unwrap();
    }
    tar.finish().unwrap();
}

fn make_zip_with_au(path: &Path) {
    let f = File::create(path).unwrap();
    let mut zw = ZipWriter::new(f);
    let opts = SimpleFileOptions::default().unix_permissions(0o755);
    for name in PLUGIN_NAMES {
        zw.start_file(format!("clap/{name}.clap/Contents/MacOS/{name}"), opts).unwrap();
        zw.write_all(b"clap").unwrap();
        zw.start_file(format!("vst3/{name}.vst3/Contents/MacOS/{name}"), opts).unwrap();
        zw.write_all(b"vst3").unwrap();
        zw.start_file(format!("au/{name}.component/Contents/MacOS/{name}"), opts).unwrap();
        zw.write_all(b"auv2").unwrap();
    }
    zw.finish().unwrap();
}

#[test]
fn semver_and_notification_dedup() {
    assert_eq!(parse_semver("v0.2.5"), Some((0, 2, 5)));
    assert!(is_newer("0.2.5", Some("0.2.2")));
    assert!(!is_newer("0.2.2", Some("0.2.5")));
    assert!(!is_newer("0.2.5", Some("0.2.5")));
    assert!(is_newer("0.2.5", None));

    let mut st = ManagerState::default();
    assert!(should_notify(&st, "0.2.5", false));
    st.last_notified_version = Some("0.2.5".into());
    assert!(!should_notify(&st, "0.2.5", false));
    assert!(should_notify(&st, "0.2.5", true));
    assert!(should_notify(&st, "0.2.6", false));

    let sums = parse_sha256sums(&format!("{}  songpilot-plugins-0.2.5-linux-x86_64.tar.gz\n", "a".repeat(64)));
    assert_eq!(sums.len(), 1);
}

#[test]
fn sha256_rejects_tampered_archive() {
    let dir = temp_dir("sha");
    let src = dir.join("archive.tar.gz");
    fs::write(&src, b"hello").unwrap();
    let dst = dir.join("out.tar.gz");
    let bad = AssetEntry {
        filename: "archive.tar.gz".into(),
        url: format!("file://{}", src.display()),
        sha256: "0".repeat(64),
        size_bytes: 5,
    };
    let err = download_and_verify(&bad, &dst).unwrap_err();
    assert!(err.contains("SHA-256 verification failed"));
    assert!(!dst.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn install_status_uninstall_tar_gz_and_zip_au() {
    let _g = ENV_LOCK.lock().unwrap();
    let dir = temp_dir("install");
    let cfg = dir.join("cfg");
    let prefix = dir.join("prefix");
    std::env::set_var("SONGPILOT_MANAGER_HOME", &cfg);

    // 1. tar.gz install (Linux formats)
    let tgz = dir.join("songpilot-plugins-0.2.5-linux-x86_64.tar.gz");
    make_tar_gz(&tgz);
    let sha_tgz = compute_sha256_file(&tgz).unwrap();
    let mut pa = BTreeMap::new();
    pa.insert(
        "linux-x86_64".into(),
        AssetEntry {
            filename: "songpilot-plugins-0.2.5-linux-x86_64.tar.gz".into(),
            url: format!("file://{}", tgz.display()),
            sha256: sha_tgz,
            size_bytes: 0,
        },
    );
    let manifest_tgz = ReleaseManifest {
        version: "0.2.5".into(),
        released_at: None,
        release_url: None,
        plugins: Vec::new(),
        plugin_assets: pa,
        manager_assets: BTreeMap::new(),
    };
    let scope = InstallScope::Prefix(prefix.clone());
    let rep = install_from_manifest(
        &manifest_tgz,
        Platform::Linux,
        &scope,
        &["clap".into(), "vst3".into()],
    )
    .unwrap();
    assert_eq!(rep.installed_plugins.len(), 11);
    assert!(prefix.join("clap/PassiveAggressive.clap").exists());
    assert!(prefix.join("vst3/ChannelNine.vst3").exists());
    let st = ManagerState::load(Platform::Linux);
    assert_eq!(st.installed_version.as_deref(), Some("0.2.5"));
    assert_eq!(st.scan_installed(Platform::Linux).len(), 11);
    let removed = uninstall_plugins(Platform::Linux, &scope, &["clap".into(), "vst3".into()]).unwrap();
    assert_eq!(removed.len(), 22);
    assert_eq!(ManagerState::load(Platform::Linux).installed_version, None);

    // 2. zip install with AUv2 `.component` bundles
    let zp = dir.join("songpilot-plugins-0.2.5-macos-universal.zip");
    make_zip_with_au(&zp);
    let sha_zp = compute_sha256_file(&zp).unwrap();
    let mut pa2 = BTreeMap::new();
    pa2.insert(
        "macos-universal".into(),
        AssetEntry {
            filename: "songpilot-plugins-0.2.5-macos-universal.zip".into(),
            url: format!("file://{}", zp.display()),
            sha256: sha_zp,
            size_bytes: 0,
        },
    );
    let manifest_zip = ReleaseManifest {
        version: "0.2.5".into(),
        released_at: None,
        release_url: None,
        plugins: Vec::new(),
        plugin_assets: pa2,
        manager_assets: BTreeMap::new(),
    };
    let rep2 = install_from_manifest(
        &manifest_zip,
        Platform::MacOs,
        &scope,
        &["clap".into(), "vst3".into(), "au".into()],
    )
    .unwrap();
    assert_eq!(rep2.formats, vec!["clap", "vst3", "au"]);
    assert!(prefix.join("au/PanicAttack.component/Contents/MacOS/PanicAttack").exists());
    let removed2 = uninstall_plugins(Platform::MacOs, &scope, &["clap".into(), "vst3".into(), "au".into()]).unwrap();
    assert_eq!(removed2.len(), 33);

    std::env::remove_var("SONGPILOT_MANAGER_HOME");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ui_csrf_token_enforced() {
    let _g = ENV_LOCK.lock().unwrap();
    let dir = temp_dir("ui");
    std::env::set_var("SONGPILOT_MANAGER_HOME", &dir);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let token = "deadbeef01234567deadbeef01234567".to_string();

    let send = |raw: String| -> String {
        let l = listener.try_clone().unwrap();
        let tok = token.clone();
        let quit = AtomicBool::new(false);
        let h = thread::spawn(move || {
            let (stream, _) = l.accept().unwrap();
            let _ = handle_connection(stream, &tok, Some("file:///nonexistent.json"), &quit);
        });
        // Accept runs on thread; wait briefly by retrying connect? Listener is already bound.
        let mut client = TcpStream::connect(addr).unwrap();
        client.write_all(raw.as_bytes()).unwrap();
        let mut out = String::new();
        client.read_to_string(&mut out).unwrap();
        h.join().unwrap();
        out
    };

    let status_resp = send("GET /api/status HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n".into());
    assert!(status_resp.starts_with("HTTP/1.1 200 OK"), "{status_resp}");
    assert!(status_resp.contains("\"signupUrl\":\"https://songpilot.ai/plugins#download\""), "{status_resp}");
    assert!(status_resp.contains("\"autoUpdate\":true"), "{status_resp}");

    let bad_post = send("POST /api/check-updates HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 2\r\n\r\n{}".into());
    assert!(bad_post.starts_with("HTTP/1.1 403 Forbidden"), "{bad_post}");

    let bad_signup = send("POST /api/open-signup HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 2\r\n\r\n{}".into());
    assert!(bad_signup.starts_with("HTTP/1.1 403 Forbidden"), "{bad_signup}");

    std::env::set_var("SONGPILOT_MANAGER_NO_BROWSER", "1");
    let ok_signup = send(format!(
        "POST /api/open-signup HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Manager-Token: {token}\r\nContent-Length: 2\r\n\r\n{{}}"
    ));
    std::env::remove_var("SONGPILOT_MANAGER_NO_BROWSER");
    assert!(ok_signup.starts_with("HTTP/1.1 200 OK"), "{ok_signup}");
    assert!(ok_signup.contains("\"url\":\"https://songpilot.ai/plugins#download\""), "{ok_signup}");

    let ok_post = send(format!(
        "POST /api/check-updates HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Manager-Token: {token}\r\nContent-Length: 2\r\n\r\n{{}}"
    ));
    assert!(ok_post.starts_with("HTTP/1.1 200 OK"), "{ok_post}");

    std::env::remove_var("SONGPILOT_MANAGER_HOME");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn detects_stale_plugin_version_from_binary_and_plist() {
    let v020 = b"prefixhttps://songpilot.aiUltra-fast VCA/opto dynamics compressor with switchable harmonic color0.2.0\0tail";
    let v031 = b"prefixhttps://songpilot.aiUltra-fast VCA/opto dynamics compressor with switchable harmonic color0.3.1Main In";
    assert_eq!(extract_version_from_binary(v020).as_deref(), Some("0.2.0"));
    assert_eq!(extract_version_from_binary(v031).as_deref(), Some("0.3.1"));
    assert_eq!(extract_version_from_binary(b"no marker 0.3.1"), None);
    assert_eq!(extract_version_from_binary(b"https://songpilot.ai no version here"), None);

    let plist = "<dict><key>CFBundleShortVersionString</key><string>0.2.0</string></dict>";
    assert_eq!(extract_version_from_plist(plist).as_deref(), Some("0.2.0"));

    let _g = ENV_LOCK.lock().unwrap();
    let dir = temp_dir("detect_ver");
    let cfg = dir.join("cfg");
    let prefix = dir.join("prefix");
    let clap_dir = prefix.join("clap");
    fs::create_dir_all(&clap_dir).unwrap();
    fs::write(clap_dir.join("PanicAttack.clap"), v020).unwrap();
    fs::write(clap_dir.join("RedTape.clap"), v031).unwrap();

    std::env::set_var("SONGPILOT_MANAGER_HOME", &cfg);
    let state = ManagerState {
        installed_version: None,
        formats: vec!["clap".into()],
        install_scope: "prefix".into(),
        custom_prefix: Some(prefix.display().to_string()),
        ..ManagerState::default()
    };
    state.save(Platform::Linux).unwrap();

    assert_eq!(state.detect_installed_version(Platform::Linux).as_deref(), Some("0.2.0"));
    assert_eq!(state.effective_installed_version(Platform::Linux).as_deref(), Some("0.2.0"));
    assert!(is_newer("0.3.1", state.effective_installed_version(Platform::Linux).as_deref()));

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let token = "deadbeef01234567deadbeef01234567".to_string();
    let quit = AtomicBool::new(false);
    let h = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let _ = handle_connection(stream, &token, Some("file:///nonexistent.json"), &quit);
    });
    let mut client = TcpStream::connect(addr).unwrap();
    client.write_all(b"GET /api/status HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let mut resp = String::new();
    client.read_to_string(&mut resp).unwrap();
    h.join().unwrap();
    assert!(resp.contains("\"installedVersion\":\"0.2.0\""), "{resp}");
    assert!(resp.contains("\"autoUpdate\":true"), "{resp}");

    std::env::remove_var("SONGPILOT_MANAGER_HOME");
    let _ = fs::remove_dir_all(&dir);
}
