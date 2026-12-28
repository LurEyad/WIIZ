use crate::customize;
use crate::packages::{get_embedded_package, sha256_bytes, sha256_file, ManifestFile, PackageManifest};
use crate::port::{PortInfo, PortKind};
use crate::settings::{backups_dir, installs_dir, port_backups_dir};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallRecord {
    pub mod_id: String,
    pub version: String,
    pub port_root: String,
    pub mods_dir: String,
    pub owned_files: Vec<OwnedFile>,
    /// Exact original files that existed on disk before Wiiz first installed this mod.
    /// Map of `target_path -> backup_path` inside `%APPDATA%\Wiiz\backups\<mod_id>\`.
    pub backups: HashMap<String, String>,
    /// If Wiiz created `settings.ini` on first install (because none existed), track it
    /// so uninstall cleans up completely without leaving a stray folder.
    #[serde(default)]
    pub created_config_path: Option<String>,
    /// If Wiiz created `darner-settings.txt` from scratch on darner, track it for clean uninstall.
    #[serde(default)]
    pub created_darner_settings: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedFile {
    pub archive_path: String,
    pub target_path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModStatusReport {
    pub mod_id: String,
    pub status: String, // "not_installed" | "installed" | "update_available" | "broken"
    pub installed_version: Option<String>,
    pub managed_by_wiiz: bool,
    pub file_count: usize,
    pub present_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyReport {
    pub mod_id: String,
    pub total: usize,
    pub ok: usize,
    pub missing: usize,
    pub modified: usize,
    pub intact: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub mod_id: String,
    pub percent: u8,
    pub current: usize,
    pub total: usize,
}

fn record_path_for(port: &PortInfo, mod_id: &str) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{}__{mod_id}.json", port.port_key)))
}

fn legacy_record_path(mod_id: &str) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{mod_id}.json")))
}

pub fn load_record_for(port: &PortInfo, mod_id: &str) -> Option<InstallRecord> {
    if let Ok(path) = record_path_for(port, mod_id) {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(rec) = serde_json::from_str::<InstallRecord>(&raw) {
                return Some(rec);
            }
        }
    }
    if let Ok(path) = legacy_record_path(mod_id) {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(rec) = serde_json::from_str::<InstallRecord>(&raw) {
                if record_matches_port(&rec, port) {
                    return Some(rec);
                }
            }
        }
    }
    None
}

/// Scans EVERY other active mod manifest in `%APPDATA%\Wiiz\installs` for this port and returns
/// all file paths (lowercased) owned or modified by other mods — so uninstall NEVER removes a shared file.
pub fn other_mods_protected_paths(port: &PortInfo, exclude_mod_id: &str) -> HashSet<String> {
    let mut protected = HashSet::new();
    let Ok(dir) = installs_dir() else {
        return protected;
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return protected;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let mod_id = val.get("modId").and_then(|v| v.as_str()).unwrap_or("");
        if mod_id == exclude_mod_id || mod_id == "_port_config" || mod_id.is_empty() {
            continue;
        }
        let rec_root = val.get("portRoot").and_then(|v| v.as_str()).unwrap_or("");
        let rec_mods = val.get("modsDir").and_then(|v| v.as_str()).unwrap_or("");
        let same_port = rec_root.eq_ignore_ascii_case(&port.root_path)
            || (!rec_mods.is_empty() && rec_mods.eq_ignore_ascii_case(&port.mods_dir));
        if !same_port {
            continue;
        }
        if let Some(arr) = val.get("ownedFiles").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(tp) = item.get("targetPath").and_then(|v| v.as_str()) {
                    protected.insert(tp.to_ascii_lowercase());
                }
            }
        }
        if let Some(arr) = val.get("modifiedFiles").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(tp) = item.get("targetPath").and_then(|v| v.as_str()) {
                    protected.insert(tp.to_ascii_lowercase());
                }
            }
        }
        if let Some(arr) = val.get("sharedFiles").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(tp) = item.as_str() {
                    protected.insert(tp.to_ascii_lowercase());
                }
            }
        }
    }
    protected
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PortConfigRecord {
    mod_id: String,
    port_root: String,
    mods_dir: String,
    #[serde(default)]
    backups: HashMap<String, String>,
    #[serde(default)]
    created_darner_settings: Option<String>,
}

fn port_config_record_path(port: &PortInfo) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{}___port_config.json", port.port_key)))
}

fn load_port_config_record(port: &PortInfo) -> Option<PortConfigRecord> {
    let path = port_config_record_path(port).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_port_config_record(port: &PortInfo, rec: &PortConfigRecord) -> Result<(), String> {
    let path = port_config_record_path(port)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(rec)
        .map_err(|e| format!("Failed to serialize port config record: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write port config record: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save port config record: {e}"))?;
    Ok(())
}

/// Returns true if ANY other Wiiz-managed mod is currently installed on `port`.
pub(crate) fn any_other_mod_installed_on_port(port: &PortInfo, exclude_mod_ids: &[&str]) -> bool {
    let Ok(dir) = installs_dir() else {
        return false;
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let mod_id = val.get("modId").and_then(|v| v.as_str()).unwrap_or("");
        if mod_id.is_empty()
            || mod_id == "_port_config"
            || exclude_mod_ids.iter().any(|&ex| ex == mod_id)
        {
            continue;
        }
        let rec_root = val.get("portRoot").and_then(|v| v.as_str()).unwrap_or("");
        let rec_mods = val.get("modsDir").and_then(|v| v.as_str()).unwrap_or("");
        let same_port = rec_root.eq_ignore_ascii_case(&port.root_path)
            || (!rec_mods.is_empty() && rec_mods.eq_ignore_ascii_case(&port.mods_dir));
        if same_port {
            return true;
        }
    }
    false
}

/// Centralized, port-level launcher/config enablement (`DARNER_MODS=1` and `LARP_NO_MODS=0`).
/// Backs up original files ONCE per port so installing 2+ mods never clobbers the original backup
/// and removing a single mod never disables mods for remaining Wiiz mods.
pub(crate) fn ensure_port_mods_enabled(port: &PortInfo) -> Result<(), String> {
    let backup_root = port_backups_dir(&port.port_key, "_port_config")?;
    let mut rec = load_port_config_record(port).unwrap_or_else(|| PortConfigRecord {
        mod_id: "_port_config".to_string(),
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        backups: HashMap::new(),
        created_darner_settings: None,
    });

    if port.kind == PortKind::Darner {
        if let Some(ref home) = port.darner_home {
            enable_darner_mods(
                Path::new(home),
                &backup_root,
                &mut rec.backups,
                &mut rec.created_darner_settings,
            )?;
        }
    }

    if matches!(
        port.kind,
        PortKind::Tequila | PortKind::Vodka | PortKind::Whiskey | PortKind::Larp | PortKind::Custom
    ) {
        enable_larp_cmd_mods(Path::new(&port.root_path), &backup_root, &mut rec.backups)?;
    }

    if !rec.backups.is_empty() || rec.created_darner_settings.is_some() {
        save_port_config_record(port, &rec)?;
    }
    Ok(())
}

/// Adopts a legacy per-mod `darner-settings.txt` or `.cmd` backup into `_port_config` when
/// another mod is still installed, ensuring clean restoration once the last mod is removed.
fn adopt_legacy_port_config_backup(
    port: &PortInfo,
    target_str: &str,
    backup_str: &str,
    created_ds: Option<&str>,
) {
    let Ok(backup_root) = port_backups_dir(&port.port_key, "_port_config") else {
        return;
    };
    let mut rec = load_port_config_record(port).unwrap_or_else(|| PortConfigRecord {
        mod_id: "_port_config".to_string(),
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        backups: HashMap::new(),
        created_darner_settings: None,
    });
    if !target_str.is_empty() && !rec.backups.contains_key(target_str) {
        let src = Path::new(backup_str);
        if src.is_file() {
            let fname = src
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("config.bak");
            let dst = backup_root.join(fname);
            if fs::create_dir_all(&backup_root).is_ok() && fs::copy(src, &dst).is_ok() {
                rec.backups
                    .insert(target_str.to_string(), dst.to_string_lossy().to_string());
            }
        }
    }
    if rec.created_darner_settings.is_none() {
        if let Some(ds) = created_ds {
            rec.created_darner_settings = Some(ds.to_string());
        }
    }
    if !rec.backups.is_empty() || rec.created_darner_settings.is_some() {
        let _ = save_port_config_record(port, &rec);
    }
}

fn is_port_launch_config_path(path_str: &str) -> bool {
    let lc = path_str.to_ascii_lowercase();
    lc.ends_with("\\darner-settings.txt")
        || lc.ends_with("/darner-settings.txt")
        || lc.ends_with(".cmd")
        || lc.ends_with(".bat")
}

/// Restores `darner-settings.txt` and `Play-*.cmd` backups (or deletes Wiiz-created
/// `darner-settings.txt`) ONLY when NO other Wiiz mod remains installed on `port`.
pub(crate) fn maybe_restore_port_mods_config(
    port: &PortInfo,
    exclude_mod_ids: &[&str],
) -> Result<(), String> {
    if any_other_mod_installed_on_port(port, exclude_mod_ids) {
        return Ok(());
    }
    let Some(rec) = load_port_config_record(port) else {
        return Ok(());
    };
    for (target_str, backup_str) in &rec.backups {
        let bak = Path::new(backup_str);
        let dst = Path::new(target_str);
        if bak.is_file() {
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let tmp = dst.with_extension("wiiz_restore_tmp");
            if fs::copy(bak, &tmp).and_then(|_| fs::rename(&tmp, dst)).is_err() {
                let _ = fs::remove_file(&tmp);
                fs::copy(bak, dst)
                    .map_err(|e| format!("Failed to restore {target_str}: {e}"))?;
            }
            let _ = fs::remove_file(bak);
        }
    }
    if let Some(ref ds_path) = rec.created_darner_settings {
        let p = Path::new(ds_path);
        if p.is_file() {
            let _ = fs::remove_file(p);
        }
    }
    if let Ok(rp) = port_config_record_path(port) {
        let _ = fs::remove_file(rp);
    }
    if let Ok(bdir) = port_backups_dir(&port.port_key, "_port_config") {
        let _ = fs::remove_dir_all(bdir);
    }
    Ok(())
}

fn save_record_for(port: &PortInfo, record: &InstallRecord) -> Result<(), String> {
    let path = record_path_for(port, &record.mod_id)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(record)
        .map_err(|e| format!("Failed to serialize install record: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write install record: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save install record: {e}"))?;
    Ok(())
}

/// Safely joins a relative archive path onto a base directory (blocks path traversal).
fn safe_join(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let mut out = base.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => out.push(part),
            _ => return Err(format!("Unsafe path in package: {rel}")),
        }
    }
    Ok(out)
}

/// Maps an archive entry to its destination path for `port`, or returns `Ok(None)` when
/// that file does not apply to this port (e.g., `loader/xinput1_4.dll` on MiniXS/VIctory/darner,
/// or optional `sdl3/SDL3.dll` when the port already ships its own `SDL3.dll`).
pub fn map_target_path(port: &PortInfo, archive_path: &str) -> Result<Option<PathBuf>, String> {
    if let Some(rest) = archive_path.strip_prefix("loader/") {
        let Some(ref loader_dir) = port.loader_dir else {
            return Ok(None);
        };
        return safe_join(Path::new(loader_dir), rest).map(Some);
    }
    if let Some(rest) = archive_path.strip_prefix("sdl3/") {
        if !port.supports_optional_sdl3() {
            return Ok(None);
        }
        let Some(ref loader_dir) = port.loader_dir else {
            return Ok(None);
        };
        return safe_join(Path::new(loader_dir), rest).map(Some);
    }
    if let Some(rest) = archive_path.strip_prefix("mods/") {
        return safe_join(Path::new(&port.mods_dir), rest).map(Some);
    }
    if let Some(rest) = archive_path.strip_prefix("plugins/") {
        if !crate::vise::port_supports_vise(port) {
            return Ok(None);
        }
        return safe_join(&crate::vise::vise_root_for(port).join("plugins"), rest).map(Some);
    }
    Err(format!("Unsupported archive prefix: {archive_path}"))
}

/// Returns the required manifest files for `port` (excludes optional `sdl3/*` and unused `loader/*`).
fn required_entries<'a>(port: &PortInfo, manifest: &'a PackageManifest) -> Vec<(&'a ManifestFile, PathBuf)> {
    let mut out = Vec::new();
    for entry in &manifest.files {
        // Optional SDL3 is only installed if missing, so an existing port's own SDL3 must not count as broken/modified.
        if entry.archive_path.starts_with("sdl3/") {
            continue;
        }
        if let Ok(Some(target)) = map_target_path(port, &entry.archive_path) {
            out.push((entry, target));
        }
    }
    out
}

fn record_matches_port(record: &InstallRecord, port: &PortInfo) -> bool {
    record.mods_dir.eq_ignore_ascii_case(&port.mods_dir)
}

fn is_shared_runtime_entry(archive_path: &str) -> bool {
    archive_path.starts_with("loader/")
        || archive_path.eq_ignore_ascii_case("mods/ViceHook.dll")
}

/// Fast status inspection for `port` (checks only files applicable to this port).
pub fn inspect_status(port: &PortInfo, mod_id: &str) -> Result<ModStatusReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let record = load_record_for(port, mod_id);

    let req = required_entries(port, &pkg.manifest);
    let total = req.len();
    let present = req.iter().filter(|(_, target)| target.is_file()).count();
    let own_present = req
        .iter()
        .filter(|(entry, target)| !is_shared_runtime_entry(&entry.archive_path) && target.is_file())
        .count();

    // Shared runtime files (ViceHook.dll, xinput1_4.dll) may remain installed for another mod
    // (such as Arabic Localization) after this mod is uninstalled — never treat that as "broken".
    let mut status = if own_present == 0 && record.is_none() {
        "not_installed"
    } else if present == 0 {
        "not_installed"
    } else if present == total {
        "installed"
    } else {
        "broken"
    };

    // Embedded package updates can replace files or add new bundled files (e.g. Interactive Map).
    // Compare the version recorded at install time so the launcher offers an update instead of
    // reporting an older intact install as broken or current.
    if (status == "installed"
        || (status == "broken"
            && record.as_ref().is_some_and(|r| {
                !r.owned_files.is_empty()
                    && r.owned_files
                        .iter()
                        .all(|f| Path::new(&f.target_path).is_file())
            })))
        && record
            .as_ref()
            .is_some_and(|r| r.version != pkg.manifest.version)
    {
        status = "update_available";
    }

    let reported_present = if status == "not_installed" { 0 } else { present };

    let installed_version = if status == "not_installed" {
        None
    } else {
        Some(
            record
                .as_ref()
                .map(|r| r.version.clone())
                .unwrap_or_else(|| pkg.manifest.version.clone()),
        )
    };

    Ok(ModStatusReport {
        mod_id: mod_id.to_string(),
        status: status.to_string(),
        installed_version,
        managed_by_wiiz: record.is_some(),
        file_count: total,
        present_count: reported_present,
    })
}

/// Full SHA-256 verification of all applicable package files on disk.
pub fn verify_mod(port: &PortInfo, mod_id: &str) -> Result<VerifyReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let req = required_entries(port, &pkg.manifest);
    let total = req.len();
    let mut ok = 0usize;
    let mut missing = 0usize;
    let mut modified = 0usize;

    for (entry, target) in req {
        if !target.is_file() {
            missing += 1;
            continue;
        }
        match sha256_file(&target) {
            Ok(hash) if hash.eq_ignore_ascii_case(&entry.sha256) => ok += 1,
            _ => modified += 1,
        }
    }

    Ok(VerifyReport {
        mod_id: mod_id.to_string(),
        total,
        ok,
        missing,
        modified,
        intact: missing == 0 && modified == 0,
    })
}

fn rollback_partial_install(
    written_targets: &[PathBuf],
    session_backups: &HashMap<String, String>,
    previously_owned: &HashSet<String>,
) {
    for target in written_targets.iter().rev() {
        let key = target.to_string_lossy().to_string();
        if let Some(bak_path) = session_backups.get(&key) {
            let bak = Path::new(bak_path);
            if bak.is_file() {
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::copy(bak, target);
                let _ = fs::remove_file(bak);
            }
        } else if !previously_owned.contains(&key.to_ascii_lowercase()) {
            let _ = fs::remove_file(target);
        }
    }
}

fn prune_empty_dirs(paths: &[PathBuf], port: &PortInfo) {
    let port_root = Path::new(&port.root_path);
    let loader_dir = port.loader_dir.as_deref().map(Path::new);
    let mods_parent = Path::new(&port.mods_dir).parent();

    let mut all_dirs: Vec<PathBuf> = Vec::new();
    for p in paths {
        let Some(mut cur) = p.parent() else {
            continue;
        };
        while cur != port_root
            && loader_dir.map(|l| cur != l).unwrap_or(true)
            && mods_parent.map(|mp| cur != mp).unwrap_or(true)
        {
            all_dirs.push(cur.to_path_buf());
            match cur.parent() {
                Some(parent) => cur = parent,
                None => break,
            }
        }
    }
    all_dirs.sort_by(|a, b| b.as_os_str().len().cmp(&a.as_os_str().len()));
    all_dirs.dedup();

    for dir in all_dirs {
        let _ = fs::remove_dir(&dir);
    }
}

/// Ensures top-level `.cmd`/`.bat` launch scripts (e.g. `Play-Tequila.cmd`, `Play-Tequila-3070.cmd`,
/// `Play-Vodka.cmd`, `Play-SeriesX.cmd`) do not force `LARP_NO_MODS=1`, backing up any modified
/// script so Uninstall restores it 1:1.
pub(crate) fn enable_larp_cmd_mods(
    port_root: &Path,
    backup_root: &Path,
    backups: &mut HashMap<String, String>,
) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(port_root) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "cmd" && ext != "bat" {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if !raw.to_ascii_uppercase().contains("LARP_NO_MODS=1") {
            continue;
        }
        let mut changed = false;
        let mut out_lines: Vec<String> = Vec::new();
        let nl = if raw.contains("\r\n") { "\r\n" } else { "\n" };
        for line in raw.replace("\r\n", "\n").split('\n') {
            if let Some(pos) = line.to_ascii_uppercase().find("LARP_NO_MODS=1") {
                let mut replaced = String::with_capacity(line.len());
                replaced.push_str(&line[..pos]);
                replaced.push_str(&line[pos..pos + 13]);
                replaced.push('0');
                replaced.push_str(&line[pos + 14..]);
                out_lines.push(replaced);
                changed = true;
            } else {
                out_lines.push(line.to_string());
            }
        }
        if !changed {
            continue;
        }
        let target_str = path.to_string_lossy().to_string();
        if !backups.contains_key(&target_str) {
            let fname = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("launch.cmd");
            let bak = backup_root.join(format!("cmd__{fname}"));
            fs::create_dir_all(backup_root)
                .map_err(|e| format!("Failed to create backup folder: {e}"))?;
            fs::copy(&path, &bak)
                .map_err(|e| format!("Failed to back up {fname}: {e}"))?;
            backups.insert(target_str, bak.to_string_lossy().to_string());
        }
        let tmp = path.with_extension("wiiz_tmp");
        fs::write(&tmp, out_lines.join(nl))
            .and_then(|_| fs::rename(&tmp, &path))
            .map_err(|e| format!("Failed to update {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Ensures `DARNER_MODS=1` is enabled in `%LOCALAPPDATA%\darner\darner-settings.txt`,
/// backing up the original file if it existed so Uninstall can restore it 1:1.
pub(crate) fn enable_darner_mods(
    darner_home: &Path,
    backup_root: &Path,
    backups: &mut HashMap<String, String>,
    created_darner_settings: &mut Option<String>,
) -> Result<(), String> {
    let settings_path = darner_home.join("darner-settings.txt");
    let target_str = settings_path.to_string_lossy().to_string();
    let existed = settings_path.is_file();

    let existing_text = if existed {
        fs::read_to_string(&settings_path).unwrap_or_default()
    } else {
        String::new()
    };

    let nl = if !existing_text.is_empty() && !existing_text.contains("\r\n") {
        "\n"
    } else {
        "\r\n"
    };

    let mut keep: Vec<String> = Vec::new();
    let mut mods_on_count = 0usize;
    let mut mods_line_count = 0usize;
    let mut no_mods_count = 0usize;

    for line in existing_text.replace("\r\n", "\n").split('\n') {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            if key.eq_ignore_ascii_case("DARNER_MODS") {
                mods_line_count += 1;
                if v.trim() == "1" {
                    mods_on_count += 1;
                }
                continue;
            }
            if key.eq_ignore_ascii_case("DARNER_NO_MODS") {
                no_mods_count += 1;
                continue;
            }
        }
        keep.push(line.to_string());
    }

    // Already cleanly enabled.
    if existed && mods_line_count == 1 && mods_on_count == 1 && no_mods_count == 0 {
        return Ok(());
    }

    while keep.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
        keep.pop();
    }

    if existed && !backups.contains_key(&target_str) {
        let bak = backup_root.join("darner-settings.txt");
        fs::create_dir_all(backup_root)
            .map_err(|e| format!("Failed to create backup folder: {e}"))?;
        fs::copy(&settings_path, &bak)
            .map_err(|e| format!("Failed to back up darner-settings.txt: {e}"))?;
        backups.insert(target_str.clone(), bak.to_string_lossy().to_string());
    } else if !existed {
        fs::create_dir_all(darner_home)
            .map_err(|e| format!("Failed to create darner folder: {e}"))?;
        keep.push("DARNER_MENU_SETTINGS_VERSION=3".to_string());
        *created_darner_settings = Some(target_str);
    }

    keep.push("DARNER_MODS=1".to_string());
    let output = format!("{}{nl}", keep.join(nl));
    let tmp = settings_path.with_extension("txt.wiiz_tmp");
    fs::write(&tmp, output)
        .and_then(|_| fs::rename(&tmp, &settings_path))
        .map_err(|e| format!("Failed to update darner-settings.txt: {e}"))?;
    Ok(())
}

/// Transactional install following the original developer's exact rules for every port:
/// - Verifies archive and every file via SHA-256 before writing.
/// - Skips `xinput1_4.dll` for native-mods ports (`MiniXS`, `VIctory`/`foxhound`/`Ocean Drive`, `darner`).
/// - Installs `SDL3.dll` only for larp-family ports AND only when no `SDL3.dll` exists there.
/// - Enables `DARNER_MODS=1` on `darner` with full backup.
/// - Backs up EVERY pre-existing file before replacing, and rolls back on any mid-install error.
pub fn install_mod(
    app: &AppHandle,
    port: &PortInfo,
    mod_id: &str,
) -> Result<ModStatusReport, String> {
    install_mod_core(Some(app), port, mod_id)
}

pub(crate) fn install_mod_core(
    app: Option<&AppHandle>,
    port: &PortInfo,
    mod_id: &str,
) -> Result<ModStatusReport, String> {
    crate::port::ensure_port_dirs(port)?;

    let pkg = get_embedded_package(mod_id)?;
    let manifest: &PackageManifest = &pkg.manifest;

    // 1. Verify embedded archive integrity first.
    let actual_zip_hash = sha256_bytes(&pkg.payload_zip);
    if !actual_zip_hash.eq_ignore_ascii_case(&manifest.payload_sha256) {
        return Err("Embedded package integrity check failed (SHA-256 mismatch)".to_string());
    }

    let expected: HashMap<&str, &str> = manifest
        .files
        .iter()
        .map(|f| (f.archive_path.as_str(), f.sha256.as_str()))
        .collect();

    let mut archive = zip::ZipArchive::new(Cursor::new(pkg.payload_zip.as_ref()))
        .map_err(|e| format!("Failed to open embedded archive: {e}"))?;

    let existing_record = load_record_for(port, mod_id);
    let previously_owned: HashSet<String> = existing_record
        .as_ref()
        .map(|r| {
            r.owned_files
                .iter()
                .map(|f| f.target_path.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let mut backups = existing_record
        .as_ref()
        .map(|r| r.backups.clone())
        .unwrap_or_default();
    let mut created_config_path = existing_record
        .as_ref()
        .and_then(|r| r.created_config_path.clone());
    let created_darner_settings = existing_record
        .as_ref()
        .and_then(|r| r.created_darner_settings.clone());

    let backup_root = port_backups_dir(&port.port_key, mod_id)?;
    let total = required_entries(port, manifest).len().max(1);
    let mut owned_files = Vec::with_capacity(total + 1);
    let mut written_targets: Vec<PathBuf> = Vec::with_capacity(total + 1);
    let mut session_backups: HashMap<String, String> = HashMap::new();
    let mut written = 0usize;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read package entry: {e}"))?;
        if entry.is_dir() {
            continue;
        }

        let norm_name = entry.name().replace('\\', "/");
        let Some(&expected_hash) = expected.get(norm_name.as_str()) else {
            continue;
        };

        let target = match map_target_path(port, &norm_name) {
            Ok(Some(p)) => p,
            Ok(None) => continue, // Not used by this port (e.g., loader on MiniXS/VIctory/darner)
            Err(e) => {
                rollback_partial_install(&written_targets, &session_backups, &previously_owned);
                return Err(e);
            }
        };

        let target_str = target.to_string_lossy().to_string();
        let was_owned = previously_owned.contains(&target_str.to_ascii_lowercase());

        // Developer rule: NEVER replace a port's own `SDL3.dll` — only copy it if none exists!
        if norm_name.starts_with("sdl3/") && target.is_file() && !was_owned {
            continue;
        }

        let mut buf = Vec::with_capacity(entry.size() as usize);
        if let Err(e) = entry.read_to_end(&mut buf) {
            rollback_partial_install(&written_targets, &session_backups, &previously_owned);
            return Err(format!("Failed to extract file: {e}"));
        }

        // Verify SHA-256 before touching disk.
        let actual_hash = sha256_bytes(&buf);
        if !actual_hash.eq_ignore_ascii_case(expected_hash) {
            rollback_partial_install(&written_targets, &session_backups, &previously_owned);
            return Err(format!("Integrity check failed for file {norm_name}"));
        }

        if let Some(parent) = target.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                rollback_partial_install(&written_targets, &session_backups, &previously_owned);
                return Err(format!("Failed to create destination folder: {e}"));
            }
        }

        // Back up ANY pre-existing file that was NOT originally created by Wiiz.
        if target.is_file() && !was_owned && !backups.contains_key(&target_str) {
            let bak = match safe_join(&backup_root, &norm_name) {
                Ok(p) => p,
                Err(e) => {
                    rollback_partial_install(&written_targets, &session_backups, &previously_owned);
                    return Err(e);
                }
            };
            if let Some(bp) = bak.parent() {
                if let Err(e) = fs::create_dir_all(bp) {
                    rollback_partial_install(&written_targets, &session_backups, &previously_owned);
                    return Err(format!("Failed to create backup folder: {e}"));
                }
            }
            if let Err(e) = fs::copy(&target, &bak) {
                rollback_partial_install(&written_targets, &session_backups, &previously_owned);
                return Err(format!("Failed to back up existing file before install: {e}"));
            }
            let bak_str = bak.to_string_lossy().to_string();
            backups.insert(target_str.clone(), bak_str.clone());
            session_backups.insert(target_str.clone(), bak_str);
        }

        // Atomic write via temp file.
        let tmp = target.with_extension("wiiz_tmp");
        if let Err(e) = fs::write(&tmp, &buf).and_then(|_| fs::rename(&tmp, &target)) {
            let _ = fs::remove_file(&tmp);
            rollback_partial_install(&written_targets, &session_backups, &previously_owned);
            return Err(format!(
                "Could not write file (close the game if it is currently running): {e}"
            ));
        }

        written_targets.push(target);
        owned_files.push(OwnedFile {
            archive_path: norm_name,
            target_path: target_str,
            sha256: expected_hash.to_string(),
        });

        written += 1;
        if written >= total || written % 8 == 0 {
            if let Some(handle) = app {
                let percent = ((written * 100) / total).min(100) as u8;
                let _ = handle.emit(
                    "wiiz://progress",
                    ProgressEvent {
                        mod_id: mod_id.to_string(),
                        percent,
                        current: written.min(total),
                        total,
                    },
                );
            }
        }
    }

    // Ensure port-level mod loading is enabled (`DARNER_MODS=1` on Darner, `LARP_NO_MODS=0` on
    // Tequila / VODKA / WHISKEY / LARP) using centralized, multi-mod-safe backup tracking.
    if let Err(e) = ensure_port_mods_enabled(port) {
        rollback_partial_install(&written_targets, &session_backups, &previously_owned);
        return Err(e);
    }

    // Clean up any stale files owned by a previous version of this same mod (e.g. Kerosene -> WiizMenu rename)
    if let Some(ref prev_rec) = existing_record {
        let new_owned_set: HashSet<String> = owned_files
            .iter()
            .map(|f| f.target_path.to_ascii_lowercase())
            .collect();
        let protected = other_mods_protected_paths(port, mod_id);
        let mut stale_paths: Vec<PathBuf> = Vec::new();
        for old_f in &prev_rec.owned_files {
            let key = old_f.target_path.to_ascii_lowercase();
            if !new_owned_set.contains(&key) && !protected.contains(&key) {
                let p = PathBuf::from(&old_f.target_path);
                if p.is_file() {
                    let _ = fs::remove_file(&p);
                }
                stale_paths.push(p);
            }
        }
        if mod_id == "wiiz-menu" {
            let old_dir = Path::new(&port.mods_dir).join("Kerosene");
            for extra in ["settings.ini", "state.ini"] {
                let ep = old_dir.join(extra);
                if ep.is_file() && !stale_paths.is_empty() {
                    let _ = fs::remove_file(&ep);
                    stale_paths.push(ep);
                }
            }
        }
        if !stale_paths.is_empty() {
            prune_empty_dirs(&stale_paths, port);
        }
    }

    // Clean up any accidentally-created legacy `mods\Wiiz Menu` (with space) folder from an earlier build.
    if mod_id == "wiiz-menu" {
        let stray_dir = Path::new(&port.mods_dir).join("Wiiz Menu");
        if stray_dir.is_dir() {
            let mut stray_removed = Vec::new();
            for extra in ["settings.ini", "state.ini", "restore_point.ini"] {
                let ep = stray_dir.join(extra);
                if ep.is_file() {
                    let _ = fs::remove_file(&ep);
                    stray_removed.push(ep);
                }
            }
            let _ = fs::remove_dir(&stray_dir);
            if !stray_removed.is_empty() {
                prune_empty_dirs(&stray_removed, port);
            }
        }
    }

    // Fresh Mod Menu install: seed `settings.ini` from user's pre-install customization
    // (or MenuConfig defaults: Arabic, F4, left position, bottom hints hidden).
    if mod_id == "wiiz-menu" {
        let cfg_path = customize::settings_ini_path(port);
        if !cfg_path.is_file() {
            let initial_cfg = customize::load_saved_menu_prefs().unwrap_or_default();
            if customize::write_menu_settings_ini(port, &initial_cfg).is_ok() {
                created_config_path = Some(cfg_path.to_string_lossy().to_string());
            }
        }
    }

    // Sync user's saved car replacement rules & imported .glb models into `mods\WiizCars\`.
    if mod_id == crate::cars::CARS_MOD_ID {
        let _ = crate::cars::sync_to_port_on_install(port);
    }

    // Wiiz Police: ensure shared ViceHook runtime (when standalone) & write WiizPolice.ini from saved prefs.
    if mod_id == crate::police::POLICE_MOD_ID {
        if let Err(e) = crate::police::ensure_shared_runtime_on_install(port, &mut owned_files) {
            rollback_partial_install(&written_targets, &session_backups, &previously_owned);
            return Err(e);
        }
        let _ = crate::police::sync_to_port_on_install(port);
    }

    // Wiiz Discord RPC: ensure shared ViceHook runtime (when standalone) & disable silent auto-updater via vi_rpc.toml.
    if mod_id == crate::discord_rpc::DISCORD_RPC_MOD_ID {
        if let Err(e) = crate::discord_rpc::ensure_shared_runtime_on_install(port, &mut owned_files) {
            rollback_partial_install(&written_targets, &session_backups, &previously_owned);
            return Err(e);
        }
        let _ = crate::discord_rpc::sync_to_port_on_install(port);
    }

    let record = InstallRecord {
        mod_id: mod_id.to_string(),
        version: manifest.version.clone(),
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        owned_files,
        backups,
        created_config_path,
        created_darner_settings,
    };
    save_record_for(port, &record)?;

    // Clean up any legacy Ayla.asi files if upgrading from an earlier local test build.
    if mod_id == "wiiz-menu" {
        let plugins_dir = crate::vise::vise_root_for(port).join("plugins");
        let ayla_asi = plugins_dir.join("Ayla.asi");
        if ayla_asi.is_file() {
            let _ = fs::remove_file(&ayla_asi);
        }
        let ayla_dir = plugins_dir.join("Ayla");
        if ayla_dir.is_dir() {
            let _ = fs::remove_dir_all(&ayla_dir);
        }
    }

    inspect_status(port, mod_id)
}

/// Removes ONLY files owned by this package and restores EVERY backed-up file 1:1.
pub fn uninstall_mod(port: &PortInfo, mod_id: &str) -> Result<ModStatusReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let record = load_record_for(port, mod_id);
    let protected = other_mods_protected_paths(port, mod_id);

    let mut targets: Vec<PathBuf> = if let Some(ref rec) = record {
        rec.owned_files
            .iter()
            .map(|f| PathBuf::from(&f.target_path))
            .collect()
    } else {
        required_entries(port, &pkg.manifest)
            .into_iter()
            .map(|(_, target)| target)
            .collect()
    };

    // 1. Remove ONLY Wiiz-installed files not shared with any other installed mod.
    for path in &targets {
        if protected.contains(&path.to_string_lossy().to_ascii_lowercase()) {
            continue;
        }
        if path.is_file() {
            fs::remove_file(path).map_err(|e| {
                format!(
                    "Could not remove file (close the game if it is currently running): {e}"
                )
            })?;
        }
    }

    // 2. Remove files Wiiz created from scratch (never removes pre-existing user files).
    let others_remain = any_other_mod_installed_on_port(port, &[mod_id]);
    if let Some(ref rec) = record {
        if let Some(ref p_str) = rec.created_config_path {
            let p = PathBuf::from(p_str);
            if p.is_file() {
                let _ = fs::remove_file(&p);
                targets.push(p);
            }
        }
        if let Some(ref ds_str) = rec.created_darner_settings {
            if others_remain {
                adopt_legacy_port_config_backup(port, "", "", Some(ds_str));
            } else {
                let p = PathBuf::from(ds_str);
                if p.is_file() {
                    let _ = fs::remove_file(&p);
                    targets.push(p);
                }
            }
        }
    }

    // 2b. Clean up runtime state/log files created by Mod Menu & ViceHook when removed cleanly.
    let mods_dir = PathBuf::from(&port.mods_dir);
    if mod_id == "wiiz-menu" {
        for sub in ["WiizMenu", "Wiiz Menu", "Kerosene"] {
            for extra in ["state.ini", "restore_point.ini"] {
                let ep = mods_dir.join(sub).join(extra);
                if ep.is_file() {
                    let _ = fs::remove_file(&ep);
                    targets.push(ep);
                }
            }
        }
        let stray_settings = mods_dir.join("Wiiz Menu").join("settings.ini");
        if stray_settings.is_file() {
            let _ = fs::remove_file(&stray_settings);
            targets.push(stray_settings);
        }
        let ayla_asi = crate::vise::vise_root_for(port).join("plugins").join("Ayla.asi");
        if ayla_asi.is_file() {
            let _ = fs::remove_file(&ayla_asi);
        }
        let ayla_dir = crate::vise::vise_root_for(port).join("plugins").join("Ayla");
        if ayla_dir.is_dir() {
            let _ = fs::remove_dir_all(&ayla_dir);
        }
    }
    if mod_id == crate::cars::CARS_MOD_ID {
        crate::cars::cleanup_port_on_uninstall(port);
    }
    if mod_id == crate::police::POLICE_MOD_ID {
        crate::police::cleanup_port_on_uninstall(port);
    }
    if mod_id == crate::discord_rpc::DISCORD_RPC_MOD_ID {
        crate::discord_rpc::cleanup_port_on_uninstall(port);
    }
    let vh_path = mods_dir.join("ViceHook.dll");
    let vh_protected = protected.contains(&vh_path.to_string_lossy().to_ascii_lowercase());
    if !vh_protected && !vh_path.is_file() {
        for log_name in ["ViceHook.log", "ViceConsole.log", "ViceHookLoader.log"] {
            let lp = mods_dir.join(log_name);
            if lp.is_file() {
                let _ = fs::remove_file(&lp);
                targets.push(lp);
            }
        }
    }

    // 3. Restore EVERY pre-existing backed-up file to its exact original location
    //    (skipping shared files still protected by other mods, and deferring launch configs
    //     such as darner-settings.txt / Play-*.cmd until the LAST Wiiz mod is removed).
    if let Some(ref rec) = record {
        for (target_str, backup_str) in &rec.backups {
            let target_lc = target_str.to_ascii_lowercase();
            if protected.contains(&target_lc) {
                continue;
            }
            if others_remain && is_port_launch_config_path(target_str) {
                adopt_legacy_port_config_backup(port, target_str, backup_str, None);
                continue;
            }
            let bak = Path::new(backup_str);
            let dst = Path::new(target_str);
            if bak.is_file() {
                if let Some(parent) = dst.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let tmp = dst.with_extension("wiiz_restore_tmp");
                if fs::copy(bak, &tmp).and_then(|_| fs::rename(&tmp, dst)).is_err() {
                    let _ = fs::remove_file(&tmp);
                    fs::copy(bak, dst)
                        .map_err(|e| format!("Failed to restore backed-up file {target_str}: {e}"))?;
                }
                let _ = fs::remove_file(bak);
            }
        }
        if let Ok(bdir) = port_backups_dir(&port.port_key, mod_id) {
            let _ = fs::remove_dir_all(bdir);
        }
        // Only clean up legacy non-port-isolated backup folder if empty (never wipe another port's backups).
        if let Ok(legacy_bdir) = backups_dir(mod_id) {
            let _ = fs::remove_dir(legacy_bdir);
        }
    }

    // 4. Prune only empty directories left behind.
    prune_empty_dirs(&targets, port);

    if let Ok(rec_path) = record_path_for(port, mod_id) {
        let _ = fs::remove_file(rec_path);
    }
    if let Ok(leg) = legacy_record_path(mod_id) {
        if let Ok(raw) = fs::read_to_string(&leg) {
            if serde_json::from_str::<InstallRecord>(&raw)
                .map(|r| record_matches_port(&r, port))
                .unwrap_or(false)
            {
                let _ = fs::remove_file(leg);
            }
        }
    }

    // 5. If VISE gameplay mods are still installed and xinput1_4.dll was just removed,
    //    immediately ensure VISE's xinput1_4.dll is active so remaining VISE mods keep working.
    let _ = crate::vise::ensure_vise_loader_after_other_uninstall(port);

    // 6. Restore port launch configs (`darner-settings.txt` / `Play-*.cmd`) ONLY if no Wiiz mods remain!
    let _ = maybe_restore_port_mods_config(port, &[mod_id]);

    if mod_id == "wiiz-menu" && crate::vise::port_supports_vise(port) {
        let _ = crate::vise::uninstall_vise_core_if_unused(port, "wiiz-menu");
    }

    inspect_status(port, mod_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_restore_and_prune_leave_user_files_untouched() {
        let temp = std::env::temp_dir().join(format!("wiiz_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join("mods")).unwrap();

        fs::write(temp.join("vodka.exe"), b"ORIGINAL_VODKA_EXE").unwrap();
        fs::write(temp.join("SDL3.dll"), b"ORIGINAL_SDL3").unwrap();
        fs::write(temp.join("xinput1_4.dll"), b"USER_CUSTOM_XINPUT").unwrap();
        fs::write(temp.join("mods").join("ViceHook.dll"), b"USER_CUSTOM_VICEHOOK").unwrap();
        fs::write(temp.join("mods").join("other_mod.asi"), b"OTHER_MOD_DO_NOT_TOUCH").unwrap();

        let port = PortInfo::from_root(&temp, PortKind::Vodka);
        let bak_root = temp.join("_bak");
        fs::create_dir_all(bak_root.join("loader")).unwrap();
        fs::create_dir_all(bak_root.join("mods")).unwrap();

        let xinput_target = temp.join("xinput1_4.dll");
        let xinput_bak = bak_root.join("loader").join("xinput1_4.dll");
        fs::copy(&xinput_target, &xinput_bak).unwrap();
        fs::write(&xinput_target, b"WIIZ_XINPUT").unwrap();

        let vh_target = temp.join("mods").join("ViceHook.dll");
        let vh_bak = bak_root.join("mods").join("ViceHook.dll");
        fs::copy(&vh_target, &vh_bak).unwrap();
        fs::write(&vh_target, b"WIIZ_VICEHOOK").unwrap();

        let menu_file = temp.join("mods").join("WiizMenu").join("locales").join("ar-SA.ini");
        fs::create_dir_all(menu_file.parent().unwrap()).unwrap();
        fs::write(&menu_file, b"WIIZ_ARABIC").unwrap();

        let mut session_bak = HashMap::new();
        session_bak.insert(
            xinput_target.to_string_lossy().to_string(),
            xinput_bak.to_string_lossy().to_string(),
        );
        session_bak.insert(
            vh_target.to_string_lossy().to_string(),
            vh_bak.to_string_lossy().to_string(),
        );
        let written = vec![xinput_target.clone(), vh_target.clone(), menu_file.clone()];
        rollback_partial_install(&written, &session_bak, &HashSet::new());
        prune_empty_dirs(&written, &port);

        assert_eq!(fs::read(temp.join("vodka.exe")).unwrap(), b"ORIGINAL_VODKA_EXE");
        assert_eq!(fs::read(temp.join("SDL3.dll")).unwrap(), b"ORIGINAL_SDL3");
        assert_eq!(fs::read(&xinput_target).unwrap(), b"USER_CUSTOM_XINPUT");
        assert_eq!(fs::read(&vh_target).unwrap(), b"USER_CUSTOM_VICEHOOK");
        assert_eq!(
            fs::read(temp.join("mods").join("other_mod.asi")).unwrap(),
            b"OTHER_MOD_DO_NOT_TOUCH"
        );
        assert!(!menu_file.exists());
        assert!(!temp.join("mods").join("WiizMenu").exists());
        assert!(temp.join("mods").exists());

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn minixs_victory_darner_skip_loader_and_sdl3() {
        let temp = std::env::temp_dir().join(format!("wiiz_port_map_{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        for kind in [PortKind::Minixs, PortKind::Victory, PortKind::Darner] {
            let p = PortInfo::from_root(&temp, kind);
            assert!(!p.needs_loader());
            assert!(map_target_path(&p, "loader/xinput1_4.dll").unwrap().is_none());
            assert!(map_target_path(&p, "sdl3/SDL3.dll").unwrap().is_none());
            assert!(map_target_path(&p, "mods/WiizMenu.asi").unwrap().is_some());
        }
        let vodka = PortInfo::from_root(&temp, PortKind::Vodka);
        assert!(vodka.needs_loader());
        assert!(map_target_path(&vodka, "loader/xinput1_4.dll").unwrap().is_some());
        assert!(map_target_path(&vodka, "sdl3/SDL3.dll").unwrap().is_none());
        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn darner_settings_enables_mods_and_backs_up_original() {
        let temp = std::env::temp_dir().join(format!("wiiz_darner_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let bak_dir = temp.join("bak");
        fs::create_dir_all(&temp).unwrap();
        let settings_file = temp.join("darner-settings.txt");
        fs::write(&settings_file, "FOO=1\r\nDARNER_NO_MODS=1\r\n").unwrap();

        let mut backups = HashMap::new();
        let mut created = None;
        enable_darner_mods(&temp, &bak_dir, &mut backups, &mut created).unwrap();

        let content = fs::read_to_string(&settings_file).unwrap();
        assert!(content.contains("FOO=1"));
        assert!(content.contains("DARNER_MODS=1"));
        assert!(!content.contains("DARNER_NO_MODS"));
        assert!(created.is_none());
        assert_eq!(backups.len(), 1);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn shared_vicehook_for_other_mod_does_not_mark_menu_broken() {
        let temp = std::env::temp_dir().join(format!("wiiz_shared_vh_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join("mods")).unwrap();
        fs::write(temp.join("vodka.exe"), b"VODKA").unwrap();
        // Simulate Arabic Localization installed (shares ViceHook.dll + xinput1_4.dll) while Mod Menu is NOT installed
        fs::write(temp.join("xinput1_4.dll"), b"SHARED_LOADER").unwrap();
        fs::write(temp.join("mods").join("ViceHook.dll"), b"SHARED_VICEHOOK").unwrap();
        fs::write(temp.join("mods").join("WiizArabic.asi"), b"ARABIC_ASI").unwrap();

        let port = PortInfo::from_root(&temp, PortKind::Vodka);
        let rep = inspect_status(&port, "wiiz-menu").unwrap();
        assert_eq!(rep.status, "not_installed");
        assert_eq!(rep.present_count, 0);

        // Once WiizMenu.asi exists partially without its data folder -> broken
        fs::write(temp.join("mods").join("WiizMenu.asi"), b"PARTIAL_MENU").unwrap();
        let rep2 = inspect_status(&port, "wiiz-menu").unwrap();
        assert_eq!(rep2.status, "broken");

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn wiiz_police_install_customize_verify_and_clean_uninstall() {
        let temp = std::env::temp_dir().join(format!("wiiz_police_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join("mods")).unwrap();
        fs::write(temp.join("vodka.exe"), b"VODKA_EXE").unwrap();

        let port = PortInfo::from_root(&temp, PortKind::Vodka);

        // 1. Standalone install deploys WiizPolice.dll + mods/WiizPolice/* + shared ViceHook.dll + xinput1_4.dll
        let st = install_mod_core(None, &port, crate::police::POLICE_MOD_ID).unwrap();
        assert_eq!(st.status, "installed");
        assert!(temp.join("mods").join("WiizPolice.dll").is_file());
        assert!(temp.join("mods").join("WiizPolice").join("WiizPoliceHud.renderer").is_file());
        assert!(temp.join("mods").join("WiizPolice").join("locales").join("ar-SA.ini").is_file());
        assert!(temp.join("mods").join("WiizPolice").join("fonts").join("Almarai-Bold.ttf").is_file());
        assert!(temp.join("mods").join("WiizPolice").join("WiizPolice.ini").is_file());
        assert!(temp.join("mods").join("ViceHook.dll").is_file());
        assert!(temp.join("xinput1_4.dll").is_file());

        // 2. Customize settings (English, F6, L1+DpadRight, volume 85) and verify INI + package integrity
        let mut cfg = crate::police::PoliceConfig::default();
        cfg.language = "en".to_string();
        cfg.radio_key = "F6".to_string();
        cfg.controller_chord = "l1_dpad_right".to_string();
        cfg.volume = 85;
        cfg.callout_stabbing = false;
        crate::police::write_police_ini(&port, &cfg).unwrap();
        let ini = fs::read_to_string(crate::police::port_police_ini_path(&port)).unwrap();
        assert!(ini.contains("Lang=en"));
        assert!(ini.contains("Toggle=0x75"));
        assert!(ini.contains("Toggle=0x0108"));
        assert!(ini.contains("Volume=85"));
        assert!(ini.contains("Stabbing=0"));

        let ver = verify_mod(&port, crate::police::POLICE_MOD_ID).unwrap();
        assert!(ver.intact, "verify_mod should remain intact after INI customization");

        // 3. Simulate runtime log + sqlite3 created in-game, then clean uninstall
        fs::write(temp.join("mods").join("WiizPolice").join("WiizPolice.log"), b"log").unwrap();
        fs::write(temp.join("mods").join("WiizPolice").join("WiizPolice-records.sqlite3"), b"db").unwrap();

        let after = uninstall_mod(&port, crate::police::POLICE_MOD_ID).unwrap();
        assert_eq!(after.status, "not_installed");
        assert!(!temp.join("mods").join("WiizPolice.dll").exists());
        assert!(!temp.join("mods").join("WiizPolice").exists());
        assert!(temp.join("vodka.exe").is_file());

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn fresh_install_on_tequila_flips_larp_no_mods_and_larp_bin_layout_works() {
        let base = std::env::temp_dir().join(format!(
            "wiiz_multiport_install_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&base);

        // 1. Tequila with LARP_NO_MODS=1 in Play-Tequila-3070.cmd
        let teq_dir = base.join("Tequila");
        fs::create_dir_all(&teq_dir).unwrap();
        fs::write(teq_dir.join("tequila.exe"), b"MZ").unwrap();
        let cmd_path = teq_dir.join("Play-Tequila-3070.cmd");
        fs::write(&cmd_path, "@echo off\r\nset LARP_NO_MODS=1\r\ntequila.exe\r\n").unwrap();

        let teq = PortInfo::from_root(&teq_dir, PortKind::Tequila);
        let rep = install_mod_core(None, &teq, "wiiz-menu").unwrap();
        assert_eq!(rep.status, "installed");
        assert!(teq_dir.join("xinput1_4.dll").is_file());
        assert!(teq_dir.join("mods").join("ViceHook.dll").is_file());
        assert!(teq_dir.join("mods").join("WiizMenu.asi").is_file());
        assert!(!teq_dir.join("plugins").join("Ayla.asi").exists());
        let cmd_after = fs::read_to_string(&cmd_path).unwrap();
        assert!(cmd_after.contains("LARP_NO_MODS=0"), "Expected LARP_NO_MODS=0, got: {cmd_after}");

        uninstall_mod(&teq, "wiiz-menu").unwrap();
        let cmd_restored = fs::read_to_string(&cmd_path).unwrap();
        assert!(cmd_restored.contains("LARP_NO_MODS=1"), "Expected original LARP_NO_MODS=1 restored");

        // 2. LARP with bin\larp.exe layout (loader & VISE root in bin\, mods in root\mods\)
        let larp_dir = base.join("LARP");
        fs::create_dir_all(larp_dir.join("bin")).unwrap();
        fs::write(larp_dir.join("bin").join("larp.exe"), b"MZ").unwrap();
        let larp = PortInfo::from_root(&larp_dir, PortKind::Larp);
        let lrep = install_mod_core(None, &larp, "wiiz-menu").unwrap();
        assert_eq!(lrep.status, "installed");
        assert!(larp_dir.join("bin").join("xinput1_4.dll").is_file());
        assert!(larp_dir.join("mods").join("WiizMenu.asi").is_file());
        crate::vise::ensure_vise_core_installed(&larp).unwrap();
        assert!(larp_dir.join("bin").join("vise_core.dll").is_file());
        assert!(larp_dir.join("mods").join("ViseLoader.dll").is_file());
        crate::vise::uninstall_vise_core_if_unused(&larp, "").unwrap();
        uninstall_mod(&larp, "wiiz-menu").unwrap();

        // 3. Brand-new Darner home that does NOT exist on disk yet!
        let dar_home = base.join("FreshDarnerHome");
        assert!(!dar_home.exists());
        let dar = PortInfo {
            kind: PortKind::Darner,
            label: "DARNER".to_string(),
            port_key: crate::port::compute_port_key(&dar_home),
            root_path: dar_home.to_string_lossy().to_string(),
            loader_dir: None,
            mods_dir: dar_home.join("mods").to_string_lossy().to_string(),
            darner_home: Some(dar_home.to_string_lossy().to_string()),
            open_key: "F6".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };
        let drep = install_mod_core(None, &dar, "wiiz-menu").unwrap();
        assert_eq!(drep.status, "installed");
        assert!(!dar_home.join("xinput1_4.dll").exists());
        assert!(dar_home.join("mods").join("WiizMenu.asi").is_file());
        assert!(!dar_home.join("plugins").join("Ayla.asi").exists());
        let ds = fs::read_to_string(dar_home.join("darner-settings.txt")).unwrap();
        assert!(ds.contains("DARNER_MODS=1"));
        uninstall_mod(&dar, "wiiz-menu").unwrap();

        let _ = fs::remove_dir_all(&base);
    }
}
