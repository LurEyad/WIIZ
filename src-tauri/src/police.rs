use crate::installer::OwnedFile;
use crate::packages::{extract_embedded_menu_file, sha256_bytes};
use crate::port::PortInfo;
use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const POLICE_MOD_ID: &str = "wiiz-police";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PoliceConfig {
    pub language: String,        // "ar" | "en"
    pub radio_key: String,       // "T" | "F6" | "F7" | "F10" | "Y"
    pub controller_chord: String, // "l3_r3" | "l1_dpad_right" | "r1_dpad_down"
    pub offer_interval: u32,     // 0 (manual) | 60 | 90 | 120 | 180 | 300
    pub radio_chatter: u32,      // 0 (Off) | 1 (Low) | 2 (Medium) | 3 (High)
    pub volume: u32,             // 0..=100
    pub dispatch_voice: bool,
    pub dispatch_chime: bool,
    pub dialogue_voice: bool,
    pub emergency_spill: u32,    // 0 (Off) | 1 (Low) | 2 (Medium) | 3 (High)
    pub resistance_percent: u32, // 0..=100
    pub callout_shooting: bool,
    pub callout_pursuit: bool,
    pub callout_store_alarm: bool,
    pub callout_medical: bool,
    pub callout_stabbing: bool,
}

impl Default for PoliceConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            radio_key: "T".to_string(),
            controller_chord: "l3_r3".to_string(),
            offer_interval: 90,
            radio_chatter: 1,
            volume: 70,
            dispatch_voice: true,
            dispatch_chime: true,
            dialogue_voice: true,
            emergency_spill: 1,
            resistance_percent: 20,
            callout_shooting: true,
            callout_pursuit: true,
            callout_store_alarm: true,
            callout_medical: true,
            callout_stabbing: true,
        }
    }
}

pub fn port_police_dir(port: &PortInfo) -> PathBuf {
    PathBuf::from(&port.mods_dir).join("WiizPolice")
}

pub fn port_police_ini_path(port: &PortInfo) -> PathBuf {
    port_police_dir(port).join("WiizPolice.ini")
}

fn police_prefs_path() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("police_prefs.json"))
}

pub fn load_police_config() -> PoliceConfig {
    let Ok(path) = police_prefs_path() else {
        return PoliceConfig::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return PoliceConfig::default();
    };
    serde_json::from_str::<PoliceConfig>(&raw).unwrap_or_default()
}

pub fn save_police_prefs(cfg: &PoliceConfig) -> Result<(), String> {
    let path = police_prefs_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create Wiiz data directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize Wiiz Police config: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to save Wiiz Police config: {e}"))
}

fn radio_key_to_vk(key: &str) -> u32 {
    match key.trim().to_ascii_uppercase().as_str() {
        "T" => 0x54,
        "Y" => 0x59,
        "U" => 0x55,
        "F6" => 0x75,
        "F7" => 0x76,
        "F9" => 0x78,
        "F10" => 0x79,
        _ => 0x54,
    }
}

fn controller_chord_to_mask(chord: &str) -> u32 {
    match chord.trim().to_ascii_lowercase().as_str() {
        "l1_dpad_right" => 0x0108, // LEFT_SHOULDER (0x0100) | DPAD_RIGHT (0x0008)
        "r1_dpad_down" => 0x0202,  // RIGHT_SHOULDER (0x0200) | DPAD_DOWN (0x0002)
        _ => 0x00C0,               // LEFT_THUMB (0x0040) | RIGHT_THUMB (0x0080) = L3 + R3
    }
}

fn update_ini_values(
    existing: &str,
    updates: &[(&str, &str, String)],
) -> String {
    let mut section_order: Vec<String> = Vec::new();
    let mut sections: HashMap<String, Vec<String>> = HashMap::new();
    let mut current_section = String::new();

    for raw_line in existing.replace("\r\n", "\n").lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2 {
            current_section = trimmed[1..trimmed.len() - 1].trim().to_string();
            if !sections.contains_key(&current_section) {
                section_order.push(current_section.clone());
                sections.insert(current_section.clone(), Vec::new());
            }
        } else {
            if !sections.contains_key(&current_section) {
                section_order.push(current_section.clone());
                sections.insert(current_section.clone(), Vec::new());
            }
            sections.get_mut(&current_section).unwrap().push(raw_line.to_string());
        }
    }

    for (sec, key, val) in updates {
        let sec_key = section_order
            .iter()
            .find(|s| s.eq_ignore_ascii_case(sec))
            .cloned()
            .unwrap_or_else(|| {
                let s = (*sec).to_string();
                section_order.push(s.clone());
                sections.insert(s.clone(), Vec::new());
                s
            });

        let lines = sections.get_mut(&sec_key).unwrap();
        let mut replaced = false;
        for line in lines.iter_mut() {
            let t = line.trim();
            if t.is_empty() || t.starts_with(';') || t.starts_with('#') {
                continue;
            }
            if let Some((k, _)) = t.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    *line = format!("{key}={val}");
                    replaced = true;
                    break;
                }
            }
        }
        if !replaced {
            lines.push(format!("{key}={val}"));
        }
    }

    let mut out = String::new();
    for sec in section_order {
        if !sec.is_empty() {
            if !out.is_empty() && !out.ends_with("\r\n\r\n") {
                if !out.ends_with("\r\n") {
                    out.push_str("\r\n");
                }
                out.push_str("\r\n");
            }
            out.push_str(&format!("[{sec}]\r\n"));
        }
        if let Some(lines) = sections.get(&sec) {
            for line in lines {
                if sec.is_empty() && line.trim().is_empty() {
                    continue;
                }
                out.push_str(line);
                out.push_str("\r\n");
            }
        }
    }
    out
}

pub fn write_police_ini(port: &PortInfo, cfg: &PoliceConfig) -> Result<(), String> {
    let dir = port_police_dir(port);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create WiizPolice directory: {e}"))?;
    let ini_path = port_police_ini_path(port);
    let existing = fs::read_to_string(&ini_path).unwrap_or_default();

    let lang = if cfg.language.eq_ignore_ascii_case("en") {
        "en"
    } else {
        "ar"
    };
    let vol = cfg.volume.min(100);
    let spill = cfg.emergency_spill.min(3);
    let chatter = cfg.radio_chatter.min(3);
    let resist = cfg.resistance_percent.min(100);
    let vk = radio_key_to_vk(&cfg.radio_key);
    let chord_mask = controller_chord_to_mask(&cfg.controller_chord);
    let b = |v: bool| if v { "1".to_string() } else { "0".to_string() };

    let updates: Vec<(&str, &str, String)> = vec![
        ("General", "Lang", lang.to_string()),
        ("Keyboard", "Toggle", format!("0x{vk:02X}")),
        ("Controller", "Toggle", format!("0x{chord_mask:04X}")),
        ("Dispatch", "OfferIntervalSeconds", cfg.offer_interval.to_string()),
        ("Dispatch", "RadioChatter", chatter.to_string()),
        ("Audio", "Volume", vol.to_string()),
        ("Audio", "DispatchVolume", vol.to_string()),
        ("Audio", "DispatchVoice", b(cfg.dispatch_voice)),
        ("Audio", "DispatchChime", b(cfg.dispatch_chime)),
        ("Audio", "DialogueVoice", b(cfg.dialogue_voice)),
        ("Audio", "PocketDispatch", "1".to_string()),
        ("Lighting", "EmergencySpill", spill.to_string()),
        ("Custody", "ResistancePercent", resist.to_string()),
        ("Callouts", "Shooting", b(cfg.callout_shooting)),
        ("Callouts", "Pursuit", b(cfg.callout_pursuit)),
        ("Callouts", "StoreAlarm", b(cfg.callout_store_alarm)),
        ("Callouts", "Medical", b(cfg.callout_medical)),
        ("Callouts", "Stabbing", b(cfg.callout_stabbing)),
    ];

    let rendered = update_ini_values(&existing, &updates);
    let tmp = ini_path.with_extension("ini.wiiz_tmp");
    fs::write(&tmp, rendered)
        .and_then(|_| fs::rename(&tmp, &ini_path))
        .map_err(|e| format!("Failed to write WiizPolice.ini: {e}"))
}

pub fn save_police_settings(port: Option<&PortInfo>, cfg: &PoliceConfig) -> Result<PoliceConfig, String> {
    let mut normalized = cfg.clone();
    normalized.language = if cfg.language.eq_ignore_ascii_case("en") {
        "en".to_string()
    } else {
        "ar".to_string()
    };
    normalized.volume = normalized.volume.min(100);
    normalized.emergency_spill = normalized.emergency_spill.min(3);
    normalized.radio_chatter = normalized.radio_chatter.min(3);
    normalized.resistance_percent = normalized.resistance_percent.min(100);

    save_police_prefs(&normalized)?;
    if let Some(p) = port {
        if p.valid && PathBuf::from(&p.mods_dir).join("WiizPolice.dll").is_file() {
            write_police_ini(p, &normalized)?;
        }
    }
    Ok(normalized)
}

/// Ensures ViceHook.dll (and xinput1_4.dll on loader ports) is present when Wiiz Police is installed standalone.
/// Never overwrites an already-present ViceHook.dll (whether standalone or VISE compat bridge).
pub fn ensure_shared_runtime_on_install(
    port: &PortInfo,
    owned_files: &mut Vec<OwnedFile>,
) -> Result<(), String> {
    let mods_dir = PathBuf::from(&port.mods_dir);
    let root_dir = PathBuf::from(&port.root_path);
    let mods_vh = mods_dir.join("ViceHook.dll");
    let root_vh = root_dir.join("ViceHook.dll");

    if !mods_vh.is_file() && !root_vh.is_file() {
        if let Ok(vh_bytes) = extract_embedded_menu_file("mods/ViceHook.dll") {
            fs::create_dir_all(&mods_dir)
                .map_err(|e| format!("Failed to create mods folder: {e}"))?;
            let tmp = mods_vh.with_extension("wiiz_tmp");
            fs::write(&tmp, &vh_bytes)
                .and_then(|_| fs::rename(&tmp, &mods_vh))
                .map_err(|e| format!("Failed to deploy shared ViceHook.dll: {e}"))?;
            owned_files.push(OwnedFile {
                archive_path: "mods/ViceHook.dll".to_string(),
                target_path: mods_vh.to_string_lossy().to_string(),
                sha256: sha256_bytes(&vh_bytes),
            });
        }
    }

    if let Some(ref loader_dir) = port.loader_dir {
        let loader_xi = Path::new(loader_dir).join("xinput1_4.dll");
        if !loader_xi.is_file() {
            if let Ok(xi_bytes) = extract_embedded_menu_file("loader/xinput1_4.dll") {
                let tmp = loader_xi.with_extension("wiiz_tmp");
                fs::write(&tmp, &xi_bytes)
                    .and_then(|_| fs::rename(&tmp, &loader_xi))
                    .map_err(|e| format!("Failed to deploy shared xinput1_4.dll: {e}"))?;
                owned_files.push(OwnedFile {
                    archive_path: "loader/xinput1_4.dll".to_string(),
                    target_path: loader_xi.to_string_lossy().to_string(),
                    sha256: sha256_bytes(&xi_bytes),
                });
            }
        }
    }

    Ok(())
}

pub fn sync_to_port_on_install(port: &PortInfo) -> Result<(), String> {
    let cfg = load_police_config();
    write_police_ini(port, &cfg)
}

/// Removes runtime logs, SQLite MDT database, and user INI created inside `mods\WiizPolice\` on clean uninstall.
pub fn cleanup_port_on_uninstall(port: &PortInfo) {
    let dir = port_police_dir(port);
    for name in [
        "WiizPolice.log",
        "WiizPolice-render.log",
        "WiizPolice-records.sqlite3",
        "WiizPolice-records.sqlite3-wal",
        "WiizPolice-records.sqlite3-shm",
        "WiizPolice.ini",
    ] {
        let p = dir.join(name);
        if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }
    let _ = fs::remove_dir(dir.join("locales"));
    let _ = fs::remove_dir(dir.join("fonts"));
    let _ = fs::remove_dir(&dir);
}

