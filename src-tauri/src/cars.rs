use crate::port::PortInfo;
use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const CARS_MOD_ID: &str = "wiiz-cars";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZftCarEntry {
    pub id: String,
    /// Friendly display label shown in Wiiz (e.g. `"Camry 2025"` or `"chavosxs_hi"`).
    pub label: String,
    /// Original GTA VI vehicle spawn code being replaced (e.g. `"chavosxs"`).
    pub target_vehicle: String,
    /// Stored filename in Wiiz library (`%APPDATA%\Wiiz\cars-zft\<id>.zft`) and deployed name (`<target>_hi.zft`).
    pub library_file: String,
    pub deployed_file: String,
    pub size_bytes: u64,
    pub virt_bytes: u32,
    pub phys_bytes: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarsConfig {
    pub enabled: bool,
    pub cars: Vec<ZftCarEntry>,
}

impl Default for CarsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            cars: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarsStateReport {
    pub config: CarsConfig,
    pub active_count: usize,
    pub log_tail: Option<String>,
}

pub fn cars_library_dir() -> Result<PathBuf, String> {
    let dir = data_dir()?.join("cars-zft");
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create Wiiz cars library directory: {e}"))?;
    Ok(dir)
}

fn cars_prefs_path() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("cars_zft_prefs.json"))
}

pub fn port_cars_dir(port: &PortInfo) -> PathBuf {
    PathBuf::from(&port.mods_dir).join("WiizCars")
}

pub fn port_cars_ini_path(port: &PortInfo) -> PathBuf {
    port_cars_dir(port).join("cars.ini")
}

pub fn is_cars_installed(port: &PortInfo) -> bool {
    PathBuf::from(&port.mods_dir).join("WiizCars.dll").is_file()
}

/// Validates a GTA VI loose `.zft` resource container (`RSC8` header + exact virtual/physical byte sum).
pub fn validate_zft_bytes(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.len() < 32 {
        return Err("File is too small to be a valid GTA VI .zft vehicle file".to_string());
    }
    if bytes.len() > 256 * 1024 * 1024 {
        return Err("ZFT vehicle file exceeds 256 MB maximum size".to_string());
    }
    if &bytes[0..4] != b"RSC8" {
        return Err("Invalid vehicle file: missing RSC8 resource header (.zft required)".to_string());
    }
    let virt_word = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    let phys_word = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let virt_bytes = virt_word & 0x7FFF_FFF0;
    let phys_bytes = phys_word & 0xFFFF_FFF0;
    let expected = 16usize
        .checked_add(virt_bytes as usize)
        .and_then(|v| v.checked_add(phys_bytes as usize))
        .ok_or("Invalid RSC8 header sizes")?;
    if expected != bytes.len() {
        return Err(format!(
            "Corrupt or truncated .zft file (header expects {expected} bytes, file is {} bytes)",
            bytes.len()
        ));
    }
    Ok((virt_bytes, phys_bytes))
}

/// Normalizes a vehicle spawn code (e.g. `"chavosxs_hi.zft"` -> `"chavosxs"`).
pub fn normalize_target_vehicle(raw: &str) -> String {
    let stem = Path::new(raw)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(raw)
        .trim()
        .to_ascii_lowercase();
    let stripped = stem
        .strip_suffix("_hi")
        .or_else(|| stem.strip_suffix("_lo"))
        .unwrap_or(&stem);
    let clean: String = stripped
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if clean.is_empty() {
        "chavosxs".to_string()
    } else {
        clean
    }
}

pub fn deployed_filename_for(target_vehicle: &str) -> String {
    format!("{}_hi.zft", normalize_target_vehicle(target_vehicle))
}

pub fn load_saved_cars_prefs() -> CarsConfig {
    let Ok(p) = cars_prefs_path() else {
        return CarsConfig::default();
    };
    let Ok(raw) = fs::read_to_string(p) else {
        return CarsConfig::default();
    };
    let mut cfg = serde_json::from_str::<CarsConfig>(&raw).unwrap_or_default();
    if let Ok(lib) = cars_library_dir() {
        cfg.cars.retain(|c| lib.join(&c.library_file).is_file());
    }
    cfg
}

fn save_cars_prefs(cfg: &CarsConfig) -> Result<(), String> {
    let p = cars_prefs_path()?;
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create Wiiz data directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed serializing car preferences: {e}"))?;
    fs::write(p, json).map_err(|e| format!("Failed saving car preferences: {e}"))
}

fn write_port_cars_ini(port: &PortInfo, cfg: &CarsConfig) -> Result<(), String> {
    let dir = port_cars_dir(port);
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create WiizCars directory: {e}"))?;
    let mut out = String::new();
    out.push_str("# Wiiz Cars native ZFT loader configuration\n");
    out.push_str(&format!("enabled={}\n", if cfg.enabled { 1 } else { 0 }));
    for car in &cfg.cars {
        if !car.enabled {
            out.push_str(&format!("disabled={}\n", car.deployed_file));
        }
    }
    fs::write(port_cars_ini_path(port), out)
        .map_err(|e| format!("Failed writing WiizCars cars.ini: {e}"))
}

/// Synchronizes all enabled `.zft` files from Wiiz library to `<port>\mods\WiizCars\`,
/// removes stale `.zft` files that were disabled/deleted, and cleans up any legacy `WiizCars.asi`.
pub fn sync_cars_to_port(port: &PortInfo, cfg: &CarsConfig) -> Result<(), String> {
    // Clean up legacy v1.0.x overlay plugin if present so it never conflicts with WiizCars.dll
    let legacy_asi = PathBuf::from(&port.mods_dir).join("WiizCars.asi");
    if legacy_asi.is_file() {
        let _ = fs::remove_file(legacy_asi);
    }

    let lib = cars_library_dir()?;
    let dst_dir = port_cars_dir(port);
    fs::create_dir_all(&dst_dir).map_err(|e| format!("Cannot create WiizCars folder: {e}"))?;

    let mut wanted: HashSet<String> = HashSet::new();
    if cfg.enabled {
        for car in &cfg.cars {
            if !car.enabled {
                continue;
            }
            let src = lib.join(&car.library_file);
            if !src.is_file() {
                continue;
            }
            let deployed = deployed_filename_for(&car.target_vehicle);
            let dst = dst_dir.join(&deployed);
            wanted.insert(deployed.to_ascii_lowercase());

            let need_copy = match (fs::metadata(&src), fs::metadata(&dst)) {
                (Ok(sm), Ok(dm)) => sm.len() != dm.len(),
                _ => true,
            };
            if need_copy {
                fs::copy(&src, &dst)
                    .map_err(|e| format!("Failed deploying {}: {e}", deployed))?;
            }

            // Deploy companion .ctex GTA V texture bundle if present alongside library .zft
            let src_ctex = src.with_extension("ctex");
            if src_ctex.is_file() {
                let ctex_deployed = format!("{}.ctex", normalize_target_vehicle(&car.target_vehicle));
                let dst_ctex = dst_dir.join(&ctex_deployed);
                wanted.insert(ctex_deployed.to_ascii_lowercase());
                let need_ctex = match (fs::metadata(&src_ctex), fs::metadata(&dst_ctex)) {
                    (Ok(sm), Ok(dm)) => sm.len() != dm.len(),
                    _ => true,
                };
                if need_ctex {
                    fs::copy(&src_ctex, &dst_ctex)
                        .map_err(|e| format!("Failed deploying {}: {e}", ctex_deployed))?;
                }
            }
        }
    }

    // Remove any .zft / .ctex files in mods\WiizCars that are no longer enabled/managed
    if let Ok(entries) = fs::read_dir(&dst_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let low = name.to_ascii_lowercase();
            if (low.ends_with(".zft") || low.ends_with(".ctex")) && !wanted.contains(&low) {
                let _ = fs::remove_file(&p);
            }
        }
    }

    write_port_cars_ini(port, cfg)
}

pub fn sync_to_port_on_install(port: &PortInfo) -> Result<(), String> {
    let cfg = load_saved_cars_prefs();
    sync_cars_to_port(port, &cfg)
}

pub fn cleanup_port_on_uninstall(port: &PortInfo) {
    let legacy_asi = PathBuf::from(&port.mods_dir).join("WiizCars.asi");
    if legacy_asi.is_file() {
        let _ = fs::remove_file(legacy_asi);
    }
    let dir = port_cars_dir(port);
    if dir.is_dir() {
        let _ = fs::remove_dir_all(dir);
    }
}

fn read_log_tail(port: Option<&PortInfo>) -> Option<String> {
    let p = port?;
    let log = port_cars_dir(p).join("wiiz_cars.log");
    let raw = fs::read_to_string(log).ok()?;
    let lines: Vec<&str> = raw.lines().collect();
    let start = lines.len().saturating_sub(16);
    Some(lines[start..].join("\n"))
}

pub fn get_cars_state(port: Option<&PortInfo>) -> CarsStateReport {
    let cfg = load_saved_cars_prefs();
    let active_count = if cfg.enabled {
        cfg.cars.iter().filter(|c| c.enabled).count()
    } else {
        0
    };
    CarsStateReport {
        config: cfg,
        active_count,
        log_tail: read_log_tail(port),
    }
}

pub fn save_cars_settings(
    port: Option<&PortInfo>,
    mut cfg: CarsConfig,
) -> Result<CarsStateReport, String> {
    for car in &mut cfg.cars {
        car.target_vehicle = normalize_target_vehicle(&car.target_vehicle);
        car.deployed_file = deployed_filename_for(&car.target_vehicle);
    }
    // Prevent two enabled cars from fighting over the exact same GTA VI vehicle slot
    let mut active_targets: HashSet<String> = HashSet::new();
    for car in cfg.cars.iter_mut().rev() {
        if car.enabled {
            let key = car.target_vehicle.to_ascii_lowercase();
            if !active_targets.insert(key) {
                car.enabled = false;
            }
        }
    }

    save_cars_prefs(&cfg)?;
    if let Some(p) = port {
        if is_cars_installed(p) {
            sync_cars_to_port(p, &cfg)?;
        }
    }
    Ok(get_cars_state(port))
}

fn extract_zft_entries_from_source(source_path: &Path) -> Result<Vec<(String, String, Vec<u8>, Option<Vec<u8>>)>, String> {
    let ext = source_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let source_stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Custom Car")
        .to_string();

    if ext == "zft" {
        let bytes = fs::read(source_path)
            .map_err(|e| format!("Could not read .zft file: {e}"))?;
        validate_zft_bytes(&bytes)?;
        let fname = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("chavosxs_hi.zft")
            .to_string();
        // Look for matching .ctex beside the .zft (e.g. chavosxs_hi.ctex or chavosxs.ctex)
        let norm = normalize_target_vehicle(&fname);
        let ctex = source_path
            .parent()
            .and_then(|dir| {
                [
                    source_path.with_extension("ctex"),
                    dir.join(format!("{norm}.ctex")),
                    dir.join(format!("{norm}_hi.ctex")),
                ]
                .into_iter()
                .find(|p| p.is_file())
                .and_then(|p| fs::read(p).ok())
                .filter(|b| b.len() >= 12 && &b[0..4] == b"CZTX")
            });
        return Ok(vec![(fname, source_stem, bytes, ctex)]);
    }

    if ext == "zip" {
        let file = fs::File::open(source_path)
            .map_err(|e| format!("Could not open .zip archive: {e}"))?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| format!("Invalid .zip archive: {e}"))?;
        let mut ctex_map: std::collections::HashMap<String, Vec<u8>> = std::collections::HashMap::new();
        let mut zft_list: Vec<(String, Vec<u8>)> = Vec::new();
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| format!("Failed reading archive entry: {e}"))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_string();
            let low = name.to_ascii_lowercase();
            if low.ends_with(".zft") {
                let mut bytes = Vec::new();
                entry
                    .read_to_end(&mut bytes)
                    .map_err(|e| format!("Failed extracting {name}: {e}"))?;
                if validate_zft_bytes(&bytes).is_ok() {
                    let base = Path::new(&name)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("chavosxs_hi.zft")
                        .to_string();
                    zft_list.push((base, bytes));
                }
            } else if low.ends_with(".ctex") {
                let mut bytes = Vec::new();
                if entry.read_to_end(&mut bytes).is_ok() && bytes.len() >= 12 && &bytes[0..4] == b"CZTX" {
                    let base = Path::new(&name)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string();
                    ctex_map.insert(normalize_target_vehicle(&base), bytes);
                }
            }
        }
        let found: Vec<_> = zft_list
            .into_iter()
            .map(|(base, bytes)| {
                let ctex = ctex_map.get(&normalize_target_vehicle(&base)).cloned();
                (base, source_stem.clone(), bytes, ctex)
            })
            .collect();
        if found.is_empty() {
            return Err("No valid GTA VI .zft vehicle files found inside the selected .zip archive".to_string());
        }
        return Ok(found);
    }

    if ext == "rar" {
        // Windows 10/11 ships bsdtar (`tar.exe`) which natively reads RAR archives
        let list_out = Command::new("tar.exe")
            .args(["-tf"])
            .arg(source_path)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Could not inspect .rar archive with tar.exe: {e}"))?;
        if !list_out.status.success() {
            return Err("Could not read the selected .rar archive (try extracting the .zft file directly)".to_string());
        }
        let listing = String::from_utf8_lossy(&list_out.stdout);
        let zft_members: Vec<String> = listing
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty() && l.to_ascii_lowercase().ends_with(".zft"))
            .collect();
        if zft_members.is_empty() {
            return Err("No .zft vehicle files found inside the selected .rar archive".to_string());
        }
        let mut ctex_map: std::collections::HashMap<String, Vec<u8>> = std::collections::HashMap::new();
        for member in listing.lines().map(|l| l.trim()).filter(|l| l.to_ascii_lowercase().ends_with(".ctex")) {
            if let Ok(out) = Command::new("tar.exe")
                .args(["-xOf"])
                .arg(source_path)
                .arg(member)
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            {
                if out.status.success() && out.stdout.len() >= 12 && &out.stdout[0..4] == b"CZTX" {
                    let base = Path::new(member).file_name().and_then(|s| s.to_str()).unwrap_or("");
                    ctex_map.insert(normalize_target_vehicle(base), out.stdout);
                }
            }
        }

        let mut found = Vec::new();
        for member in zft_members {
            let ext_out = Command::new("tar.exe")
                .args(["-xOf"])
                .arg(source_path)
                .arg(&member)
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Could not extract {member}: {e}"))?;
            if !ext_out.status.success() {
                continue;
            }
            if validate_zft_bytes(&ext_out.stdout).is_ok() {
                let base = Path::new(&member)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("chavosxs_hi.zft")
                    .to_string();
                let ctex = ctex_map.get(&normalize_target_vehicle(&base)).cloned();
                found.push((base, source_stem.clone(), ext_out.stdout, ctex));
            }
        }
        if found.is_empty() {
            return Err("No valid GTA VI RSC8 .zft files found inside the selected .rar archive".to_string());
        }
        return Ok(found);
    }

    Err("Unsupported file type. Select a GTA VI .zft vehicle file (or a .rar/.zip containing .zft)".to_string())
}

fn friendly_label(raw_stem: &str, target_vehicle: &str) -> String {
    let cleaned = raw_stem
        .replace('_', " ")
        .replace('-', " ")
        .trim()
        .to_string();
    if cleaned.is_empty() || cleaned.eq_ignore_ascii_case(target_vehicle) {
        target_vehicle.to_string()
    } else {
        cleaned
    }
}

pub fn import_car_zft(
    port: Option<&PortInfo>,
    source_path: &Path,
) -> Result<(Vec<ZftCarEntry>, CarsStateReport), String> {
    let extracted = extract_zft_entries_from_source(source_path)?;
    let lib = cars_library_dir()?;
    let mut cfg = load_saved_cars_prefs();
    let mut added: Vec<ZftCarEntry> = Vec::new();

    for (zft_name, label_hint, bytes, ctex_opt) in extracted {
        let (virt_bytes, phys_bytes) = validate_zft_bytes(&bytes)?;
        let target = normalize_target_vehicle(&zft_name);
        let deployed = deployed_filename_for(&target);
        let label = friendly_label(&label_hint, &target);

        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let id = format!("{target}-{now_ms}-{}", added.len());
        let library_file = format!("{id}.zft");

        fs::write(lib.join(&library_file), &bytes)
            .map_err(|e| format!("Failed saving {zft_name} to Wiiz library: {e}"))?;
        if let Some(ctex_bytes) = ctex_opt {
            let _ = fs::write(lib.join(format!("{id}.ctex")), &ctex_bytes);
        }

        // Disable any earlier car targeting the exact same GTA VI vehicle slot
        for existing in &mut cfg.cars {
            if existing.target_vehicle.eq_ignore_ascii_case(&target) {
                existing.enabled = false;
            }
        }

        let entry = ZftCarEntry {
            id,
            label,
            target_vehicle: target,
            library_file,
            deployed_file: deployed,
            size_bytes: bytes.len() as u64,
            virt_bytes,
            phys_bytes,
            enabled: true,
        };
        cfg.cars.push(entry.clone());
        added.push(entry);
    }

    let report = save_cars_settings(port, cfg)?;
    Ok((added, report))
}

pub fn delete_car_zft(
    port: Option<&PortInfo>,
    car_id: &str,
) -> Result<CarsStateReport, String> {
    let mut cfg = load_saved_cars_prefs();
    let lib = cars_library_dir()?;

    let mut removed_file: Option<String> = None;
    cfg.cars.retain(|c| {
        if c.id == car_id {
            removed_file = Some(c.library_file.clone());
            false
        } else {
            true
        }
    });

    if let Some(f) = removed_file {
        let p = lib.join(f);
        if p.is_file() {
            let _ = fs::remove_file(p);
        }
    }

    save_cars_settings(port, cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installer;
    use crate::port::{PortInfo, PortKind};

    #[test]
    fn validates_zft_rsc8_header_strictly() {
        assert!(validate_zft_bytes(b"not a zft").is_err());

        let mut bad_sz = vec![0u8; 64];
        bad_sz[0..4].copy_from_slice(b"RSC8");
        bad_sz[8..12].copy_from_slice(&0x0000_1006u32.to_le_bytes());
        bad_sz[12..16].copy_from_slice(&0x0000_2002u32.to_le_bytes());
        assert!(validate_zft_bytes(&bad_sz).is_err());

        let mut good = vec![0u8; 16 + 0x1000 + 0x2000];
        good[0..4].copy_from_slice(b"RSC8");
        good[8..12].copy_from_slice(&0x0000_1006u32.to_le_bytes());
        good[12..16].copy_from_slice(&0x0000_2002u32.to_le_bytes());
        let (v, p) = validate_zft_bytes(&good).unwrap();
        assert_eq!(v, 0x1000);
        assert_eq!(p, 0x2000);
    }

    #[test]
    fn normalizes_target_vehicle_names() {
        assert_eq!(normalize_target_vehicle("chavosxs_hi.zft"), "chavosxs");
        assert_eq!(normalize_target_vehicle("MERITLX_HI.ZFT"), "meritlx");
        assert_eq!(normalize_target_vehicle("banshee"), "banshee");
        assert_eq!(deployed_filename_for("chavosxs"), "chavosxs_hi.zft");
    }

    #[test]
    fn cars_install_coexists_with_menu_and_uninstalls_cleanly() {
        let root = std::env::temp_dir().join("wiiz_cars_zft_coexist_test");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("vodka.exe"), b"MZ").unwrap();

        let port = PortInfo::from_root(&root, PortKind::Vodka);

        let menu_rep = installer::install_mod_core(None, &port, "wiiz-menu").unwrap();
        assert_eq!(menu_rep.status, "installed");

        let cars_rep = installer::install_mod_core(None, &port, CARS_MOD_ID).unwrap();
        assert_eq!(cars_rep.status, "installed");
        assert!(root.join("mods").join("WiizCars.dll").is_file());
        assert!(root.join("mods").join("WiizCars").join("cars.ini").is_file());

        let after = installer::uninstall_mod(&port, CARS_MOD_ID).unwrap();
        assert_eq!(after.status, "not_installed");
        assert!(!root.join("mods").join("WiizCars.dll").exists());
        assert!(!root.join("mods").join("WiizCars").exists());
        assert!(root.join("xinput1_4.dll").is_file());
        assert!(root.join("mods").join("ViceHook.dll").is_file());
        assert!(root.join("mods").join("WiizMenu.asi").is_file());

        let after_menu = installer::uninstall_mod(&port, "wiiz-menu").unwrap();
        assert_eq!(after_menu.status, "not_installed");
        assert!(!root.join("xinput1_4.dll").exists());
        assert!(!root.join("mods").join("ViceHook.dll").exists());

        let _ = fs::remove_dir_all(&root);
    }
}
