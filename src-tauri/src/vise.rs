use crate::customize;
use crate::installer::{other_mods_protected_paths, ModStatusReport, OwnedFile, ProgressEvent, VerifyReport};
use crate::packages::{get_embedded_package, sha256_bytes, sha256_file};
use crate::port::{PortInfo, PortKind};
use crate::settings::{backups_dir, data_dir, installs_dir};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub const VISE_CORE_MOD_ID: &str = "wiiz-vise-core";
pub const HUSTLING_MOD_ID: &str = "wiiz-hustling";
pub const RENT_MOD_ID: &str = "wiiz-rent";
pub const CONTRACTOR_MOD_ID: &str = "wiiz-contractor";
pub const PANDAMART_MOD_ID: &str = "wiiz-pandamart";
pub const CHARACTER_EDITOR_MOD_ID: &str = "wiiz-character-editor";

/// All gameplay mods managed on top of the shared VISE Core runtime.
pub const VISE_GAMEPLAY_MOD_IDS: &[&str] = &[
    HUSTLING_MOD_ID,
    RENT_MOD_ID,
    CONTRACTOR_MOD_ID,
    PANDAMART_MOD_ID,
    CHARACTER_EDITOR_MOD_ID,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RentConfig {
    pub language: String,      // "ar" | "en"
    pub gang_takeovers: bool,  // default true
    pub rent_multiplier: f64,  // 1.0 | 1.5 | 2.0 | 3.0
    pub editor_enabled: bool,  // default false (avoids F8 clash with WiizCars)
}

impl Default for RentConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            gang_takeovers: true,
            rent_multiplier: 1.0,
            editor_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractorConfig {
    pub language: String,      // "ar" | "en"
    pub hud_enabled: bool,     // default true
    pub pay_to_buckme: bool,   // default true
    pub gps_route: bool,       // default true
    pub key_anywhere: String,  // default "F2"
}

impl Default for ContractorConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            hud_enabled: true,
            pay_to_buckme: true,
            gps_route: true,
            key_anywhere: "F2".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PandaMartConfig {
    pub language: String, // "ar" | "en"
}

impl Default for PandaMartConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterEditorConfig {
    pub language: String,   // "ar" | "en"
    pub editor_key: String, // "F5" | "F6" | "F7" | "F8" | "F9" | "F10" | "HOME" | "END"
    pub pad_open: String,   // "RB+RIGHT" | "LB+RIGHT" | "RB+DOWN" | "off"
    #[serde(default = "default_true")]
    pub hollow_fix: bool,   // default true (prevents missing face/head/body in story outfits)
    #[serde(default = "default_true")]
    pub ui3: bool,          // default true (modern 0.41 editor UI)
}

impl Default for CharacterEditorConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            editor_key: "F5".to_string(),
            pad_open: "RB+RIGHT".to_string(),
            hollow_fix: true,
            ui3: true,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HustlingConfig {
    pub language: String,      // "ar" | "en"
    pub key_menu: String,      // default "O" (close app / Ctrl+key toggle dealing)
    pub key_use: String,       // default "U" (select / Plug menu)
    pub key_yes: String,       // default "Y" (accept / hand over)
    pub key_no: String,        // default "N" (decline / cancel)
    pub key_later: String,     // default "H" (book for later)
    pub key_admin: String,     // default "F3" (test menu)
    pub admin_enabled: bool,   // default false
    pub wallpaper_enabled: bool, // default true
    #[serde(default = "default_true")]
    pub show_bag: bool,        // default true (backpack/duffel on back with real GTA VI straps)
}

impl Default for HustlingConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            key_menu: "O".to_string(),
            key_use: "U".to_string(),
            key_yes: "Y".to_string(),
            key_no: "N".to_string(),
            key_later: "H".to_string(),
            key_admin: "F3".to_string(),
            admin_enabled: false,
            wallpaper_enabled: true,
            show_bag: true,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViseConflictWarning {
    pub code: String,
    pub severity: String, // "info" | "warn" | "error"
    pub message_en: String,
    pub message_ar: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HustlingStateReport {
    pub status: ModStatusReport,
    pub config: HustlingConfig,
    pub vise_ready: bool,
    pub menu_key_in_use: String,
    pub conflicts: Vec<ViseConflictWarning>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ViseInstallRecord {
    mod_id: String,
    version: String,
    port_root: String,
    mods_dir: String,
    vise_root: String,
    owned_files: Vec<OwnedFile>,
    backups: HashMap<String, String>,
    #[serde(default)]
    neutralized_files: HashMap<String, String>,
    #[serde(default)]
    created_files: Vec<String>,
}

pub fn is_vise_mod(mod_id: &str) -> bool {
    VISE_GAMEPLAY_MOD_IDS.contains(&mod_id)
}

pub fn vise_root_for(port: &PortInfo) -> PathBuf {
    if let Some(ref dir) = port.loader_dir {
        PathBuf::from(dir)
    } else {
        PathBuf::from(&port.root_path)
    }
}

pub fn port_supports_vise(port: &PortInfo) -> bool {
    port.valid
        && matches!(
            port.kind,
            PortKind::Vodka
                | PortKind::Darner
                | PortKind::Whiskey
                | PortKind::Larp
                | PortKind::LarpMoreBetter
                | PortKind::Shadder
                | PortKind::Nerr
                | PortKind::Bandaid
                | PortKind::Minixs
                | PortKind::Victory
                | PortKind::Mandy
                | PortKind::Kelvaroq
                | PortKind::Custom
        )
}

fn record_path_for(port: &PortInfo, mod_id: &str) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{}__{mod_id}.json", port.port_key)))
}

fn load_record(port: &PortInfo, mod_id: &str) -> Option<ViseInstallRecord> {
    let path = record_path_for(port, mod_id).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<ViseInstallRecord>(&raw).ok()
}

fn save_record(port: &PortInfo, rec: &ViseInstallRecord) -> Result<(), String> {
    let path = record_path_for(port, &rec.mod_id)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(rec)
        .map_err(|e| format!("Failed to serialize VISE record: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write VISE record: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to commit VISE record: {e}"))?;
    Ok(())
}

fn hustling_prefs_path() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("hustling_prefs.json"))
}

pub fn load_hustling_config() -> HustlingConfig {
    let Ok(path) = hustling_prefs_path() else {
        return HustlingConfig::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return HustlingConfig::default();
    };
    serde_json::from_str::<HustlingConfig>(&raw).unwrap_or_default()
}

pub fn save_hustling_prefs(cfg: &HustlingConfig) -> Result<(), String> {
    let path = hustling_prefs_path()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize hustling prefs: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write hustling prefs: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save hustling prefs: {e}"))?;
    Ok(())
}

pub fn key_name_to_vk(name: &str) -> u32 {
    let up = name.trim().to_ascii_uppercase();
    if up.len() == 1 {
        let b = up.as_bytes()[0];
        if (b'A'..=b'Z').contains(&b) || (b'0'..=b'9').contains(&b) {
            return b as u32;
        }
    }
    match up.as_str() {
        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,
        "SPACE" => 0x20,
        "TAB" => 0x09,
        "ENTER" => 0x0D,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "BACKSPACE" => 0x08,
        _ => 0x4F, // safe fallback: O
    }
}

pub fn render_hustling_cfg_luau(cfg: &HustlingConfig) -> String {
    let lang = if cfg.language.eq_ignore_ascii_case("en") {
        "en"
    } else {
        "ar"
    };
    let key_menu = key_name_to_vk(&cfg.key_menu);
    let key_use = key_name_to_vk(&cfg.key_use);
    let key_yes = key_name_to_vk(&cfg.key_yes);
    let key_no = key_name_to_vk(&cfg.key_no);
    let key_later = key_name_to_vk(&cfg.key_later);
    let key_admin = key_name_to_vk(&cfg.key_admin);
    let admin = if cfg.admin_enabled { "true" } else { "false" };
    let wallpaper = if cfg.wallpaper_enabled { "true" } else { "false" };
    let show_bag = if cfg.show_bag { "true" } else { "false" };

    format!(
        "-- Managed by Wiiz Launcher (live hot-reloadable)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\tkey_menu = 0x{key_menu:02X},\n\
\tkey_back = 0x{key_menu:02X},\n\
\tkey_dealing = 0x{key_menu:02X},\n\
\tkey_use = 0x{key_use:02X},\n\
\tkey_yes = 0x{key_yes:02X},\n\
\tkey_no = 0x{key_no:02X},\n\
\tkey_later = 0x{key_later:02X},\n\
\tkey_admin = 0x{key_admin:02X},\n\
\tadmin = {admin},\n\
\twallpaper = {wallpaper},\n\
\tshow_bag = {show_bag},\n\
}}\n"
    )
}

pub fn write_hustling_cfg(port: &PortInfo, cfg: &HustlingConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir)
        .map_err(|e| format!("Failed to create scripts/lib folder: {e}"))?;
    let cfg_path = lib_dir.join("wiiz_hustling_cfg.luau");
    fs::write(&cfg_path, render_hustling_cfg_luau(cfg))
        .map_err(|e| format!("Failed to write wiiz_hustling_cfg.luau: {e}"))?;
    Ok(cfg_path)
}

fn load_json_prefs<T: serde::de::DeserializeOwned + Default>(filename: &str) -> T {
    let Ok(dir) = data_dir() else {
        return T::default();
    };
    let Ok(raw) = fs::read_to_string(dir.join(filename)) else {
        return T::default();
    };
    serde_json::from_str::<T>(&raw).unwrap_or_default()
}

fn save_json_prefs<T: Serialize>(filename: &str, val: &T) -> Result<(), String> {
    let path = data_dir()?.join(filename);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(val)
        .map_err(|e| format!("Failed to serialize {filename}: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write {filename}: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save {filename}: {e}"))?;
    Ok(())
}

pub fn load_rent_config() -> RentConfig {
    load_json_prefs("rent_prefs.json")
}
pub fn load_contractor_config() -> ContractorConfig {
    load_json_prefs("contractor_prefs.json")
}
pub fn load_pandamart_config() -> PandaMartConfig {
    load_json_prefs("pandamart_prefs.json")
}
pub fn load_character_editor_config() -> CharacterEditorConfig {
    load_json_prefs("character_editor_prefs.json")
}

pub fn character_editor_ini_path(port: &PortInfo) -> PathBuf {
    vise_root_for(port).join("plugins").join("modmee.ini")
}

/// Updates `<vise_root>/plugins/modmee.ini` preserving any user-tuned lines while keeping
/// language, hotkeys, story-outfit protection (`hollow_fix`), UI layout (`ui3`), and `game_dir` in sync.
pub fn write_character_editor_ini(
    port: &PortInfo,
    cfg: &CharacterEditorConfig,
) -> Result<PathBuf, String> {
    let plugins_dir = vise_root_for(port).join("plugins");
    fs::create_dir_all(&plugins_dir)
        .map_err(|e| format!("Failed to create plugins directory: {e}"))?;
    let ini_path = plugins_dir.join("modmee.ini");

    let lang = if cfg.language.eq_ignore_ascii_case("en") {
        "en"
    } else {
        "ar"
    };
    let editor_key = {
        let up = cfg.editor_key.trim().to_ascii_uppercase();
        if matches!(
            up.as_str(),
            "F1" | "F2"
                | "F3"
                | "F4"
                | "F5"
                | "F6"
                | "F7"
                | "F8"
                | "F9"
                | "F10"
                | "F11"
                | "F12"
                | "HOME"
                | "END"
                | "PAUSE"
                | "SCROLLLOCK"
        ) {
            up
        } else {
            "F5".to_string()
        }
    };
    let pad_open = {
        let v = cfg.pad_open.trim();
        if v.eq_ignore_ascii_case("off") {
            "off".to_string()
        } else if v.is_empty() {
            "RB+RIGHT".to_string()
        } else {
            v.to_ascii_uppercase()
        }
    };
    let hollow = if cfg.hollow_fix { "1" } else { "0" };
    let ui3 = if cfg.ui3 { "1" } else { "0" };
    let game_dir = port.root_path.trim().to_string();

    let mut managed: Vec<(&str, String)> = vec![
        ("language", lang.to_string()),
        ("editor_key", editor_key),
        ("pad_open", pad_open),
        ("hollow_fix", hollow.to_string()),
        ("ui3", ui3.to_string()),
    ];
    if port.kind != PortKind::Darner {
        managed.push(("game_dir", game_dir));
    }

    let existing = fs::read_to_string(&ini_path).unwrap_or_default();
    let mut lines: Vec<String> = if existing.trim().is_empty() {
        vec!["# Managed by Wiiz Launcher (Character Editor)".to_string()]
    } else {
        existing
            .replace("\r\n", "\n")
            .lines()
            .map(|l| l.to_string())
            .collect()
    };

    for (key, val) in &managed {
        let mut updated = false;
        for line in lines.iter_mut() {
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
                continue;
            }
            if let Some((k, _)) = t.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    *line = format!("{key}={val}");
                    updated = true;
                    break;
                }
            }
        }
        if !updated {
            lines.push(format!("{key}={val}"));
        }
    }

    let rendered = format!("{}\n", lines.join("\n"));
    let tmp = ini_path.with_extension("ini.wiiz_tmp");
    fs::write(&tmp, rendered)
        .and_then(|_| fs::rename(&tmp, &ini_path))
        .map_err(|e| format!("Failed to write plugins/modmee.ini: {e}"))?;
    Ok(ini_path)
}

pub fn save_character_editor_settings(
    port: Option<&PortInfo>,
    cfg: &CharacterEditorConfig,
) -> Result<CharacterEditorConfig, String> {
    let mut norm = cfg.clone();
    norm.language = if cfg.language.eq_ignore_ascii_case("en") {
        "en".to_string()
    } else {
        "ar".to_string()
    };
    save_json_prefs("character_editor_prefs.json", &norm)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, CHARACTER_EDITOR_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_character_editor_ini(p, &norm)?;
            }
        }
    }
    Ok(norm)
}

pub fn write_rent_cfg(port: &PortInfo, cfg: &RentConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lang = if cfg.language.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let mult = cfg.rent_multiplier.clamp(0.5, 5.0);
    let lua = format!(
        "-- Managed by Wiiz Launcher (Rent Mod settings)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\tgang_takeovers = {},\n\
\trent_multiplier = {mult:.2},\n\
\teditor_enabled = {},\n\
}}\n",
        cfg.gang_takeovers, cfg.editor_enabled
    );
    let p = lib_dir.join("wiiz_rent_cfg.luau");
    fs::write(&p, lua).map_err(|e| format!("Failed to write wiiz_rent_cfg.luau: {e}"))?;
    Ok(p)
}

pub fn write_contractor_cfg(port: &PortInfo, cfg: &ContractorConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lang = if cfg.language.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let vk = key_name_to_vk(&cfg.key_anywhere);
    let lua = format!(
        "-- Managed by Wiiz Launcher (The Contractor settings)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\thud = {},\n\
\tpay_to_buckme = {},\n\
\troute = {},\n\
\tkey_anywhere = 0x{vk:02X},\n\
}}\n",
        cfg.hud_enabled, cfg.pay_to_buckme, cfg.gps_route
    );
    let p = lib_dir.join("wiiz_contractor_cfg.luau");
    fs::write(&p, lua).map_err(|e| format!("Failed to write wiiz_contractor_cfg.luau: {e}"))?;
    Ok(p)
}

pub fn apply_pandamart_cfg(port: &PortInfo, cfg: &PandaMartConfig) -> Result<(), String> {
    let plugins_dir = vise_root_for(port).join("plugins");
    let lang_dir = plugins_dir.join("lang");
    fs::create_dir_all(&lang_dir).map_err(|e| format!("Failed to create plugins/lang: {e}"))?;
    let ini_path = plugins_dir.join("phonemod.ini");
    fs::write(
        &ini_path,
        "# Managed by Wiiz Launcher (Haraj & IKEA v8)\nLARP_PANDAMART_LANG=en-US\n",
    )
    .map_err(|e| format!("Failed to write plugins/phonemod.ini: {e}"))?;
    // Remove legacy DLL versions from mods/ so only the v8 plugin in plugins/phonemod.asi is ever loaded.
    // Never touch mods/phonemod-saves (v8 reads existing saves there automatically).
    let mods_dir = Path::new(&port.mods_dir);
    for old_file in [
        "phonemod-v6.5.dll",
        "phonemod-v6.6.dll",
        "phonemod-v6.7.dll",
        "phonemod-v7.dll",
        "phonemod.ini",
    ] {
        let p = mods_dir.join(old_file);
        if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }

    let active_tsv = lang_dir.join("en-US.tsv");
    let ar_tpl = lang_dir.join("wiiz_ar.tsv");
    if cfg.language.eq_ignore_ascii_case("en") {
        if active_tsv.is_file() {
            let _ = fs::remove_file(&active_tsv);
        }
    } else if ar_tpl.is_file() {
        fs::copy(&ar_tpl, &active_tsv)
            .map_err(|e| format!("Failed to enable Haraj Arabic catalog: {e}"))?;
    }
    Ok(())
}

pub fn save_rent_settings(port: Option<&PortInfo>, cfg: &RentConfig) -> Result<RentConfig, String> {
    save_json_prefs("rent_prefs.json", cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, RENT_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_rent_cfg(p, cfg)?;
            }
        }
    }
    Ok(cfg.clone())
}

pub fn save_contractor_settings(
    port: Option<&PortInfo>,
    cfg: &ContractorConfig,
) -> Result<ContractorConfig, String> {
    save_json_prefs("contractor_prefs.json", cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, CONTRACTOR_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_contractor_cfg(p, cfg)?;
            }
        }
    }
    Ok(cfg.clone())
}

pub fn save_pandamart_settings(
    port: Option<&PortInfo>,
    cfg: &PandaMartConfig,
) -> Result<PandaMartConfig, String> {
    save_json_prefs("pandamart_prefs.json", cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, PANDAMART_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                apply_pandamart_cfg(p, cfg)?;
            }
        }
    }
    Ok(cfg.clone())
}

fn is_mutable_config_file(archive_path: &str) -> bool {
    archive_path.ends_with("_cfg.luau")
        || archive_path.eq_ignore_ascii_case("plugins/phonemod.ini")
        || archive_path.eq_ignore_ascii_case("plugins/lang/en-US.tsv")
        || archive_path.eq_ignore_ascii_case("mods/phonemod.ini")
        || archive_path.eq_ignore_ascii_case("mods/lang/en-US.tsv")
        || archive_path.eq_ignore_ascii_case("plugins/modmee.ini")
}

fn safe_join(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let mut out = base.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => out.push(part),
            _ => return Err(format!("Unsafe archive path: {rel}")),
        }
    }
    Ok(out)
}

fn map_vise_target(port: &PortInfo, archive_path: &str) -> Result<PathBuf, String> {
    if let Some(rest) = archive_path.strip_prefix("mods/") {
        return safe_join(Path::new(&port.mods_dir), rest);
    }
    safe_join(&vise_root_for(port), archive_path)
}

fn backup_file_once(
    backup_root: &Path,
    target: &Path,
    rel_tag: &str,
    backups: &mut HashMap<String, String>,
) -> Result<(), String> {
    let key = target.to_string_lossy().to_string();
    if backups.contains_key(&key) || !target.is_file() {
        return Ok(());
    }
    let safe_name = rel_tag.replace(['/', '\\', ':'], "__");
    let bak = backup_root.join(safe_name);
    if let Some(parent) = bak.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create backup dir: {e}"))?;
    }
    fs::copy(target, &bak)
        .map_err(|e| format!("Failed to back up {}: {e}", target.display()))?;
    backups.insert(key, bak.to_string_lossy().to_string());
    Ok(())
}

fn write_merged_vise_ini(
    port: &PortInfo,
    backup_root: &Path,
    backups: &mut HashMap<String, String>,
    created_files: &mut Vec<String>,
) -> Result<(), String> {
    let ini_path = vise_root_for(port).join("vise.ini");
    let key = ini_path.to_string_lossy().to_string();
    if ini_path.is_file() {
        backup_file_once(backup_root, &ini_path, "vise.ini", backups)?;
    } else if !created_files.iter().any(|p| p.eq_ignore_ascii_case(&key)) {
        created_files.push(key);
    }

    // Unified settings compatible with all Wiiz VISE mods (overlay ON for Arabic & HUD,
    // max_source_bytes raised for large scripts, live Luau watch ON for instant Wiiz customize).
    let content = "\
# Managed by Wiiz Launcher — unified VISE runtime config\n\
[vise]\n\
tick_hz = 60\n\
game_tick = frame\n\
log_level = info\n\
enable_overlay = true\n\
enable_luau_watch = true\n\
max_source_bytes = 262144\n";

    fs::write(&ini_path, content).map_err(|e| format!("Failed to write vise.ini: {e}"))?;
    Ok(())
}

/// Ensures the shared Arabic-enabled VISE Core runtime is installed cleanly alongside
/// WiizMenu / WiizArabic / DLSS 5 / WiizCars with zero loader clashes.
pub fn ensure_vise_core_installed(port: &PortInfo) -> Result<(), String> {
    if !port_supports_vise(port) {
        return Err("Selected port does not support VISE script mods.".to_string());
    }
    let pkg = get_embedded_package(VISE_CORE_MOD_ID)?;
    let existing = load_record(port, VISE_CORE_MOD_ID);
    let vise_root = vise_root_for(port);
    let backup_root = backups_dir(&format!("{}__{VISE_CORE_MOD_ID}", port.port_key))?;
    let protected = other_mods_protected_paths(port, VISE_CORE_MOD_ID);

    let mut backups = existing
        .as_ref()
        .map(|r| r.backups.clone())
        .unwrap_or_default();
    let mut neutralized = existing
        .as_ref()
        .map(|r| r.neutralized_files.clone())
        .unwrap_or_default();
    let mut created_files = existing
        .as_ref()
        .map(|r| r.created_files.clone())
        .unwrap_or_default();
    let previously_owned: HashSet<String> = existing
        .as_ref()
        .map(|r| {
            r.owned_files
                .iter()
                .map(|o| o.target_path.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();

    let mut archive = zip::ZipArchive::new(Cursor::new(pkg.payload_zip.as_ref()))
        .map_err(|e| format!("Corrupted embedded VISE core archive: {e}"))?;
    let mut owned_files = Vec::with_capacity(pkg.manifest.files.len());

    for entry in &pkg.manifest.files {
        let target = map_vise_target(port, &entry.archive_path)?;
        let target_key = target.to_string_lossy().to_string();
        let target_lc = target_key.to_ascii_lowercase();

        // CRITICAL COEXISTENCE RULE:
        // - On native-mods ports (`loader_dir.is_none()`, e.g. Darner / Victory / MiniXS / SHADDER),
        //   `mods/ViseLoader.dll` is loaded natively by the port, so NEVER drop `xinput1_4.dll`.
        // - If `xinput1_4.dll` already exists on disk and is NOT owned by VISE (for example,
        //   owned by WiizMenu / WiizArabic ViceHook loader), NEVER overwrite it!
        if entry.archive_path.eq_ignore_ascii_case("xinput1_4.dll")
            && (port.loader_dir.is_none()
                || protected.contains(&target_lc)
                || (target.is_file() && !previously_owned.contains(&target_lc)))
        {
            continue;
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create folder {}: {e}", parent.display()))?;
        }

        let mut zf = archive
            .by_name(&entry.archive_path)
            .map_err(|_| format!("Missing {} in VISE core archive", entry.archive_path))?;
        let mut bytes = Vec::with_capacity(zf.size() as usize);
        zf.read_to_end(&mut bytes)
            .map_err(|e| format!("Failed reading {}: {e}", entry.archive_path))?;

        let digest = sha256_bytes(&bytes);
        if !digest.eq_ignore_ascii_case(&entry.sha256) {
            return Err(format!("Checksum mismatch for VISE file {}", entry.archive_path));
        }

        if target.is_file() && !previously_owned.contains(&target_lc) {
            backup_file_once(&backup_root, &target, &entry.archive_path, &mut backups)?;
        }

        fs::write(&target, &bytes)
            .map_err(|e| format!("Failed to write {}: {e}", target.display()))?;

        owned_files.push(OwnedFile {
            archive_path: entry.archive_path.clone(),
            target_path: target_key,
            sha256: digest,
        });
    }

    // Automatically neutralize known conflicting VISE plugins if the user had installed
    // stock VISE manually earlier:
    // - `plugins/vise-mnk.asi`: creates a fake virtual controller that breaks real gamepads in VICEHUSTLING.
    // - `plugins/vise-menu.asi`: VISE's built-in trainer menu that conflicts with Wiiz Menu.
    for bad_rel in ["plugins/vise-mnk.asi", "plugins/vise-menu.asi"] {
        let bad_path = vise_root.join(bad_rel);
        if bad_path.is_file() {
            let key = bad_path.to_string_lossy().to_string();
            let bak = backup_root.join(format!(
                "neutralized__{}",
                bad_rel.replace(['/', '\\'], "__")
            ));
            if let Some(parent) = bak.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if !bak.is_file() {
                let _ = fs::copy(&bad_path, &bak);
            }
            if fs::remove_file(&bad_path).is_ok() {
                neutralized.insert(key, bak.to_string_lossy().to_string());
            }
        }
    }

    write_merged_vise_ini(port, &backup_root, &mut backups, &mut created_files)?;

    // For Darner: ensure `DARNER_MODS=1` in `%LOCALAPPDATA%\darner\darner-settings.txt`
    // so `mods/ViseLoader.dll` loads even if the user installs VISE mods without WiizMenu.
    if port.kind == PortKind::Darner {
        if let Some(ref home) = port.darner_home {
            let mut created_ds: Option<String> = None;
            crate::installer::enable_darner_mods(
                Path::new(home),
                &backup_root,
                &mut backups,
                &mut created_ds,
            )?;
            if let Some(ds_path) = created_ds {
                if !created_files.iter().any(|p| p.eq_ignore_ascii_case(&ds_path)) {
                    created_files.push(ds_path);
                }
            }
        }
    }

    let rec = ViseInstallRecord {
        mod_id: VISE_CORE_MOD_ID.to_string(),
        version: pkg.manifest.version,
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        vise_root: vise_root.to_string_lossy().to_string(),
        owned_files,
        backups,
        neutralized_files: neutralized,
        created_files,
    };
    save_record(port, &rec)?;
    Ok(())
}

fn any_other_vise_mod_installed(port: &PortInfo, exclude_mod_id: &str) -> bool {
    VISE_GAMEPLAY_MOD_IDS
        .iter()
        .filter(|&&id| id != exclude_mod_id)
        .any(|&id| load_record(port, id).is_some())
}

fn prune_empty_dirs(paths: &[PathBuf], stop_root: &Path) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for p in paths {
        let Some(mut cur) = p.parent() else {
            continue;
        };
        while cur != stop_root && cur.starts_with(stop_root) {
            dirs.push(cur.to_path_buf());
            match cur.parent() {
                Some(next) => cur = next,
                None => break,
            }
        }
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    dirs.dedup();
    for d in dirs {
        if let Ok(mut it) = fs::read_dir(&d) {
            if it.next().is_none() {
                let _ = fs::remove_dir(&d);
            }
        }
    }
}

fn uninstall_vise_core_if_unused(port: &PortInfo, exclude_mod_id: &str) -> Result<(), String> {
    if any_other_vise_mod_installed(port, exclude_mod_id) {
        return Ok(());
    }
    let Some(rec) = load_record(port, VISE_CORE_MOD_ID) else {
        return Ok(());
    };
    let protected = other_mods_protected_paths(port, VISE_CORE_MOD_ID);
    let mut touched = Vec::new();

    for owned in &rec.owned_files {
        let tp = PathBuf::from(&owned.target_path);
        let lc = owned.target_path.to_ascii_lowercase();
        if protected.contains(&lc) {
            continue;
        }
        if let Some(bak) = rec.backups.get(&owned.target_path) {
            let bp = Path::new(bak);
            if bp.is_file() {
                if let Some(parent) = tp.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::copy(bp, &tp);
                let _ = fs::remove_file(bp);
                continue;
            }
        }
        if tp.is_file() {
            let _ = fs::remove_file(&tp);
            touched.push(tp);
        }
    }

    // Restore vise.ini backup or remove Wiiz-created vise.ini
    let ini_path = PathBuf::from(&rec.vise_root).join("vise.ini");
    let ini_key = ini_path.to_string_lossy().to_string();
    if let Some(bak) = rec.backups.get(&ini_key) {
        let bp = Path::new(bak);
        if bp.is_file() {
            let _ = fs::copy(bp, &ini_path);
            let _ = fs::remove_file(bp);
        }
    } else if rec
        .created_files
        .iter()
        .any(|p| p.eq_ignore_ascii_case(&ini_key))
        && ini_path.is_file()
    {
        let _ = fs::remove_file(&ini_path);
        touched.push(ini_path);
    }

    // Restore any neutralized files (e.g. pre-existing user vise-mnk.asi / vise-menu.asi)
    for (orig, bak) in &rec.neutralized_files {
        let bp = Path::new(bak);
        let op = Path::new(orig);
        if bp.is_file() && !op.is_file() {
            if let Some(parent) = op.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(bp, op);
            let _ = fs::remove_file(bp);
        }
    }

    prune_empty_dirs(&touched, Path::new(&rec.vise_root));
    if let Ok(rp) = record_path_for(port, VISE_CORE_MOD_ID) {
        let _ = fs::remove_file(rp);
    }
    if let Ok(bdir) = backups_dir(&format!("{}__{VISE_CORE_MOD_ID}", port.port_key)) {
        let _ = fs::remove_dir_all(bdir);
    }
    Ok(())
}

pub fn inspect_vise_mod_status(port: &PortInfo, mod_id: &str) -> Result<ModStatusReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let rec = load_record(port, mod_id);
    let mut total = 0usize;
    let mut present = 0usize;
    for entry in &pkg.manifest.files {
        if is_mutable_config_file(&entry.archive_path) {
            continue;
        }
        total += 1;
        if let Ok(target) = map_vise_target(port, &entry.archive_path) {
            if target.is_file() {
                present += 1;
            }
        }
    }

    let core_ready = vise_root_for(port).join("vise_core.dll").is_file()
        && vise_root_for(port)
            .join("plugins")
            .join("vise-luau.asi")
            .is_file();

    let mut status = if present == 0 && rec.is_none() {
        "not_installed"
    } else if present == 0 {
        "not_installed"
    } else if present == total && core_ready {
        "installed"
    } else {
        "broken"
    };

    let core_outdated = load_record(port, VISE_CORE_MOD_ID)
        .zip(get_embedded_package(VISE_CORE_MOD_ID).ok())
        .is_some_and(|(r, p)| r.version != p.manifest.version);

    if status == "installed"
        && (rec
            .as_ref()
            .is_some_and(|r| r.version != pkg.manifest.version)
            || core_outdated)
    {
        status = "update_available";
    }

    Ok(ModStatusReport {
        mod_id: mod_id.to_string(),
        status: status.to_string(),
        installed_version: if status == "not_installed" {
            None
        } else {
            Some(
                rec.as_ref()
                    .map(|r| r.version.clone())
                    .unwrap_or_else(|| pkg.manifest.version.clone()),
            )
        },
        managed_by_wiiz: rec.is_some(),
        file_count: total,
        present_count: if status == "not_installed" { 0 } else { present },
    })
}

pub fn verify_vise_mod(port: &PortInfo, mod_id: &str) -> Result<VerifyReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let mut total = 0usize;
    let mut ok = 0usize;
    let mut missing = 0usize;
    let mut modified = 0usize;

    for entry in &pkg.manifest.files {
        if is_mutable_config_file(&entry.archive_path) {
            continue;
        }
        total += 1;
        let target = map_vise_target(port, &entry.archive_path)?;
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

pub fn detect_hustling_conflicts(port: &PortInfo, cfg: &HustlingConfig) -> Vec<ViseConflictWarning> {
    let mut out = Vec::new();
    if !port_supports_vise(port) {
        out.push(ViseConflictWarning {
            code: "unsupported_port".to_string(),
            severity: "error".to_string(),
            message_en: "This port layout does not support VISE script mods. Use VODKA, Darner, WHISKEY, LARP, or VICTORY.".to_string(),
            message_ar: "هذا البورت لا يدعم محرك VISE. استخدم VODKA أو Darner أو WHISKEY أو LARP أو VICTORY.".to_string(),
        });
    }

    let menu_cfg = customize::load_menu_config(port);
    let menu_key = menu_cfg.menu_key.trim().to_ascii_uppercase();
    let keys = [
        ("keyMenu", &cfg.key_menu),
        ("keyUse", &cfg.key_use),
        ("keyYes", &cfg.key_yes),
        ("keyNo", &cfg.key_no),
        ("keyLater", &cfg.key_later),
        ("keyAdmin", &cfg.key_admin),
    ];

    for (_, val) in &keys {
        let k = val.trim().to_ascii_uppercase();
        if k == menu_key {
            out.push(ViseConflictWarning {
                code: "menu_key_conflict".to_string(),
                severity: "warn".to_string(),
                message_en: format!("Key {k} matches Wiiz Menu's open key ({menu_key}). Change one of them to avoid overlap."),
                message_ar: format!("الزر {k} مطابق لزر فتح المنيو ({menu_key}). غيّر أحدهما لتجنب التعارض."),
            });
            break;
        }
        if k == "INSERT" {
            out.push(ViseConflictWarning {
                code: "dlss5_key_conflict".to_string(),
                severity: "warn".to_string(),
                message_en: "Key Insert is used by DLSS 5 overlay. Pick another key to avoid overlap.".to_string(),
                message_ar: "زر Insert مستخدم لفتح قائمة DLSS 5. اختر زراً آخر لتجنب التعارض.".to_string(),
            });
            break;
        }
    }

    // Check if user manually dropped vise-mnk.asi
    let mnk = vise_root_for(port).join("plugins").join("vise-mnk.asi");
    if mnk.is_file() {
        out.push(ViseConflictWarning {
            code: "vise_mnk_detected".to_string(),
            severity: "info".to_string(),
            message_en: "Found plugins/vise-mnk.asi (virtual gamepad plugin that breaks real controllers). Wiiz will safely disable it on install.".to_string(),
            message_ar: "تم رصد ملف vise-mnk.asi (إضافة الكنترولر الوهمي التي تعطل اليد الحقيقية). سيقوم Wiiz بتعطيلها تلقائياً عند التثبيت.".to_string(),
        });
    }

    out
}

pub fn get_hustling_state(port: Option<&PortInfo>) -> HustlingStateReport {
    let cfg = load_hustling_config();
    if let Some(p) = port {
        let status = inspect_vise_mod_status(p, HUSTLING_MOD_ID).unwrap_or(ModStatusReport {
            mod_id: HUSTLING_MOD_ID.to_string(),
            status: "not_installed".to_string(),
            installed_version: None,
            managed_by_wiiz: false,
            file_count: 0,
            present_count: 0,
        });
        let vise_ready = vise_root_for(p).join("vise_core.dll").is_file()
            && vise_root_for(p).join("plugins").join("vise-luau.asi").is_file();
        let menu_key = customize::load_menu_config(p).menu_key;
        let conflicts = detect_hustling_conflicts(p, &cfg);
        HustlingStateReport {
            status,
            config: cfg,
            vise_ready,
            menu_key_in_use: menu_key,
            conflicts,
        }
    } else {
        HustlingStateReport {
            status: ModStatusReport {
                mod_id: HUSTLING_MOD_ID.to_string(),
                status: "not_installed".to_string(),
                installed_version: None,
                managed_by_wiiz: false,
                file_count: 0,
                present_count: 0,
            },
            config: cfg,
            vise_ready: false,
            menu_key_in_use: "F4".to_string(),
            conflicts: Vec::new(),
        }
    }
}

pub fn save_hustling_settings(
    port: Option<&PortInfo>,
    cfg: &HustlingConfig,
) -> Result<HustlingStateReport, String> {
    save_hustling_prefs(cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, HUSTLING_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                let _ = write_hustling_cfg(p, cfg)?;
            }
        }
    }
    Ok(get_hustling_state(port))
}

pub fn install_vise_mod(
    app: Option<&AppHandle>,
    port: &PortInfo,
    mod_id: &str,
) -> Result<ModStatusReport, String> {
    if !port_supports_vise(port) {
        return Err("Selected port does not support VISE script mods.".to_string());
    }

    // Step 1: Ensure shared VISE Core + Arabic engine is installed cleanly first.
    ensure_vise_core_installed(port)?;

    let pkg = get_embedded_package(mod_id)?;
    let existing = load_record(port, mod_id);
    let backup_root = backups_dir(&format!("{}__{mod_id}", port.port_key))?;
    let mut backups = existing
        .as_ref()
        .map(|r| r.backups.clone())
        .unwrap_or_default();
    let mut created_files = existing
        .as_ref()
        .map(|r| r.created_files.clone())
        .unwrap_or_default();
    let previously_owned: HashSet<String> = existing
        .as_ref()
        .map(|r| {
            r.owned_files
                .iter()
                .map(|o| o.target_path.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();

    let mut archive = zip::ZipArchive::new(Cursor::new(pkg.payload_zip.as_ref()))
        .map_err(|e| format!("Corrupted embedded archive for {mod_id}: {e}"))?;

    let total = pkg.manifest.files.len().max(1);
    let mut owned_files = Vec::with_capacity(pkg.manifest.files.len());
    let mut written_this_run: Vec<PathBuf> = Vec::new();
    let mut session_backups: HashMap<String, String> = HashMap::new();

    for (idx, entry) in pkg.manifest.files.iter().enumerate() {
        let target = map_vise_target(port, &entry.archive_path)?;
        let target_key = target.to_string_lossy().to_string();
        let target_lc = target_key.to_ascii_lowercase();

        let write_result: Result<String, String> = (|| {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create dir {}: {e}", parent.display()))?;
            }
            let mut zf = archive
                .by_name(&entry.archive_path)
                .map_err(|_| format!("Missing {} in {mod_id} package", entry.archive_path))?;
            let mut bytes = Vec::with_capacity(zf.size() as usize);
            zf.read_to_end(&mut bytes)
                .map_err(|e| format!("Failed reading {}: {e}", entry.archive_path))?;
            let digest = sha256_bytes(&bytes);
            if !digest.eq_ignore_ascii_case(&entry.sha256) {
                return Err(format!("Checksum mismatch on {}", entry.archive_path));
            }
            if target.is_file() && !previously_owned.contains(&target_lc) {
                let had_backup = backups.contains_key(&target_key);
                backup_file_once(&backup_root, &target, &entry.archive_path, &mut backups)?;
                if !had_backup {
                    if let Some(b) = backups.get(&target_key) {
                        session_backups.insert(target_key.clone(), b.clone());
                    }
                }
            }
            fs::write(&target, &bytes)
                .map_err(|e| format!("Failed writing {}: {e}", target.display()))?;
            Ok(digest)
        })();

        match write_result {
            Ok(digest) => {
                written_this_run.push(target);
                owned_files.push(OwnedFile {
                    archive_path: entry.archive_path.clone(),
                    target_path: target_key,
                    sha256: digest,
                });
            }
            Err(err) => {
                // Rollback partial install cleanly
                for tp in written_this_run.iter().rev() {
                    let k = tp.to_string_lossy().to_string();
                    if let Some(bak) = session_backups.get(&k) {
                        let bp = Path::new(bak);
                        if bp.is_file() {
                            let _ = fs::copy(bp, tp);
                            let _ = fs::remove_file(bp);
                        }
                    } else if !previously_owned.contains(&k.to_ascii_lowercase()) {
                        let _ = fs::remove_file(tp);
                    }
                }
                let _ = uninstall_vise_core_if_unused(port, mod_id);
                return Err(err);
            }
        }

        if let Some(handle) = app {
            let pct = (((idx + 1) * 100) / total).min(100) as u8;
            let _ = handle.emit(
                "wiiz://progress",
                ProgressEvent {
                    mod_id: mod_id.to_string(),
                    percent: pct,
                    current: idx + 1,
                    total,
                },
            );
        }
    }

    // Write live mod configuration (language + hotkeys + options)
    match mod_id {
        HUSTLING_MOD_ID => {
            let cfg = load_hustling_config();
            let cfg_path = write_hustling_cfg(port, &cfg)?;
            let cfg_key = cfg_path.to_string_lossy().to_string();
            if !created_files.iter().any(|p| p.eq_ignore_ascii_case(&cfg_key)) {
                created_files.push(cfg_key);
            }
        }
        RENT_MOD_ID => {
            let cfg = load_rent_config();
            let _ = write_rent_cfg(port, &cfg)?;
        }
        CONTRACTOR_MOD_ID => {
            let cfg = load_contractor_config();
            let _ = write_contractor_cfg(port, &cfg)?;
        }
        PANDAMART_MOD_ID => {
            let cfg = load_pandamart_config();
            apply_pandamart_cfg(port, &cfg)?;
        }
        CHARACTER_EDITOR_MOD_ID => {
            let cfg = load_character_editor_config();
            let ini_path = character_editor_ini_path(port);
            let ini_key = ini_path.to_string_lossy().to_string();
            let already_created = created_files
                .iter()
                .any(|p| p.eq_ignore_ascii_case(&ini_key));
            let existed = ini_path.is_file();
            if existed && !already_created {
                backup_file_once(&backup_root, &ini_path, "plugins/modmee.ini", &mut backups)?;
            }
            let _ = write_character_editor_ini(port, &cfg)?;
            if !existed && !already_created {
                created_files.push(ini_key);
            }
        }
        _ => {}
    }

    let rec = ViseInstallRecord {
        mod_id: mod_id.to_string(),
        version: pkg.manifest.version,
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        vise_root: vise_root_for(port).to_string_lossy().to_string(),
        owned_files,
        backups,
        neutralized_files: HashMap::new(),
        created_files,
    };
    save_record(port, &rec)?;
    let _ = sync_phone_folder_cfg(port);

    inspect_vise_mod_status(port, mod_id)
}

/// Keeps `scripts/lib/wiiz_folder_cfg.luau` in sync with whichever Wiiz phone-app mods
/// are currently installed, enabling the iPhone-style "تطبيقات ويز" folder whenever 2+
/// phone apps are active (so ZERO VISE pager clutter ever appears on the 16-slot phone!).
pub fn sync_phone_folder_cfg(port: &PortInfo) -> Result<(), String> {
    if load_record(port, VISE_CORE_MOD_ID).is_none() {
        return Ok(());
    }
    let has_hustling = load_record(port, HUSTLING_MOD_ID).is_some();
    let has_contractor = load_record(port, CONTRACTOR_MOD_ID).is_some();
    let has_rent = load_record(port, RENT_MOD_ID).is_some();
    let has_pandamart = load_record(port, PANDAMART_MOD_ID).is_some();
    let total_apps = (has_hustling as u32)
        + (has_contractor as u32)
        + (has_rent as u32)
        + if has_pandamart { 2 } else { 0 };
    let enabled = total_apps >= 2;
    let locale = crate::settings::load_settings().locale;
    let lang = if locale.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lua = format!(
        "-- Managed automatically by Wiiz Launcher (iPhone-style Phone Folder)\n\
return {{\n\
\tenabled = {enabled},\n\
\tlang = \"{lang}\",\n\
\thustling = {has_hustling},\n\
\tcontractor = {has_contractor},\n\
\trent = {has_rent},\n\
\tpandamart = {has_pandamart},\n\
}}\n"
    );
    fs::write(lib_dir.join("wiiz_folder_cfg.luau"), lua)
        .map_err(|e| format!("Failed to write wiiz_folder_cfg.luau: {e}"))?;
    Ok(())
}

pub fn uninstall_vise_mod(port: &PortInfo, mod_id: &str) -> Result<ModStatusReport, String> {
    let protected = other_mods_protected_paths(port, mod_id);
    let rec = load_record(port, mod_id);
    let mut touched = Vec::new();
    let vise_root = vise_root_for(port);

    if let Some(ref r) = rec {
        for owned in &r.owned_files {
            let tp = PathBuf::from(&owned.target_path);
            let lc = owned.target_path.to_ascii_lowercase();
            if protected.contains(&lc) {
                continue;
            }
            if let Some(bak) = r.backups.get(&owned.target_path) {
                let bp = Path::new(bak);
                if bp.is_file() {
                    if let Some(parent) = tp.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::copy(bp, &tp);
                    let _ = fs::remove_file(bp);
                    continue;
                }
            }
            if tp.is_file() {
                let _ = fs::remove_file(&tp);
                touched.push(tp);
            }
        }
        for created in &r.created_files {
            let cp = PathBuf::from(created);
            if !protected.contains(&created.to_ascii_lowercase()) && cp.is_file() {
                let _ = fs::remove_file(&cp);
                touched.push(cp);
            }
        }
    } else if let Ok(pkg) = get_embedded_package(mod_id) {
        // Fallback cleanup if installed externally without record
        for entry in &pkg.manifest.files {
            if let Ok(tp) = map_vise_target(port, &entry.archive_path) {
                let lc = tp.to_string_lossy().to_ascii_lowercase();
                if !protected.contains(&lc) && tp.is_file() {
                    let _ = fs::remove_file(&tp);
                    touched.push(tp);
                }
            }
        }
        if mod_id == HUSTLING_MOD_ID {
            let cfg = vise_root
                .join("scripts")
                .join("lib")
                .join("wiiz_hustling_cfg.luau");
            if cfg.is_file() {
                let _ = fs::remove_file(&cfg);
                touched.push(cfg);
            }
        }
    }

    prune_empty_dirs(&touched, &vise_root);
    prune_empty_dirs(&touched, Path::new(&port.mods_dir));

    if mod_id == CHARACTER_EDITOR_MOD_ID {
        let plugins_dir = vise_root.join("plugins");
        for extra in ["modmee.log", "modmee_diagnostics.txt"] {
            let ep = plugins_dir.join(extra);
            if ep.is_file() {
                let _ = fs::remove_file(&ep);
            }
        }
        let core_dir = plugins_dir.join("modmee_core");
        if let Ok(entries) = fs::read_dir(&core_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_file() {
                    let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                    if name.starts_with("modmee_core.") && (name.ends_with(".dll") || name.ends_with(".off")) {
                        let _ = fs::remove_file(&p);
                    }
                }
            }
        }
        let _ = fs::remove_dir(&core_dir);
    }

    if let Ok(rp) = record_path_for(port, mod_id) {
        let _ = fs::remove_file(rp);
    }
    if let Ok(bdir) = backups_dir(&format!("{}__{mod_id}", port.port_key)) {
        let _ = fs::remove_dir_all(bdir);
    }

    // Cleanly uninstall shared VISE Core if no other VISE gameplay mods remain!
    uninstall_vise_core_if_unused(port, mod_id)?;
    let _ = sync_phone_folder_cfg(port);

    inspect_vise_mod_status(port, mod_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_mapping_handles_letters_and_function_keys() {
        assert_eq!(key_name_to_vk("O"), 0x4F);
        assert_eq!(key_name_to_vk("f3"), 0x72);
        assert_eq!(key_name_to_vk("F4"), 0x73);
        assert_eq!(key_name_to_vk("Space"), 0x20);
        assert_eq!(key_name_to_vk("Insert"), 0x2D);
    }

    #[test]
    fn rendered_hustling_cfg_is_valid_luau_table() {
        let cfg = HustlingConfig {
            language: "ar".to_string(),
            key_menu: "P".to_string(),
            key_admin: "F6".to_string(),
            admin_enabled: true,
            ..Default::default()
        };
        let lua = render_hustling_cfg_luau(&cfg);
        assert!(lua.contains("lang = \"ar\""));
        assert!(lua.contains("key_menu = 0x50"));
        assert!(lua.contains("key_admin = 0x75"));
        assert!(lua.contains("admin = true"));
    }

    #[test]
    fn full_install_coexistence_customize_and_clean_uninstall() {
        let tmp_root = std::env::temp_dir().join(format!(
            "wiiz_vise_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_root.join("mods");
        let plugins_dir = tmp_root.join("plugins");
        fs::create_dir_all(&mods_dir).unwrap();
        fs::create_dir_all(&plugins_dir).unwrap();

        // Simulate existing ViceHook xinput1_4.dll, pre-existing vise.ini, and conflicting vise-mnk.asi
        let orig_xinput = b"ORIGINAL_VICEHOOK_XINPUT";
        let orig_ini = b"[vise]\ntick_hz = 60\n";
        let orig_mnk = b"FAKE_CONTROLLER_PLUGIN";
        fs::write(tmp_root.join("xinput1_4.dll"), orig_xinput).unwrap();
        fs::write(tmp_root.join("vise.ini"), orig_ini).unwrap();
        fs::write(plugins_dir.join("vise-mnk.asi"), orig_mnk).unwrap();

        let port = PortInfo {
            kind: PortKind::Vodka,
            label: "VODKA".to_string(),
            port_key: format!(
                "test_vise_{}",
                tmp_root.file_name().unwrap().to_string_lossy()
            ),
            root_path: tmp_root.to_string_lossy().to_string(),
            loader_dir: Some(tmp_root.to_string_lossy().to_string()),
            mods_dir: mods_dir.to_string_lossy().to_string(),
            darner_home: None,
            open_key: "F4".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };

        // 1. Install wiiz-hustling (auto-installs wiiz-vise-core)
        let st = install_vise_mod(None, &port, HUSTLING_MOD_ID).expect("install should succeed");
        assert_eq!(st.status, "installed");
        assert_eq!(st.present_count, st.file_count);
        assert!(st.file_count >= 38);

        // 2. Coexistence guarantees
        assert_eq!(
            fs::read(tmp_root.join("xinput1_4.dll")).unwrap(),
            orig_xinput,
            "must NOT overwrite existing ViceHook xinput1_4.dll"
        );
        assert!(
            !plugins_dir.join("vise-mnk.asi").exists(),
            "must auto-neutralize conflicting vise-mnk.asi"
        );
        assert!(mods_dir.join("ViseLoader.dll").is_file());
        assert!(tmp_root.join("vise_core.dll").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_arabic.luau").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_hustling_i18n.luau").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_hustling_cfg.luau").is_file());
        assert!(tmp_root.join("scripts/fonts/Almarai-Bold.ttf").is_file());

        // 3. SHA-256 verification
        let ver = verify_vise_mod(&port, HUSTLING_MOD_ID).expect("verify should succeed");
        assert!(ver.intact);
        assert_eq!(ver.missing, 0);
        assert_eq!(ver.modified, 0);

        // 4. Live config update (AR -> EN + custom key)
        let custom_cfg = HustlingConfig {
            language: "en".to_string(),
            key_menu: "P".to_string(),
            ..Default::default()
        };
        let cfg_path = write_hustling_cfg(&port, &custom_cfg).unwrap();
        let cfg_raw = fs::read_to_string(&cfg_path).unwrap();
        assert!(cfg_raw.contains("lang = \"en\""));
        assert!(cfg_raw.contains("key_menu = 0x50"));

        // 5. Clean uninstall restores everything & cleans VISE Core
        let after = uninstall_vise_mod(&port, HUSTLING_MOD_ID).expect("uninstall should succeed");
        assert_eq!(after.status, "not_installed");
        assert!(!tmp_root.join("vise_core.dll").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());
        assert!(!tmp_root.join("scripts/lib/wiiz_hustling_cfg.luau").exists());
        assert_eq!(fs::read(tmp_root.join("xinput1_4.dll")).unwrap(), orig_xinput);
        assert_eq!(fs::read(tmp_root.join("vise.ini")).unwrap(), orig_ini);
        assert_eq!(fs::read(plugins_dir.join("vise-mnk.asi")).unwrap(), orig_mnk);

        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn all_four_gameplay_mods_coexist_customize_and_cleanly_uninstall() {
        let tmp_root = std::env::temp_dir().join(format!(
            "wiiz_vise_4mod_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_root.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();

        let orig_xinput = b"ORIGINAL_VICEHOOK_XINPUT_4MOD";
        fs::write(tmp_root.join("xinput1_4.dll"), orig_xinput).unwrap();

        let port = PortInfo {
            kind: PortKind::Vodka,
            label: "VODKA".to_string(),
            port_key: format!(
                "test_4mod_{}",
                tmp_root.file_name().unwrap().to_string_lossy()
            ),
            root_path: tmp_root.to_string_lossy().to_string(),
            loader_dir: Some(tmp_root.to_string_lossy().to_string()),
            mods_dir: mods_dir.to_string_lossy().to_string(),
            darner_home: None,
            open_key: "F4".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };

        // 1. Install all 5 VISE gameplay mods simultaneously
        assert_eq!(VISE_GAMEPLAY_MOD_IDS.len(), 5);
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            let st = install_vise_mod(None, &port, mid)
                .unwrap_or_else(|e| panic!("install {mid} failed: {e}"));
            assert_eq!(st.status, "installed", "{mid} should be installed");
            assert_eq!(st.present_count, st.file_count, "{mid} file count mismatch");
        }

        // Character Editor Arabic pack + modmee.ini checks
        assert!(tmp_root.join("plugins/modmee.asi").is_file());
        assert!(tmp_root.join("plugins/modmee_core/modmee_core.dll").is_file());
        assert!(tmp_root.join("plugins/modmee_language.ar.tsv").is_file());
        assert!(!tmp_root.join("plugins/modmee_language.zh-CN.tsv").exists());
        let ce_ini = fs::read_to_string(character_editor_ini_path(&port)).unwrap();
        assert!(ce_ini.contains("language=ar"));
        assert!(ce_ini.contains("editor_key=F5"));
        assert!(ce_ini.contains("pad_open=RB+RIGHT"));
        assert!(ce_ini.contains("hollow_fix=1"));
        assert!(ce_ini.contains(&format!("game_dir={}", port.root_path)));

        // Original ViceHook xinput1_4.dll must remain untouched
        assert_eq!(fs::read(tmp_root.join("xinput1_4.dll")).unwrap(), orig_xinput);
        assert!(tmp_root.join("vise_core.dll").is_file());
        assert!(tmp_root.join("scripts/wiiz_ar_phone_atlas.png").is_file());
        assert!(tmp_root.join("scripts/wiiz_phone_folder.luau").is_file());
        assert!(tmp_root.join("scripts/wiiz_folder_icon.png").is_file());
        assert!(tmp_root.join("plugins/phonemod.asi").is_file());
        assert!(tmp_root.join("plugins/lang/en-US.tsv").is_file());

        // Phone folder config must be enabled with all 4 mods active
        let folder_cfg = fs::read_to_string(tmp_root.join("scripts/lib/wiiz_folder_cfg.luau")).unwrap();
        assert!(folder_cfg.contains("enabled = true"));
        assert!(folder_cfg.contains("hustling = true"));
        assert!(folder_cfg.contains("contractor = true"));
        assert!(folder_cfg.contains("rent = true"));
        assert!(folder_cfg.contains("pandamart = true"));

        // 2. Verify all 4 mods pass SHA-256 verification cleanly
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            let ver = verify_vise_mod(&port, mid)
                .unwrap_or_else(|e| panic!("verify {mid} failed: {e}"));
            assert!(ver.intact, "{mid} verify failed: missing={} modified={}", ver.missing, ver.modified);
        }

        // 3. Live customization (toggle EN -> AR) must NOT break status or verification
        let rent_en = RentConfig {
            language: "en".to_string(),
            gang_takeovers: false,
            rent_multiplier: 2.0,
            editor_enabled: true,
        };
        write_rent_cfg(&port, &rent_en).unwrap();
        let rent_raw = fs::read_to_string(tmp_root.join("scripts/lib/wiiz_rent_cfg.luau")).unwrap();
        assert!(rent_raw.contains("lang = \"en\""));
        assert!(rent_raw.contains("rent_multiplier = 2.00"));
        assert!(rent_raw.contains("editor_enabled = true"));

        let contractor_en = ContractorConfig {
            language: "en".to_string(),
            hud_enabled: false,
            pay_to_buckme: false,
            gps_route: false,
            key_anywhere: "F7".to_string(),
        };
        write_contractor_cfg(&port, &contractor_en).unwrap();
        let contractor_raw =
            fs::read_to_string(tmp_root.join("scripts/lib/wiiz_contractor_cfg.luau")).unwrap();
        assert!(contractor_raw.contains("lang = \"en\""));
        assert!(contractor_raw.contains("key_anywhere = 0x76"));

        // PandaMart EN removes en-US.tsv, AR restores it from wiiz_ar.tsv
        apply_pandamart_cfg(&port, &PandaMartConfig { language: "en".to_string() }).unwrap();
        assert!(!tmp_root.join("plugins/lang/en-US.tsv").exists());
        assert_eq!(inspect_vise_mod_status(&port, PANDAMART_MOD_ID).unwrap().status, "installed");
        assert!(verify_vise_mod(&port, PANDAMART_MOD_ID).unwrap().intact);

        apply_pandamart_cfg(&port, &PandaMartConfig { language: "ar".to_string() }).unwrap();
        assert!(tmp_root.join("plugins/lang/en-US.tsv").is_file());

        // All 4 still report installed & intact after config edits
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            assert_eq!(inspect_vise_mod_status(&port, mid).unwrap().status, "installed");
            assert!(verify_vise_mod(&port, mid).unwrap().intact);
        }

        // 4. Customize Character Editor (English, F7, pad off) and verify INI + integrity
        let ce_custom = CharacterEditorConfig {
            language: "en".to_string(),
            editor_key: "F7".to_string(),
            pad_open: "off".to_string(),
            hollow_fix: true,
            ui3: true,
        };
        write_character_editor_ini(&port, &ce_custom).unwrap();
        let ce_ini2 = fs::read_to_string(character_editor_ini_path(&port)).unwrap();
        assert!(ce_ini2.contains("language=en"));
        assert!(ce_ini2.contains("editor_key=F7"));
        assert!(ce_ini2.contains("pad_open=off"));
        assert_eq!(inspect_vise_mod_status(&port, CHARACTER_EDITOR_MOD_ID).unwrap().status, "installed");
        assert!(verify_vise_mod(&port, CHARACTER_EDITOR_MOD_ID).unwrap().intact);

        // 5. Uninstall first 4 mods -> shared VISE Core must STILL stay for the 5th mod!
        for &mid in &VISE_GAMEPLAY_MOD_IDS[..4] {
            let st = uninstall_vise_mod(&port, mid).unwrap();
            assert_eq!(st.status, "not_installed");
            assert!(
                tmp_root.join("vise_core.dll").is_file(),
                "vise_core.dll must remain while {} is still installed",
                VISE_GAMEPLAY_MOD_IDS[4]
            );
        }

        // 6. Uninstall the 5th mod -> shared VISE Core + Character Editor + PandaMart + Phone Folder all cleanly removed!
        let last = uninstall_vise_mod(&port, VISE_GAMEPLAY_MOD_IDS[4]).unwrap();
        assert_eq!(last.status, "not_installed");
        assert!(!tmp_root.join("vise_core.dll").exists());
        assert!(!tmp_root.join("plugins/modmee.asi").exists());
        assert!(!tmp_root.join("plugins/modmee.ini").exists());
        assert!(!tmp_root.join("plugins/modmee_language.ar.tsv").exists());
        assert!(!tmp_root.join("scripts/wiiz_phone_folder.luau").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());
        assert!(!tmp_root.join("plugins/phonemod.asi").exists());
        assert!(!tmp_root.join("plugins/lang/en-US.tsv").exists());
        assert_eq!(fs::read(tmp_root.join("xinput1_4.dll")).unwrap(), orig_xinput);

        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn darner_supports_vise_skips_xinput_and_enables_darner_mods() {
        let tmp_home = std::env::temp_dir().join(format!(
            "wiiz_darner_vise_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_home.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();

        let port = PortInfo {
            kind: PortKind::Darner,
            label: "DARNER".to_string(),
            port_key: format!(
                "test_darner_{}",
                tmp_home.file_name().unwrap().to_string_lossy()
            ),
            root_path: tmp_home.to_string_lossy().to_string(),
            loader_dir: None,
            mods_dir: mods_dir.to_string_lossy().to_string(),
            darner_home: Some(tmp_home.to_string_lossy().to_string()),
            open_key: "F6".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };

        assert!(port_supports_vise(&port));
        let st = install_vise_mod(None, &port, HUSTLING_MOD_ID).expect("Darner VISE install should succeed");
        assert_eq!(st.status, "installed");
        assert!(mods_dir.join("ViseLoader.dll").is_file());
        assert!(tmp_home.join("vise_core.dll").is_file());
        assert!(
            !tmp_home.join("xinput1_4.dll").exists(),
            "Darner must NOT drop xinput1_4.dll"
        );
        let ds_txt = fs::read_to_string(tmp_home.join("darner-settings.txt"))
            .expect("DARNER_MODS=1 must be written automatically");
        assert!(ds_txt.contains("DARNER_MODS=1"));
        assert!(verify_vise_mod(&port, HUSTLING_MOD_ID).unwrap().intact);

        let after = uninstall_vise_mod(&port, HUSTLING_MOD_ID).expect("Darner VISE uninstall should succeed");
        assert_eq!(after.status, "not_installed");
        assert!(!tmp_home.join("vise_core.dll").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());

        let _ = fs::remove_dir_all(&tmp_home);
    }
}
