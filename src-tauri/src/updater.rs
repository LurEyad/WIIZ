//! Wiiz Self-Updater & Online Mod Catalog Updater
//!
//! Fetches `catalog.json` from the public GitHub Releases repository (`DEFAULT_RELEASES_REPO`),
//! detects newer `Wiiz.exe` launcher releases and per-mod updates, verifies every download via
//! SHA-256, supports atomic Windows self-replacement for `Wiiz.exe`, and caches verified remote
//! mod packages into `%APPDATA%\Wiiz\remote_packages\<mod_id>\`.

use crate::installer::ProgressEvent;
use crate::packages::{
    get_embedded_package, remote_package_dir, sha256_bytes, sha256_file, ManifestFile,
    PackageManifest,
};
use crate::port::PortInfo;
use crate::{installer, localization, vise};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter};

/// Public GitHub repository dedicated strictly to Releases (`Wiiz.exe`, `catalog.json`, `<mod>.zip`).
/// Automatically updated by `scripts/prepare-release.ps1 -Repo "USER/wiiz-releases"`.
pub const DEFAULT_RELEASES_REPO: &str = "lureyad/WIIZ";

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteLauncherEntry {
    pub version: String,
    pub exe_url: String,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub notes_ar: Option<String>,
    #[serde(default)]
    pub notes_en: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteModEntry {
    pub version: String,
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteCatalog {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub published_at: Option<String>,
    pub launcher: Option<RemoteLauncherEntry>,
    #[serde(default)]
    pub mods: HashMap<String, RemoteModEntry>,
}

fn default_schema() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteModUpdateInfo {
    pub mod_id: String,
    pub installed_version: Option<String>,
    pub latest_version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdatesReport {
    pub online: bool,
    pub releases_repo: String,
    pub launcher_current_version: String,
    pub launcher_latest_version: Option<String>,
    pub has_launcher_update: bool,
    pub launcher_download_url: Option<String>,
    pub launcher_sha256: Option<String>,
    pub launcher_size: Option<u64>,
    pub launcher_notes_ar: Option<String>,
    pub launcher_notes_en: Option<String>,
    pub mod_updates: HashMap<String, RemoteModUpdateInfo>,
    pub checked_at: String,
}

pub fn active_releases_repo() -> String {
    if let Ok(v) = std::env::var("WIIZ_RELEASES_REPO") {
        let trimmed = v.trim();
        if !trimmed.is_empty() && trimmed.contains('/') {
            return trimmed.to_string();
        }
    }
    DEFAULT_RELEASES_REPO.to_string()
}

fn catalog_url(repo: &str) -> String {
    format!("https://github.com/{repo}/releases/latest/download/catalog.json")
}

/// Parses version strings like `0.14.5-alpha.1`, `1.7.1-ar.11`, `0.9.0-ar.6`, `0.2.0`
/// into a comparable numeric tuple `(major, minor, patch, rev)`.
fn parse_version_tuple(v: &str) -> (u64, u64, u64, u64) {
    let cleaned = v.trim().trim_start_matches(['v', 'V']);
    let (core, suffix) = match cleaned.split_once('-') {
        Some((c, s)) => (c, Some(s)),
        None => (cleaned, None),
    };
    let mut nums = core
        .split('.')
        .map(|part| part.chars().take_while(|c| c.is_ascii_digit()).collect::<String>())
        .map(|s| s.parse::<u64>().unwrap_or(0));
    let major = nums.next().unwrap_or(0);
    let minor = nums.next().unwrap_or(0);
    let patch = nums.next().unwrap_or(0);

    // Extract trailing numeric revision in prerelease/ar tag (e.g. "ar.11" -> 11, "alpha.2" -> 2, "b9-ar.1" -> 9001)
    let rev = suffix
        .map(|s| {
            let mut acc = 0u64;
            for tok in s.split(['.', '-', '_']) {
                let digits: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(n) = digits.parse::<u64>() {
                    acc = acc.saturating_mul(1000).saturating_add(n);
                }
            }
            acc
        })
        .unwrap_or(0);

    (major, minor, patch, rev)
}

/// Returns true when `remote` is strictly newer than `current`.
pub fn is_version_newer(remote: &str, current: &str) -> bool {
    if remote.trim().eq_ignore_ascii_case(current.trim()) {
        return false;
    }
    let r = parse_version_tuple(remote);
    let c = parse_version_tuple(current);
    r > c
}

fn curl_download_to_file(url: &str, dest: &Path, timeout_secs: u32) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create folder: {e}"))?;
    }
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-fsSL",
        "--connect-timeout",
        "10",
        "--max-time",
        &timeout_secs.to_string(),
        "-H",
        "User-Agent: Wiiz-Launcher",
        "-o",
    ])
    .arg(dest)
    .arg(url);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Failed to launch downloader: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let _ = fs::remove_file(dest);
        return Err(format!("Download failed: {}", stderr.trim()));
    }
    Ok(())
}

fn fetch_remote_catalog(repo: &str) -> Result<RemoteCatalog, String> {
    let url = catalog_url(repo);
    let tmp = std::env::temp_dir().join(format!("wiiz_catalog_{}.json", std::process::id()));
    curl_download_to_file(&url, &tmp, 15)?;
    let raw = fs::read_to_string(&tmp).map_err(|e| format!("Failed to read catalog: {e}"))?;
    let _ = fs::remove_file(&tmp);
    serde_json::from_str::<RemoteCatalog>(raw.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Invalid catalog.json: {e}"))
}

fn current_installed_version(port: Option<&PortInfo>, mod_id: &str) -> Option<String> {
    let p = port?;
    if mod_id == localization::LOC_MOD_ID {
        return localization::inspect_localization(p)
            .ok()
            .filter(|r| r.status == "installed" || r.status == "update_available")
            .and_then(|r| r.installed_version);
    }
    if vise::VISE_GAMEPLAY_MOD_IDS.contains(&mod_id) {
        return vise::inspect_vise_mod_status(p, mod_id)
            .ok()
            .filter(|r| r.status == "installed" || r.status == "update_available")
            .and_then(|r| r.installed_version);
    }
    installer::inspect_status(p, mod_id)
        .ok()
        .filter(|r| r.status == "installed" || r.status == "update_available")
        .and_then(|r| r.installed_version)
}

/// Checks `catalog.json` on GitHub Releases for both Launcher self-updates and per-mod updates.
/// Gracefully returns `online: false` if offline or if no release has been published yet.
pub fn check_app_updates(port: Option<&PortInfo>) -> AppUpdatesReport {
    let repo = active_releases_repo();
    let current_ver = env!("CARGO_PKG_VERSION").to_string();
    let checked_at = chrono_lite_utc();

    let Ok(cat) = fetch_remote_catalog(&repo) else {
        return AppUpdatesReport {
            online: false,
            releases_repo: repo,
            launcher_current_version: current_ver,
            launcher_latest_version: None,
            has_launcher_update: false,
            launcher_download_url: None,
            launcher_sha256: None,
            launcher_size: None,
            launcher_notes_ar: None,
            launcher_notes_en: None,
            mod_updates: HashMap::new(),
            checked_at,
        };
    };

    let (has_launcher_update, latest_ver, dl_url, sha, sz, notes_ar, notes_en) =
        if let Some(ref l) = cat.launcher {
            let newer = is_version_newer(&l.version, &current_ver)
                && !l.exe_url.is_empty()
                && l.sha256.len() == 64;
            (
                newer,
                Some(l.version.clone()),
                Some(l.exe_url.clone()),
                Some(l.sha256.clone()),
                Some(l.size),
                l.notes_ar.clone(),
                l.notes_en.clone(),
            )
        } else {
            (false, None, None, None, None, None, None)
        };

    let mut mod_updates = HashMap::new();
    for (mod_id, entry) in &cat.mods {
        if entry.url.is_empty() || entry.sha256.len() != 64 {
            continue;
        }
        // Only advertise a remote update if newer than the installed version (or bundled version if uninstalled)
        let installed = current_installed_version(port, mod_id);
        let bundled = get_embedded_package(mod_id).ok().map(|p| p.manifest.version);
        let baseline = installed.as_deref().or(bundled.as_deref());
        let is_newer = baseline
            .map(|cur| is_version_newer(&entry.version, cur))
            .unwrap_or(false);

        if is_newer {
            mod_updates.insert(
                mod_id.clone(),
                RemoteModUpdateInfo {
                    mod_id: mod_id.clone(),
                    installed_version: installed,
                    latest_version: entry.version.clone(),
                    url: entry.url.clone(),
                    sha256: entry.sha256.clone(),
                    size: entry.size,
                },
            );
        }
    }

    AppUpdatesReport {
        online: true,
        releases_repo: repo,
        launcher_current_version: current_ver,
        launcher_latest_version: latest_ver,
        has_launcher_update,
        launcher_download_url: dl_url,
        launcher_sha256: sha,
        launcher_size: sz,
        launcher_notes_ar: notes_ar,
        launcher_notes_en: notes_en,
        mod_updates,
        checked_at,
    }
}

/// Builds a verified `PackageManifest` from a downloaded ZIP archive.
pub fn build_manifest_from_zip(
    mod_id: &str,
    version: &str,
    zip_bytes: &[u8],
) -> Result<PackageManifest, String> {
    let payload_sha256 = sha256_bytes(zip_bytes);
    let payload_size = zip_bytes.len() as u64;
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| format!("Downloaded archive is not a valid ZIP: {e}"))?;

    let mut files = Vec::new();
    let mut installed_size = 0u64;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("ZIP read error: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().replace('\\', "/");
        if name.contains("..") || name.starts_with('/') {
            return Err(format!("Unsafe archive path rejected: {name}"));
        }
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed reading {name}: {e}"))?;
        let sz = buf.len() as u64;
        installed_size += sz;
        files.push(ManifestFile {
            archive_path: name,
            size: sz,
            sha256: sha256_bytes(&buf),
        });
    }

    Ok(PackageManifest {
        id: mod_id.to_string(),
        version: version.to_string(),
        payload_sha256,
        payload_size,
        installed_size,
        file_count: files.len(),
        string_count: None,
        dialogue_count: None,
        files,
    })
}

/// Downloads a single remote mod update from `catalog.json`, verifies SHA-256, caches it in
/// `%APPDATA%\Wiiz\remote_packages\<mod_id>\`, and installs/updates it cleanly while preserving user settings!
pub fn apply_remote_mod_update(
    app: &AppHandle,
    port: &PortInfo,
    mod_id: &str,
) -> Result<String, String> {
    let repo = active_releases_repo();
    let cat = fetch_remote_catalog(&repo)?;
    let entry = cat
        .mods
        .get(mod_id)
        .ok_or_else(|| format!("Mod '{mod_id}' not found in remote catalog"))?;

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: mod_id.to_string(),
            percent: 10,
            current: 1,
            total: 4,
        },
    );

    let pkg_dir = remote_package_dir(mod_id)?;
    fs::create_dir_all(&pkg_dir).map_err(|e| format!("Failed creating cache dir: {e}"))?;
    let tmp_zip = pkg_dir.join("payload.zip.tmp");
    curl_download_to_file(&entry.url, &tmp_zip, 300)?;

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: mod_id.to_string(),
            percent: 55,
            current: 2,
            total: 4,
        },
    );

    let actual_sha = sha256_file(&tmp_zip)?;
    if !actual_sha.eq_ignore_ascii_case(&entry.sha256) {
        let _ = fs::remove_file(&tmp_zip);
        return Err(format!(
            "SHA-256 verification failed for {mod_id} (expected {}, got {actual_sha})",
            entry.sha256
        ));
    }

    let zip_bytes = fs::read(&tmp_zip).map_err(|e| format!("Failed reading downloaded zip: {e}"))?;

    // Special path for Arabic Localization: preserves user's 8-section config & chosen font 100%!
    if mod_id == localization::LOC_MOD_ID {
        let existing_cfg = localization::inspect_localization(port)
            .ok()
            .map(|r| r.config)
            .unwrap_or_default();
        let _ = fs::remove_file(&tmp_zip);
        localization::install_localization_core(
            Some(app),
            port,
            &existing_cfg,
            Some((&zip_bytes, &entry.version)),
            None,
        )?;
        return Ok(entry.version.clone());
    }

    // Build verified manifest and atomically commit remote package override
    let manifest = build_manifest_from_zip(mod_id, &entry.version, &zip_bytes)?;
    let final_zip = pkg_dir.join("payload.zip");
    let man_tmp = pkg_dir.join("manifest.json.tmp");
    let final_man = pkg_dir.join("manifest.json");
    let man_json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed serializing manifest: {e}"))?;
    fs::write(&man_tmp, man_json).map_err(|e| format!("Failed writing manifest: {e}"))?;
    fs::rename(&tmp_zip, &final_zip).map_err(|e| format!("Failed committing payload.zip: {e}"))?;
    fs::rename(&man_tmp, &final_man).map_err(|e| format!("Failed committing manifest.json: {e}"))?;

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: mod_id.to_string(),
            percent: 75,
            current: 3,
            total: 4,
        },
    );

    // Install using our normal safe installer (automatically picks up the newly cached remote package!)
    if vise::is_vise_mod(mod_id) {
        vise::install_vise_mod(Some(app), port, mod_id)?;
    } else {
        installer::install_mod(app, port, mod_id)?;
    }

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: mod_id.to_string(),
            percent: 100,
            current: 4,
            total: 4,
        },
    );

    Ok(entry.version.clone())
}

/// Downloads the latest `Wiiz.exe` from GitHub Releases, verifies SHA-256, spawns an atomic
/// Windows swap script, and exits the current process so the new version launches automatically.
pub fn apply_launcher_update(app: &AppHandle) -> Result<(), String> {
    let repo = active_releases_repo();
    let cat = fetch_remote_catalog(&repo)?;
    let entry = cat
        .launcher
        .ok_or_else(|| "No launcher entry in remote catalog.json".to_string())?;

    let current_ver = env!("CARGO_PKG_VERSION");
    if !is_version_newer(&entry.version, current_ver) {
        return Err("Wiiz is already up to date.".to_string());
    }

    let cur_exe: PathBuf =
        std::env::current_exe().map_err(|e| format!("Failed locating Wiiz.exe: {e}"))?;
    let exe_dir = cur_exe
        .parent()
        .ok_or_else(|| "Invalid executable directory".to_string())?;
    let new_exe = exe_dir.join("Wiiz.exe.new");

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: "__launcher__".to_string(),
            percent: 15,
            current: 1,
            total: 3,
        },
    );

    curl_download_to_file(&entry.exe_url, &new_exe, 300)?;

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: "__launcher__".to_string(),
            percent: 80,
            current: 2,
            total: 3,
        },
    );

    let actual_sha = sha256_file(&new_exe)?;
    if !actual_sha.eq_ignore_ascii_case(&entry.sha256) {
        let _ = fs::remove_file(&new_exe);
        return Err(format!(
            "SHA-256 mismatch for Wiiz.exe update (expected {}, got {actual_sha})",
            entry.sha256
        ));
    }

    let _ = app.emit(
        "wiiz://progress",
        ProgressEvent {
            mod_id: "__launcher__".to_string(),
            percent: 100,
            current: 3,
            total: 3,
        },
    );

    let bak_exe = exe_dir.join("Wiiz.exe.bak");
    let script_path = std::env::temp_dir().join(format!("wiiz_update_{}.cmd", std::process::id()));
    let cur_s = cur_exe.to_string_lossy();
    let new_s = new_exe.to_string_lossy();
    let bak_s = bak_exe.to_string_lossy();

    let cmd_body = format!(
        "@echo off\r\n\
         set \"CUR={cur_s}\"\r\n\
         set \"NEW={new_s}\"\r\n\
         set \"BAK={bak_s}\"\r\n\
         set /a TRIES=0\r\n\
         :waitloop\r\n\
         ping -n 2 127.0.0.1 >nul\r\n\
         if exist \"%BAK%\" del /f /q \"%BAK%\" >nul 2>&1\r\n\
         move /y \"%CUR%\" \"%BAK%\" >nul 2>&1\r\n\
         if errorlevel 1 (\r\n\
           set /a TRIES+=1\r\n\
           if %TRIES% LSS 15 goto waitloop\r\n\
           exit /b 1\r\n\
         )\r\n\
         move /y \"%NEW%\" \"%CUR%\" >nul 2>&1\r\n\
         if errorlevel 1 (\r\n\
           move /y \"%BAK%\" \"%CUR%\" >nul 2>&1\r\n\
           exit /b 1\r\n\
         )\r\n\
         start \"\" \"%CUR%\"\r\n\
         ping -n 2 127.0.0.1 >nul\r\n\
         del /f /q \"%BAK%\" >nul 2>&1\r\n\
         del /f /q \"%~f0\" >nul 2>&1\r\n"
    );
    fs::write(&script_path, cmd_body).map_err(|e| format!("Failed writing update helper: {e}"))?;

    let mut spawn = Command::new("cmd.exe");
    spawn.args(["/C"]).arg(&script_path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        spawn.creation_flags(CREATE_NO_WINDOW);
    }
    spawn
        .spawn()
        .map_err(|e| format!("Failed starting update helper: {e}"))?;

    app.exit(0);
    Ok(())
}

fn chrono_lite_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    secs.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn compares_launcher_and_mod_versions_accurately() {
        assert!(is_version_newer("0.2.0", "0.1.0"));
        assert!(is_version_newer("v0.1.1", "0.1.0"));
        assert!(!is_version_newer("0.1.0", "0.1.0"));
        assert!(!is_version_newer("0.0.9", "0.1.0"));

        assert!(is_version_newer("0.14.6-alpha.1", "0.14.5-alpha.1"));
        assert!(is_version_newer("0.14.5-alpha.2", "0.14.5-alpha.1"));
        assert!(is_version_newer("1.7.1-ar.12", "1.7.1-ar.11"));
        assert!(is_version_newer("0.9.0-ar.7", "0.9.0-ar.6"));
        assert!(is_version_newer("0.42.1-ar.1", "0.42.0-ar.1"));
        assert!(!is_version_newer("1.7.1-ar.11", "1.7.1-ar.11"));
        assert!(!is_version_newer("1.7.1-ar.10", "1.7.1-ar.11"));
    }

    #[test]
    fn builds_manifest_with_sha256_from_remote_zip() {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default();
            z.start_file("scripts/test.luau", opts).unwrap();
            z.write_all(b"print('wiiz')").unwrap();
            z.finish().unwrap();
        }
        let bytes = cursor.into_inner();
        let man = build_manifest_from_zip("wiiz-hustling", "1.7.2-ar.1", &bytes).unwrap();
        assert_eq!(man.id, "wiiz-hustling");
        assert_eq!(man.version, "1.7.2-ar.1");
        assert_eq!(man.file_count, 1);
        assert_eq!(man.files[0].archive_path, "scripts/test.luau");
        assert_eq!(man.files[0].sha256, sha256_bytes(b"print('wiiz')"));
    }

    #[test]
    fn parses_remote_catalog_json_cleanly() {
        let raw = r#"{
            "schemaVersion": 1,
            "publishedAt": "2026-12-22T20:50:00Z",
            "launcher": {
                "version": "0.2.0",
                "exeUrl": "https://github.com/user/wiiz-releases/releases/download/v0.2.0/Wiiz.exe",
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "size": 123456,
                "notesAr": "تحديث جديد",
                "notesEn": "New update"
            },
            "mods": {
                "wiiz-hustling": {
                    "version": "1.7.2-ar.1",
                    "url": "https://github.com/user/wiiz-releases/releases/download/v0.2.0/wiiz-hustling.zip",
                    "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                    "size": 1900000
                }
            }
        }"#;
        let cat: RemoteCatalog = serde_json::from_str(raw).unwrap();
        assert_eq!(cat.launcher.unwrap().version, "0.2.0");
        assert_eq!(cat.mods["wiiz-hustling"].version, "1.7.2-ar.1");
    }
}
