//! DLSS 5 (Neural Rendering + F5Low Frame Generation) powered by OptiScaler-F5
//!
//! Integrates official `janblade/OptiScaler-F5-DLSSNR-Multipass` cleanly into Wiiz:
//! - Dynamic official GitHub Release resolution (`v*-Optiscaler-F5.zip`) with SHA-256 digest verification
//! - Local download cache in `%APPDATA%\Wiiz\cache\optiscaler-f5` (never re-downloads unnecessarily)
//! - Smooth real-time download & extraction progress via `wiiz://progress`
//! - NVIDIA RTX GPU detection (RTX 50 vs RTX 20/30/40) via Win32 `EnumDisplayDevicesW` (zero subprocesses)
//! - `nvngx_dlssnr.dll` detection at `<exe_dir>\nvngx_dlssnr.dll`, automatic reuse from legacy
//!   `GITC-Uplift\` or RHI local cache, 1-click download from RHI verified manifest, or local DLL import
//! - Free disk space & write-permission preflight checks + ReShade conflict detection
//! - 5 presets (`max_quality`, `balanced`, `light`, `custom`, `developer_default`) + 8 verified
//!   `OptiScaler.ini` controls (pre-install prefs saved in `%APPDATA%\Wiiz\dlss5_prefs.json`, applied ONCE
//!   at install time or on explicit user customization)
//! - Strict in-game edit preservation: never overwrites user edits on launcher restart or mod update;
//!   never remaps OptiScaler's native `Insert` shortcut
//! - Transactional install with full rollback on error, automatic legacy ReShade/GITC cleanup, and
//!   100% clean uninstall with SHA-256 verified 1:1 backup restoration and zero leftover files/folders

use crate::installer::{other_mods_protected_paths, ProgressEvent};
use crate::localization::OperationLogEntry;
use crate::packages::{sha256_bytes, sha256_file};
use crate::port::PortInfo;
use crate::settings::{cache_dir, data_dir, installs_dir, logs_dir, port_backups_dir};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn no_window(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub const GITC_MOD_ID: &str = "gitc-uplift";
const ENGINE_OPTISCALER_F5: &str = "optiscaler-f5";
const OPTI_CACHE_BUCKET: &str = "optiscaler-f5";
const OPTI_RELEASES_API: &str =
    "https://api.github.com/repos/janblade/OptiScaler-F5-DLSSNR-Multipass/releases";
const RHI_DLSS_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/RankFTW/RHI/main/dlss_manifest.json";
const RHI_ALLOWED_RELEASE_PREFIX: &str =
    "https://github.com/RankFTW/rhi-repo/releases/download/";
const MIN_FREE_DISK_BYTES: u64 = 500 * 1024 * 1024; // 500 MB safety floor (~350 MB unpacked + buffer)

// Verified SHA-256 hashes from INSTALL-DLSSNR.md
const SHA256_RTX50_ONLY_310_9_16: &str =
    "2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f";
const SHA256_RTX20_30_40_COMPAT_310_9_16: &str =
    "cdfa6c1ec784867182164c7836f324f087b5c9f374d0c9fe46f54999feabf3ed";
const SHA256_RTX50_ONLY_310_8: &str =
    "e16bcf15e16e13f527491cdf7845b2fe6521a738d8f7c9c721866a8496e1fc8e";

const NR_RTX50_VERSION: &str = "310.9.16";
const NR_CROSSGEN_VERSION: &str = "310.9.16 (20/30/40/50)";

// ---- Win32 native helpers (zero external crates, zero PowerShell/CMD) ----

#[cfg(windows)]
mod win_native {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            lp_directory_name: *const u16,
            lp_free_bytes_available_to_caller: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    #[repr(C)]
    struct DisplayDeviceW {
        cb: u32,
        device_name: [u16; 32],
        device_string: [u16; 128],
        state_flags: u32,
        device_id: [u16; 128],
        device_key: [u16; 128],
    }

    #[link(name = "user32")]
    extern "system" {
        fn EnumDisplayDevicesW(
            lp_device: *const u16,
            i_dev_num: u32,
            lp_display_device: *mut DisplayDeviceW,
            dw_flags: u32,
        ) -> i32;
    }

    const HKEY_LOCAL_MACHINE: isize = 0x8000_0002_u32 as isize;
    const KEY_READ: u32 = 0x0002_0019;
    const REG_SZ: u32 = 1;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut isize,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: isize,
            lp_value_name: *const u16,
            lp_reserved: *mut u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }

    fn reg_read_sz(hkey: isize, value_name: &str) -> Option<String> {
        let mut wname: Vec<u16> = value_name.encode_utf16().collect();
        wname.push(0);
        let mut rtype: u32 = 0;
        let mut cb: u32 = 0;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                wname.as_ptr(),
                std::ptr::null_mut(),
                &mut rtype,
                std::ptr::null_mut(),
                &mut cb,
            )
        };
        if rc != 0 || rtype != REG_SZ || cb < 2 || cb > 4096 {
            return None;
        }
        let mut buf = vec![0u16; (cb as usize + 1) / 2];
        let mut cb2 = cb;
        let rc2 = unsafe {
            RegQueryValueExW(
                hkey,
                wname.as_ptr(),
                std::ptr::null_mut(),
                &mut rtype,
                buf.as_mut_ptr() as *mut u8,
                &mut cb2,
            )
        };
        if rc2 != 0 {
            return None;
        }
        Some(utf16_to_string(&buf))
    }

    /// Reads the installed NVIDIA driver version directly from Windows Display Class Registry
    /// (zero subprocesses, instant, no console window). Converts WDDM `32.0.16.2147` -> `"621.47"`.
    pub fn detect_nvidia_driver() -> Option<(String, String)> {
        let base = "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
        for idx in 0..16u32 {
            let sub = format!("{base}\\{idx:04}");
            let mut wsub: Vec<u16> = sub.encode_utf16().collect();
            wsub.push(0);
            let mut hkey: isize = 0;
            let rc = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, wsub.as_ptr(), 0, KEY_READ, &mut hkey) };
            if rc != 0 {
                continue;
            }
            let prov = reg_read_sz(hkey, "ProviderName").unwrap_or_default();
            let desc = reg_read_sz(hkey, "DriverDesc").unwrap_or_default();
            let ver_raw = reg_read_sz(hkey, "DriverVersion");
            unsafe {
                RegCloseKey(hkey);
            }
            if prov.to_ascii_uppercase().contains("NVIDIA")
                || desc.to_ascii_uppercase().contains("NVIDIA")
            {
                if let Some(raw) = ver_raw {
                    if let Some(formatted) = super::parse_nvidia_wddm_version(&raw) {
                        return Some((desc, formatted));
                    }
                }
            }
        }
        None
    }

    pub fn free_disk_bytes(path: &Path) -> Option<u64> {
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        wide.push(0);
        let mut avail: u64 = 0;
        let mut total: u64 = 0;
        let mut free: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free)
        };
        if ok != 0 {
            Some(avail)
        } else {
            None
        }
    }

    fn utf16_to_string(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len]).trim().to_string()
    }

    pub fn detect_gpus() -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for idx in 0..32u32 {
            let mut dd = DisplayDeviceW {
                cb: std::mem::size_of::<DisplayDeviceW>() as u32,
                device_name: [0; 32],
                device_string: [0; 128],
                state_flags: 0,
                device_id: [0; 128],
                device_key: [0; 128],
            };
            let ok = unsafe { EnumDisplayDevicesW(std::ptr::null(), idx, &mut dd, 0) };
            if ok == 0 {
                break;
            }
            let name = utf16_to_string(&dd.device_string);
            let dev_id = utf16_to_string(&dd.device_id);
            if name.is_empty() {
                continue;
            }
            let key = format!(
                "{}|{}",
                name.to_ascii_lowercase(),
                dev_id.to_ascii_lowercase()
            );
            if seen.insert(key) {
                out.push((name, dev_id));
            }
        }
        out
    }
}

#[cfg(not(windows))]
mod win_native {
    use std::path::Path;
    pub fn free_disk_bytes(_path: &Path) -> Option<u64> {
        Some(10 * 1024 * 1024 * 1024)
    }
    pub fn detect_gpus() -> Vec<(String, String)> {
        Vec::new()
    }
    pub fn detect_nvidia_driver() -> Option<(String, String)> {
        None
    }
}

/// Converts Windows WDDM NVIDIA `DriverVersion` (e.g. `"32.0.16.2147"`) -> `"621.47"`.
pub fn parse_nvidia_wddm_version(raw: &str) -> Option<String> {
    let parts: Vec<&str> = raw.trim().split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let p2_last = parts[2].chars().last()?;
    let p3 = parts[3];
    if !p2_last.is_ascii_digit() || p3.len() < 4 || !p3.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let major = format!("{p2_last}{}", &p3[..2]);
    let minor = &p3[2..4];
    Some(format!("{major}.{minor}"))
}

fn driver_version_at_least(ver: &str, min_major: u32, min_minor: u32) -> bool {
    let Some((maj_s, min_s)) = ver.split_once('.') else {
        return true;
    };
    let (Ok(maj), Ok(min)) = (maj_s.parse::<u32>(), min_s.parse::<u32>()) else {
        return true;
    };
    (maj, min) >= (min_major, min_minor)
}

// ---- Public Data Types ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitcPreset {
    MaxQuality,
    Balanced,
    Light,
    Custom,
    DeveloperDefault,
}

/// Verified `OptiScaler-F5` controls exposed in Wiiz Customization.
/// Every single field maps 1:1 to a verified key in `OptiScaler.ini` (never invented!).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcManualOptions {
    /// `[DlssNr] Enabled`: false by default (user enables in-game via Insert or opts-in here)
    #[serde(default)]
    pub nr_enabled: bool,
    /// `[DlssNr] WorkingScale`: 100 (`1.0`), 75 (`0.75`), or 50 (`0.5`)
    #[serde(default = "default_working_scale")]
    pub working_scale_pct: u32,
    /// `[DlssNr] Style`: 0 = Standard, 1 = Natural, 2 = Cinematic
    #[serde(default)]
    pub style: u32,
    /// `[DlssNr] SkinProtection`: true = ON (protects faces/skin), false = OFF
    #[serde(default = "default_true")]
    pub skin_protection: bool,
    /// `[DlssNr] Passes`: 1, 2, or 3
    #[serde(default = "default_pass_count")]
    pub pass_count: u32,
    /// `[FrameGen]`: true => `Enabled=true`, `FGInput=Upscaler`, `FGOutput=F5Low`; false => `Enabled=false`, `nofg`
    #[serde(default = "default_true")]
    pub fg_enabled: bool,
    /// `[XeFG] InterpolationCount`: 1 = 2x, 2 = 3x (default matching Frame Gen), 3 = 4x
    #[serde(default = "default_fg_mult")]
    pub fg_multiplier: u32,
    /// `[Menu] ShowFps`: true = ON (toggle with R), false = OFF
    #[serde(default = "default_true")]
    pub show_fps: bool,
}

fn default_true() -> bool {
    true
}
fn default_working_scale() -> u32 {
    75
}
fn default_pass_count() -> u32 {
    1
}
fn default_fg_mult() -> u32 {
    2
}

impl Default for GitcManualOptions {
    fn default() -> Self {
        Self {
            nr_enabled: false, // Off by default; user toggles in-game via Insert or opts-in
            working_scale_pct: 75,
            style: 0,
            skin_protection: true,
            pass_count: 1,
            fg_enabled: true, // Active immediately on launch!
            fg_multiplier: 2, // 3x F5Low Frame Gen (proven on VODKA)
            show_fps: true,
        }
    }
}

impl GitcManualOptions {
    pub fn validate(&self) -> Result<(), String> {
        if !matches!(self.working_scale_pct, 50 | 75 | 100) {
            return Err(format!(
                "Invalid WorkingScale percentage {} (must be 50, 75, or 100)",
                self.working_scale_pct
            ));
        }
        if self.style > 2 {
            return Err(format!(
                "Invalid DLSS-NR Style {} (must be 0, 1, or 2)",
                self.style
            ));
        }
        if self.pass_count == 0 || self.pass_count > 3 {
            return Err(format!(
                "Invalid Passes count {} (must be 1..=3)",
                self.pass_count
            ));
        }
        if self.fg_multiplier == 0 || self.fg_multiplier > 3 {
            return Err(format!(
                "Invalid Frame Gen multiplier {} (must be 1=2x, 2=3x, or 3=4x)",
                self.fg_multiplier
            ));
        }
        Ok(())
    }

    pub fn working_scale_str(&self) -> &'static str {
        match self.working_scale_pct {
            100 => "1.0",
            75 => "0.75",
            _ => "0.5",
        }
    }
}

impl GitcPreset {
    pub fn from_str_id(id: &str) -> Result<Self, String> {
        match id {
            "max_quality" | "high_quality" => Ok(Self::MaxQuality),
            "balanced" => Ok(Self::Balanced),
            "light" | "performance" => Ok(Self::Light),
            "custom" => Ok(Self::Custom),
            "developer_default" => Ok(Self::DeveloperDefault),
            _ => Err(format!("Unsupported DLSS 5 preset: {id}")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MaxQuality => "max_quality",
            Self::Balanced => "balanced",
            Self::Light => "light",
            Self::Custom => "custom",
            Self::DeveloperDefault => "developer_default",
        }
    }

    pub fn effective_options(&self, manual: Option<GitcManualOptions>) -> Option<GitcManualOptions> {
        match self {
            Self::MaxQuality => Some(GitcManualOptions {
                nr_enabled: false,
                working_scale_pct: 100,
                style: 0,
                skin_protection: true,
                pass_count: 1,
                fg_enabled: true,
                fg_multiplier: 2,
                show_fps: true,
            }),
            Self::Balanced => Some(GitcManualOptions {
                nr_enabled: false,
                working_scale_pct: 75,
                style: 0,
                skin_protection: true,
                pass_count: 1,
                fg_enabled: true,
                fg_multiplier: 2,
                show_fps: true,
            }),
            Self::Light => Some(GitcManualOptions {
                nr_enabled: false,
                working_scale_pct: 50,
                style: 0,
                skin_protection: false,
                pass_count: 1,
                fg_enabled: true,
                fg_multiplier: 2,
                show_fps: true,
            }),
            Self::Custom => Some(manual.unwrap_or_default()),
            Self::DeveloperDefault => None,
        }
    }

    /// Resolves verified `(Section, Key, Value)` overrides for `OptiScaler.ini`,
    /// or `None` for `DeveloperDefault` (leaves the stock release `OptiScaler.ini` untouched).
    pub fn resolve_ini_overrides(
        &self,
        manual: Option<GitcManualOptions>,
    ) -> Result<Option<Vec<(&'static str, &'static str, String)>>, String> {
        let Some(opts) = self.effective_options(manual) else {
            return Ok(None);
        };
        opts.validate()?;

        let fg_enabled_str = if opts.fg_enabled { "true" } else { "false" };
        let fg_input = if opts.fg_enabled { "Upscaler" } else { "nofg" };
        let fg_output = if opts.fg_enabled { "F5Low" } else { "nofg" };

        Ok(Some(vec![
            // Proven VODKA + Frame Gen foundation (verified in Desktop Frame Gen OptiScaler.ini)
            ("Upscalers", "Dx12Upscaler", "dlss".to_string()),
            ("DLSS", "RenderPresetOverride", "true".to_string()),
            ("DLSS", "RenderPresetForAll", "13".to_string()),
            // Auto-activate F5Low Frame Gen immediately on launch when enabled
            ("FrameGen", "External", "false".to_string()),
            ("FrameGen", "Enabled", fg_enabled_str.to_string()),
            ("FrameGen", "FGInput", fg_input.to_string()),
            ("FrameGen", "FGOutput", fg_output.to_string()),
            ("FrameGen", "SkipReset", "true".to_string()),
            ("XeFG", "InterpolationCount", opts.fg_multiplier.to_string()),
            // Optimized low latency: native NVIDIA Reflex + Boost (verified in-game on VODKA)
            ("XeFG", "LowLatencyOutput", "reflex".to_string()),
            ("Framerate", "LowLatencyInput", "auto".to_string()),
            ("Memory", "ProtectMemory", "true".to_string()),
            // Never touch ShortcutKey (native Insert stays untouched!)
            ("Menu", "ShowFps", if opts.show_fps { "true" } else { "false" }.to_string()),
            ("Menu", "FpsShortcutKey", "0x52".to_string()),
            // Prevent ReShade + f5low.dll crash
            ("Plugins", "LoadReshade", "auto".to_string()),
            // Verified [DlssNr] controls (Enabled=false by default unless user enables in Custom)
            ("DlssNr", "Enabled", if opts.nr_enabled { "true" } else { "false" }.to_string()),
            ("DlssNr", "WorkingScale", opts.working_scale_str().to_string()),
            ("DlssNr", "Style", opts.style.to_string()),
            (
                "DlssNr",
                "SkinProtection",
                if opts.skin_protection { "true" } else { "false" }.to_string(),
            ),
            ("DlssNr", "Passes", opts.pass_count.to_string()),
            ("DlssNr", "NativeMotionProfile", "default".to_string()),
            ("DlssNr", "NativeLowLatency", "auto".to_string()),
            ("DlssNr", "NativeLowLatencyBoost", "true".to_string()),
        ]))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dlss5Prefs {
    pub preset: String,
    pub manual: GitcManualOptions,
}

impl Default for Dlss5Prefs {
    fn default() -> Self {
        Self {
            preset: "balanced".to_string(),
            manual: GitcManualOptions::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NrDllVersionOption {
    pub version: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub published_at: String,
    pub changelog: String,
    pub zip_url: String,
    pub zip_name: String,
    pub zip_size: u64,
    pub zip_sha256: Option<String>,
    pub sums_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcOwnedFile {
    pub role: String,
    pub target_path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcModifiedFile {
    pub target_path: String,
    pub backup_path: Option<String>,
    pub original_sha256: Option<String>,
    pub written_sha256: String,
    pub created_by_wiiz: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcPrereqRecord {
    pub role: String,
    pub target_path: String,
    pub created_by_wiiz: bool,
    pub backup_path: Option<String>,
    pub original_sha256: Option<String>,
    pub written_sha256: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcPrereqLedger {
    pub files: Vec<GitcPrereqRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcManifest {
    pub mod_id: String,
    #[serde(default)]
    pub engine: String, // "optiscaler-f5" (empty = legacy ReShade GITC Uplift)
    pub version: String,
    pub port_key: String,
    pub port_root: String,
    pub mods_dir: String,
    pub exe_dir: String,
    #[serde(default)]
    pub addon_dir: String,
    #[serde(default)]
    pub shader_dir: String,
    #[serde(default)]
    pub reshade_ini_path: String,
    #[serde(default)]
    pub optiscaler_ini_path: String,
    pub installed_at_unix: u64,
    pub initial_preset: String,
    pub preset_applied_once: bool,
    /// Exact `Section.Key -> Value` entries written by Wiiz when the preset/customization was applied.
    pub applied_snapshot: HashMap<String, String>,
    #[serde(default)]
    pub neural_sliders_installed: bool,
    #[serde(default)]
    pub neural_sliders_version: Option<String>,
    pub owned_files: Vec<GitcOwnedFile>,
    pub modified_files: Vec<GitcModifiedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcCurrentSettings {
    pub ini_exists: bool,
    pub nr_enabled: Option<bool>,
    pub working_scale_pct: Option<u32>,
    pub style: Option<u32>,
    pub skin_protection: Option<bool>,
    pub pass_count: Option<u32>,
    pub fg_enabled: Option<bool>,
    pub fg_multiplier: Option<u32>,
    pub show_fps: Option<bool>,
    pub user_modified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcConflictItem {
    pub kind: String,
    pub severity: String, // "warn" | "error" | "info"
    pub file_name: String,
    pub file_path: String,
    pub message_en: String,
    pub message_ar: String,
    pub suggestion_en: String,
    pub suggestion_ar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcPreflightReport {
    pub port_valid: bool,
    pub port_label: String,
    pub exe_dir: String,
    pub writable: bool,
    pub free_space_mb: Option<u64>,
    pub has_enough_space: bool,
    pub gpu_name: Option<String>,
    pub driver_version: Option<String>,
    pub driver_meets_min: bool,
    pub recommended_nr_version: String,
    pub recommended_nr_reason_en: String,
    pub recommended_nr_reason_ar: String,
    pub is_nvidia: bool,
    pub is_rtx: bool,
    pub is_rtx50: bool,
    /// `"present"` | `"in_legacy_subfolder"` | `"missing"`
    pub nr_dll_status: String,
    pub nr_dll_path: String,
    pub nr_dll_sha256: Option<String>,
    pub rhi_cached_nr_dll: Option<String>,
    pub legacy_gitc_present: bool,
    pub existing_optiscaler_present: bool,
    pub conflicts: Vec<GitcConflictItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcStatusReport {
    pub status: String, // "not_installed" | "installed" | "update_available" | "broken"
    pub engine: String, // "optiscaler-f5" | "legacy" | "none"
    pub installed_version: Option<String>,
    pub latest_version: Option<String>,
    pub has_update: bool,
    pub initial_preset: Option<String>,
    pub saved_prefs: Dlss5Prefs,
    pub file_count: usize,
    pub present_count: usize,
    pub backup_count: usize,
    pub size_bytes: Option<u64>,
    pub current_settings: GitcCurrentSettings,
    pub preflight: GitcPreflightReport,
    pub logs: Vec<OperationLogEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcVerifyReport {
    pub total: usize,
    pub ok: usize,
    pub missing: usize,
    pub modified: usize,
    pub nr_dll_present: bool,
    pub forwarder_present: bool,
    pub f5low_present: bool,
    pub backups_ok: usize,
    pub intact: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitcUpdateInfo {
    pub current_version: Option<String>,
    pub latest_version: String,
    pub has_update: bool,
    pub published_at: String,
    pub changelog: String,
    pub zip_url: String,
    pub zip_size: u64,
    pub zip_sha256: Option<String>,
    pub sums_url: Option<String>,
}

// ---- Logging, Prefs, & Manifest Helpers ----

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn prefs_path(port: &PortInfo) -> Result<PathBuf, String> {
    Ok(data_dir()?.join(format!("dlss5_prefs_{}.json", port.port_key)))
}

pub fn load_dlss5_prefs(port: &PortInfo) -> Dlss5Prefs {
    let Ok(path) = prefs_path(port) else {
        return Dlss5Prefs::default();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return Dlss5Prefs::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_dlss5_prefs(
    port: &PortInfo,
    preset: &str,
    manual: Option<GitcManualOptions>,
) -> Result<Dlss5Prefs, String> {
    let parsed = GitcPreset::from_str_id(preset)?;
    let eff = parsed.effective_options(manual).unwrap_or_default();
    eff.validate()?;
    let prefs = Dlss5Prefs {
        preset: parsed.as_str().to_string(),
        manual: eff,
    };
    let path = prefs_path(port)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(&prefs)
        .map_err(|e| format!("Failed to serialize DLSS 5 preferences: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write DLSS 5 preferences: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save DLSS 5 preferences: {e}"))?;
    Ok(prefs)
}

fn log_file_path(port: &PortInfo) -> Result<PathBuf, String> {
    Ok(logs_dir()?.join(format!("{GITC_MOD_ID}-{}.json", port.port_key)))
}

pub fn load_logs(port: &PortInfo) -> Vec<OperationLogEntry> {
    let Ok(path) = log_file_path(port) else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn append_log(port: &PortInfo, level: &str, action: &str, message: impl Into<String>) {
    let Ok(path) = log_file_path(port) else {
        return;
    };
    let mut logs = load_logs(port);
    logs.push(OperationLogEntry {
        timestamp_unix: now_unix(),
        level: level.to_string(),
        action: action.to_string(),
        message: message.into(),
    });
    if logs.len() > 80 {
        let drop_n = logs.len() - 80;
        logs.drain(0..drop_n);
    }
    if let Ok(json) = serde_json::to_string_pretty(&logs) {
        let _ = fs::write(&path, json);
    }
}

fn manifest_path(port: &PortInfo) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{}__{GITC_MOD_ID}.json", port.port_key)))
}

pub fn load_manifest(port: &PortInfo) -> Option<GitcManifest> {
    let path = manifest_path(port).ok()?;
    let raw = fs::read_to_string(&path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_manifest(port: &PortInfo, m: &GitcManifest) -> Result<(), String> {
    let path = manifest_path(port)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(m)
        .map_err(|e| format!("Failed to serialize DLSS 5 manifest: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write DLSS 5 manifest: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to finalize DLSS 5 manifest: {e}"))?;
    Ok(())
}

fn remove_manifest(port: &PortInfo) {
    if let Ok(path) = manifest_path(port) {
        let _ = fs::remove_file(path);
    }
}

fn prereqs_path(port: &PortInfo) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{}__{GITC_MOD_ID}-prereqs.json", port.port_key)))
}

fn load_prereqs(port: &PortInfo) -> GitcPrereqLedger {
    let Ok(path) = prereqs_path(port) else {
        return GitcPrereqLedger::default();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return GitcPrereqLedger::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_prereqs(port: &PortInfo, ledger: &GitcPrereqLedger) -> Result<(), String> {
    let path = prereqs_path(port)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(ledger)
        .map_err(|e| format!("Failed to serialize DLSS 5 prereqs ledger: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write DLSS 5 prereqs ledger: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to finalize DLSS 5 prereqs ledger: {e}"))?;
    Ok(())
}

fn remove_prereqs(port: &PortInfo) {
    if let Ok(path) = prereqs_path(port) {
        let _ = fs::remove_file(path);
    }
}

fn safe_backup_filename(rel: &str) -> String {
    let cleaned: String = rel
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{cleaned}.orig.bak")
}

/// Captures exact pre-Wiiz state (new file vs backup of user's original file) before writing
/// a prerequisite (`nvngx_dlssnr.dll`), so Uninstall removes new files and restores original files 1:1.
fn record_prereq_before_write(
    port: &PortInfo,
    role: &str,
    target: &Path,
    new_bytes: &[u8],
) -> Result<(), String> {
    let mut ledger = load_prereqs(port);
    let target_str = target.to_string_lossy().to_string();
    let written_hash = sha256_bytes(new_bytes);

    if let Some(existing) = ledger
        .files
        .iter_mut()
        .find(|f| f.target_path.eq_ignore_ascii_case(&target_str))
    {
        existing.written_sha256 = written_hash;
        return save_prereqs(port, &ledger);
    }

    let (created_by_wiiz, backup_path, original_sha256) = if target.is_file() {
        let orig_hash = sha256_file(target)?;
        let bdir = port_backups_dir(&port.port_key, GITC_MOD_ID)?;
        let fname = target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file.bin");
        let bak = bdir.join(format!("prereq_{role}_{fname}.orig.bak"));
        if !bak.is_file() {
            fs::copy(target, &bak)
                .map_err(|e| format!("Failed to back up {}: {e}", target.display()))?;
        }
        (false, Some(bak.to_string_lossy().to_string()), Some(orig_hash))
    } else {
        (true, None, None)
    };

    ledger.files.push(GitcPrereqRecord {
        role: role.to_string(),
        target_path: target_str,
        created_by_wiiz,
        backup_path,
        original_sha256,
        written_sha256: written_hash,
    });
    save_prereqs(port, &ledger)
}

fn remove_dir_if_empty(dir: &Path) {
    if dir.is_dir() {
        let is_empty = fs::read_dir(dir)
            .map(|mut d| d.next().is_none())
            .unwrap_or(false);
        if is_empty {
            let _ = fs::remove_dir(dir);
        }
    }
}

fn prune_empty_dirs_under(root: &Path) {
    if !root.is_dir() {
        return;
    }
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                prune_empty_dirs_under(&p);
            }
        }
    }
    remove_dir_if_empty(root);
}

fn emit_progress(app: Option<&AppHandle>, percent: u8, current: usize, total: usize) {
    if let Some(handle) = app {
        let _ = handle.emit(
            "wiiz://progress",
            ProgressEvent {
                mod_id: GITC_MOD_ID.to_string(),
                percent,
                current,
                total,
            },
        );
    }
}

fn safe_join(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let mut out = base.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(p) => out.push(p),
            _ => return Err(format!("Unsafe archive path rejected: {rel}")),
        }
    }
    Ok(out)
}

fn write_file_atomic(dest: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create folder {}: {e}", parent.display()))?;
    }
    let tmp = dest.with_extension("wiiztmp");
    {
        let mut f = fs::File::create(&tmp)
            .map_err(|e| format!("Cannot write to {} (check permissions or close the game): {e}", dest.display()))?;
        f.write_all(data)
            .map_err(|e| format!("Failed writing {}: {e}", dest.display()))?;
        f.sync_all().ok();
    }
    if dest.exists() {
        if let Err(e) = fs::remove_file(dest) {
            let _ = fs::remove_file(&tmp);
            return Err(format!(
                "Cannot replace {} — close the game if it is running ({e})",
                dest.display()
            ));
        }
    }
    fs::rename(&tmp, dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Failed to finalize {}: {e}", dest.display())
    })
}

fn test_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(".wiiz_write_probe.tmp");
    match fs::write(&probe, b"ok") {
        Ok(()) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Resolves the directory where the port's main `.exe` lives.
pub fn resolve_exe_dir(port: &PortInfo) -> PathBuf {
    if let Some(ref loader) = port.loader_dir {
        let p = PathBuf::from(loader);
        if p.is_dir() {
            return p;
        }
    }
    let root = PathBuf::from(&port.root_path);
    let bin = root.join("bin");
    if bin.is_dir()
        && (bin.join("larp.exe").is_file()
            || bin.join("vodka.exe").is_file()
            || bin.join("OptiScaler.ini").is_file())
    {
        return bin;
    }
    root
}

// ---- Lossless INI Parser / Editor for OptiScaler.ini ----

pub fn parse_ini_section(content: &str, target_section: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut in_target = false;
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let sec = line[1..line.len() - 1].trim();
            in_target = sec.eq_ignore_ascii_case(target_section);
            continue;
        }
        if in_target {
            if let Some((k, v)) = line.split_once('=') {
                out.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    out
}

fn find_key_ci<'a>(map: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    if let Some(v) = map.get(key) {
        return Some(v.as_str());
    }
    map.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.as_str())
}

/// Losslessly updates or inserts `updates` inside `[target_section]` in `content`.
/// Preserves every other section, key, comment, spacing style (`Key = val`), and blank line verbatim.
pub fn upsert_ini_section_keys(
    content: &str,
    target_section: &str,
    updates: &[(&str, &str)],
) -> String {
    let eol = if content.contains("\r\n") || content.is_empty() {
        "\r\n"
    } else {
        "\n"
    };

    let mut lines: Vec<String> = if content.is_empty() {
        Vec::new()
    } else {
        content.lines().map(|l| l.to_string()).collect()
    };

    let mut sec_start: Option<usize> = None;
    let mut sec_end: usize = lines.len();

    for (idx, raw) in lines.iter().enumerate() {
        let t = raw.trim();
        if t.starts_with('[') && t.ends_with(']') {
            let name = t[1..t.len() - 1].trim();
            if sec_start.is_none() {
                if name.eq_ignore_ascii_case(target_section) {
                    sec_start = Some(idx);
                }
            } else {
                sec_end = idx;
                break;
            }
        }
    }

    if let Some(start) = sec_start {
        let mut applied = vec![false; updates.len()];
        for line in &mut lines[(start + 1)..sec_end] {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                continue;
            }
            if let Some((k, _)) = trimmed.split_once('=') {
                let k_trim = k.trim();
                for (u_idx, (uk, uv)) in updates.iter().enumerate() {
                    if k_trim.eq_ignore_ascii_case(uk) {
                        *line = format!("{uk} = {uv}");
                        applied[u_idx] = true;
                        break;
                    }
                }
            }
        }
        let mut insert_at = sec_end;
        while insert_at > start + 1 && lines[insert_at - 1].trim().is_empty() {
            insert_at -= 1;
        }
        let mut missing_lines = Vec::new();
        for (u_idx, (uk, uv)) in updates.iter().enumerate() {
            if !applied[u_idx] {
                missing_lines.push(format!("{uk} = {uv}"));
            }
        }
        if !missing_lines.is_empty() {
            lines.splice(insert_at..insert_at, missing_lines);
        }
    } else {
        if !lines.is_empty() && !lines.last().map(|l| l.trim().is_empty()).unwrap_or(true) {
            lines.push(String::new());
        }
        lines.push(format!("[{target_section}]"));
        for (uk, uv) in updates {
            lines.push(format!("{uk} = {uv}"));
        }
    }

    let mut out = lines.join(eol);
    out.push_str(eol);
    out
}

/// Applies multi-section `(Section, Key, Value)` overrides to an `OptiScaler.ini` string,
/// returning the updated content and the exact `"Section.Key" -> Value` snapshot written.
pub fn apply_optiscaler_overrides(
    content: &str,
    overrides: &[(&'static str, &'static str, String)],
) -> (String, HashMap<String, String>) {
    let mut grouped: BTreeMap<&'static str, Vec<(&'static str, &str)>> = BTreeMap::new();
    let mut snapshot = HashMap::new();
    for (sec, key, val) in overrides {
        grouped.entry(*sec).or_default().push((*key, val.as_str()));
        snapshot.insert(format!("{sec}.{key}"), val.clone());
    }
    let mut current = content.to_string();
    for (sec, pairs) in grouped {
        current = upsert_ini_section_keys(&current, sec, &pairs);
    }
    (current, snapshot)
}

fn parse_bool_ini(raw: Option<&str>) -> Option<bool> {
    let s = raw?.trim().to_ascii_lowercase();
    match s.as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_working_scale_pct(raw: Option<&str>) -> Option<u32> {
    let s = raw?.trim();
    if s.eq_ignore_ascii_case("auto") {
        return Some(100);
    }
    let f: f32 = s.parse().ok()?;
    let pct = (f * 100.0).round() as i32;
    if pct <= 55 {
        Some(50)
    } else if pct <= 85 {
        Some(75)
    } else {
        Some(100)
    }
}

fn values_equivalent(expected: &str, actual: &str) -> bool {
    let e = expected.trim().to_ascii_lowercase();
    let a = actual.trim().to_ascii_lowercase();
    if e == a {
        return true;
    }
    // Numeric equivalence (e.g. "1.0" vs "1" vs "1.00")
    if let (Ok(ef), Ok(af)) = (e.parse::<f64>(), a.parse::<f64>()) {
        return (ef - af).abs() < 0.005;
    }
    false
}

/// Inspects live `OptiScaler.ini` without modifying anything and detects in-game user edits.
pub fn read_current_settings(
    ini_path: &Path,
    manifest: Option<&GitcManifest>,
) -> GitcCurrentSettings {
    let Ok(content) = fs::read_to_string(ini_path) else {
        return GitcCurrentSettings {
            ini_exists: false,
            nr_enabled: None,
            working_scale_pct: None,
            style: None,
            skin_protection: None,
            pass_count: None,
            fg_enabled: None,
            fg_multiplier: None,
            show_fps: None,
            user_modified: false,
        };
    };

    let dlssnr = parse_ini_section(&content, "DlssNr");
    let framegen = parse_ini_section(&content, "FrameGen");
    let xefg = parse_ini_section(&content, "XeFG");
    let menu = parse_ini_section(&content, "Menu");

    let nr_enabled = parse_bool_ini(find_key_ci(&dlssnr, "Enabled"));
    let working_scale_pct = parse_working_scale_pct(find_key_ci(&dlssnr, "WorkingScale"));
    let style = find_key_ci(&dlssnr, "Style").and_then(|v| v.parse::<u32>().ok());
    let skin_protection = parse_bool_ini(find_key_ci(&dlssnr, "SkinProtection"));
    let pass_count = find_key_ci(&dlssnr, "Passes").and_then(|v| v.parse::<u32>().ok());
    let fg_active_key = parse_bool_ini(find_key_ci(&framegen, "Enabled"));
    let fg_output = find_key_ci(&framegen, "FGOutput").map(|s| s.to_ascii_lowercase());
    let fg_enabled = match (fg_active_key, fg_output.as_deref()) {
        (Some(false), _) => Some(false),
        (Some(true), Some(out)) => Some(out != "nofg" && out != "auto"),
        (None, Some(out)) => Some(out != "nofg" && out != "auto"),
        _ => None,
    };
    let fg_multiplier = find_key_ci(&xefg, "InterpolationCount").and_then(|v| v.parse::<u32>().ok());
    let show_fps = parse_bool_ini(find_key_ci(&menu, "ShowFps"));

    // Detect if user changed any of Wiiz's applied keys in-game via Insert overlay
    let mut user_modified = false;
    if let Some(m) = manifest {
        if m.engine == ENGINE_OPTISCALER_F5 && !m.applied_snapshot.is_empty() {
            let mut section_cache: HashMap<String, HashMap<String, String>> = HashMap::new();
            for (sec_key, expected_val) in &m.applied_snapshot {
                let Some((sec, key)) = sec_key.split_once('.') else {
                    continue;
                };
                let sec_map = section_cache
                    .entry(sec.to_string())
                    .or_insert_with(|| parse_ini_section(&content, sec));
                match find_key_ci(sec_map, key) {
                    Some(actual) if values_equivalent(expected_val, actual) => {}
                    _ => {
                        user_modified = true;
                        break;
                    }
                }
            }
        }
    }

    GitcCurrentSettings {
        ini_exists: true,
        nr_enabled,
        working_scale_pct,
        style,
        skin_protection,
        pass_count,
        fg_enabled,
        fg_multiplier,
        show_fps,
        user_modified,
    }
}

// ---- Preflight & Hardware / Conflict Detection ----

fn detect_rtx50(gpu_name: &str) -> bool {
    let up = gpu_name.to_ascii_uppercase();
    up.contains("RTX 50") || up.contains("RTX50") || up.contains("RTX PRO 6000")
}

pub fn run_preflight(port: &PortInfo) -> GitcPreflightReport {
    let exe_dir = resolve_exe_dir(port);
    let writable = test_dir_writable(&exe_dir);
    let free_space_mb = win_native::free_disk_bytes(&exe_dir).map(|b| b / (1024 * 1024));
    let has_enough_space = win_native::free_disk_bytes(&exe_dir)
        .map(|b| b >= MIN_FREE_DISK_BYTES)
        .unwrap_or(true);

    // GPU + NVIDIA Driver detection (pure Win32 Registry + EnumDisplayDevicesW, zero subprocesses)
    let nv_reg = win_native::detect_nvidia_driver();
    let gpus = win_native::detect_gpus();
    let best_gpu = gpus
        .iter()
        .find(|(name, id)| {
            name.to_ascii_uppercase().contains("RTX")
                || name.to_ascii_uppercase().contains("NVIDIA")
                || id.to_ascii_uppercase().contains("VEN_10DE")
        })
        .or_else(|| gpus.first());

    let gpu_name = nv_reg
        .as_ref()
        .map(|(d, _)| d.clone())
        .filter(|d| !d.is_empty())
        .or_else(|| best_gpu.map(|(n, _)| n.clone()));
    let driver_version = nv_reg.as_ref().map(|(_, v)| v.clone());
    let driver_meets_min = driver_version
        .as_deref()
        .map(|v| driver_version_at_least(v, 616, 56))
        .unwrap_or(true);

    let is_nvidia = nv_reg.is_some()
        || best_gpu
            .map(|(n, id)| {
                n.to_ascii_uppercase().contains("NVIDIA")
                    || id.to_ascii_uppercase().contains("VEN_10DE")
            })
            .unwrap_or(false);
    let is_rtx = gpu_name
        .as_deref()
        .map(|n| n.to_ascii_uppercase().contains("RTX"))
        .unwrap_or(false);
    let is_rtx50 = gpu_name.as_deref().map(detect_rtx50).unwrap_or(false);

    let (recommended_nr_version, recommended_nr_reason_en, recommended_nr_reason_ar) = if is_rtx50 {
        (
            "310.9.16".to_string(),
            format!(
                "Recommended for your {} (original NVIDIA RTX 50 build)",
                gpu_name.as_deref().unwrap_or("RTX 50 GPU")
            ),
            format!(
                "النسخة الأصلية الموصى بها لكرتك {} (RTX 50)",
                gpu_name.as_deref().unwrap_or("RTX 50")
            ),
        )
    } else if is_rtx {
        (
            "310.9.16 (20/30/40/50)".to_string(),
            format!(
                "Recommended for your {} (RTX 20/30/40 compatibility build; also works on RTX 50)",
                gpu_name.as_deref().unwrap_or("RTX GPU")
            ),
            format!(
                "النسخة الموصى بها لكرتك {} (متوافقة مع RTX 20/30/40 وتعمل أيضاً على RTX 50)",
                gpu_name.as_deref().unwrap_or("RTX")
            ),
        )
    } else {
        (
            "310.9.16 (20/30/40/50)".to_string(),
            "Universal RTX 20/30/40/50 build (NVIDIA RTX GPU required)".to_string(),
            "النسخة الشاملة لكروت RTX 20/30/40/50 (يتطلب كرت NVIDIA RTX)".to_string(),
        )
    };

    // nvngx_dlssnr.dll status per OptiScaler-F5 INSTALL-DLSSNR.md:
    // Required directly beside OptiScaler (`<exe_dir>\nvngx_dlssnr.dll`).
    // If found in legacy `<exe_dir>\GITC-Uplift\nvngx_dlssnr.dll`, flag for 1-click / auto copy.
    let expected_nr_dll = exe_dir.join("nvngx_dlssnr.dll");
    let legacy_nr_dll = exe_dir.join("GITC-Uplift").join("nvngx_dlssnr.dll");

    let (nr_dll_status, resolved_nr_path, nr_dll_sha256) = if expected_nr_dll.is_file() {
        let hash = sha256_file(&expected_nr_dll).ok();
        ("present".to_string(), expected_nr_dll.clone(), hash)
    } else if legacy_nr_dll.is_file() {
        let hash = sha256_file(&legacy_nr_dll).ok();
        (
            "in_legacy_subfolder".to_string(),
            legacy_nr_dll.clone(),
            hash,
        )
    } else {
        ("missing".to_string(), expected_nr_dll.clone(), None)
    };

    let rhi_cached_nr_dll = find_rhi_cached_nr_dll();

    let legacy_gitc_present = exe_dir.join("gitc-uplift.addon64").is_file()
        || exe_dir.join("ReShade64.dll").is_file()
        || exe_dir.join("renodx-dlss5sliders.addon64").is_file();

    let existing_optiscaler_present =
        exe_dir.join("dxgi.dll").is_file() && exe_dir.join("OptiScaler.ini").is_file();

    let mut conflicts = Vec::new();

    // Check if an RTX 20/30/40 user accidentally has an RTX-50-only NVIDIA DLL
    if is_rtx && !is_rtx50 {
        if let Some(ref h) = nr_dll_sha256 {
            let hl = h.to_ascii_lowercase();
            if hl == SHA256_RTX50_ONLY_310_9_16 || hl == SHA256_RTX50_ONLY_310_8 {
                conflicts.push(GitcConflictItem {
                    kind: "wrong_nr_dll_gen".to_string(),
                    severity: "error".to_string(),
                    file_name: "nvngx_dlssnr.dll".to_string(),
                    file_path: resolved_nr_path.to_string_lossy().to_string(),
                    message_en: "This nvngx_dlssnr.dll is the RTX 50-only build and will not initialize on RTX 20/30/40.".to_string(),
                    message_ar: "ملف nvngx_dlssnr.dll الحالي مخصص لكروت RTX 50 فقط ولن يعمل على كروت RTX 20/30/40.".to_string(),
                    suggestion_en: "Download the '310.9.16 (20/30/40/50)' compatibility runtime from the Requirements panel.".to_string(),
                    suggestion_ar: "حمّل نسخة '310.9.16 (20/30/40/50)' المتوافقة مع جميع كروت RTX من خانة المتطلبات.".to_string(),
                });
            }
        }
    }

    // Warn about leftover ReShade / legacy GITC Uplift (known crash with f5low.dll!)
    if exe_dir.join("ReShade64.dll").is_file() || exe_dir.join("gitc-uplift.addon64").is_file() {
        conflicts.push(GitcConflictItem {
            kind: "reshade_conflict".to_string(),
            severity: "warn".to_string(),
            file_name: "ReShade64.dll".to_string(),
            file_path: exe_dir.join("ReShade64.dll").to_string_lossy().to_string(),
            message_en: "ReShade / legacy GITC Uplift files detected. ReShade conflicts with F5Low Frame Gen on VODKA.".to_string(),
            message_ar: "توجد ملفات ReShade / GITC القديمة والتي تتعارض مع F5Low Frame Gen وتسبب كراش.".to_string(),
            suggestion_en: "Wiiz will automatically clean up old Wiiz ReShade/GITC files safely when you install DLSS 5.".to_string(),
            suggestion_ar: "سيقوم Wiiz بتنظيف ملفات ReShade/GITC القديمة تلقائياً وبأمان عند تثبيت DLSS 5.".to_string(),
        });
    }

    // Check if an unmanaged OptiScaler is already present (will be safely backed up 1:1!)
    if existing_optiscaler_present && load_manifest(port).is_none() {
        conflicts.push(GitcConflictItem {
            kind: "existing_optiscaler".to_string(),
            severity: "info".to_string(),
            file_name: "dxgi.dll / OptiScaler.ini".to_string(),
            file_path: exe_dir.join("dxgi.dll").to_string_lossy().to_string(),
            message_en: "An existing OptiScaler installation was detected in this port folder.".to_string(),
            message_ar: "تم العثور على نسخة OptiScaler مثبتة مسبقاً داخل مجلد البورت.".to_string(),
            suggestion_en: "Wiiz will create a SHA-256 verified backup of your existing files before installing and restore them 1:1 if you uninstall.".to_string(),
            suggestion_ar: "سيحفظ Wiiz نسخة احتياطية كاملة من ملفاتك الحالية قبل التثبيت ويعيدها كما كانت 1:1 عند الإزالة.".to_string(),
        });
    }

    GitcPreflightReport {
        port_valid: port.valid && exe_dir.is_dir(),
        port_label: port.label.clone(),
        exe_dir: exe_dir.to_string_lossy().to_string(),
        writable,
        free_space_mb,
        has_enough_space,
        gpu_name,
        driver_version,
        driver_meets_min,
        recommended_nr_version,
        recommended_nr_reason_en,
        recommended_nr_reason_ar,
        is_nvidia,
        is_rtx,
        is_rtx50,
        nr_dll_status,
        nr_dll_path: resolved_nr_path.to_string_lossy().to_string(),
        nr_dll_sha256,
        rhi_cached_nr_dll,
        legacy_gitc_present,
        existing_optiscaler_present,
        conflicts,
    }
}

// ---- Official GitHub Release Resolution & Verified Downloads ----

fn cached_release_meta_path() -> Result<PathBuf, String> {
    Ok(cache_dir(OPTI_CACHE_BUCKET)?.join("latest-release.json"))
}

pub fn load_cached_release_info() -> Option<GitcReleaseInfo> {
    let path = cached_release_meta_path().ok()?;
    let raw = fs::read_to_string(&path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_cached_release_info(info: &GitcReleaseInfo) {
    if let Ok(path) = cached_release_meta_path() {
        if let Ok(json) = serde_json::to_string_pretty(info) {
            let _ = fs::write(&path, json);
        }
    }
}

fn parse_digest_sha256(asset: &serde_json::Value) -> Option<String> {
    let raw = asset.get("digest")?.as_str()?;
    let hex_part = raw.strip_prefix("sha256:").unwrap_or(raw).trim();
    if hex_part.len() == 64 && hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(hex_part.to_ascii_lowercase())
    } else {
        None
    }
}

fn curl_get_text(url: &str) -> Result<String, String> {
    let mut cmd = Command::new("curl.exe");
    no_window(&mut cmd);
    let out = cmd
        .args([
            "-sSL",
            "--fail",
            "--connect-timeout",
            "12",
            "--max-time",
            "25",
            "-H",
            "User-Agent: Wiiz-Launcher",
            "-H",
            "Accept: application/vnd.github+json",
            url,
        ])
        .output()
        .map_err(|e| format!("Failed to reach GitHub ({e})"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("Network request failed with status {}", out.status)
        } else {
            format!("Network request failed: {stderr}")
        });
    }
    String::from_utf8(out.stdout).map_err(|e| format!("Invalid UTF-8 response: {e}"))
}

fn curl_download_file_with_progress(
    url: &str,
    dest: &Path,
    expected_size: Option<u64>,
    app: Option<&AppHandle>,
    pct_start: u8,
    pct_end: u8,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to prepare cache folder: {e}"))?;
    }
    let tmp = dest.with_extension("part");
    let _ = fs::remove_file(&tmp);

    let mut cmd = Command::new("curl.exe");
    no_window(&mut cmd);
    cmd.args([
        "-sSL",
        "--fail",
        "--connect-timeout",
        "15",
        "--max-time",
        "600",
        "-H",
        "User-Agent: Wiiz-Launcher",
        url,
        "-o",
    ])
    .arg(&tmp)
    .stdout(Stdio::null())
    .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Download failed to start ({e})"))?;

    let span = pct_end.saturating_sub(pct_start) as f64;
    let mut last_pct = pct_start;
    emit_progress(app, pct_start, 0, 100);

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut err_buf = String::new();
                    if let Some(mut se) = child.stderr.take() {
                        let _ = se.read_to_string(&mut err_buf);
                    }
                    let _ = fs::remove_file(&tmp);
                    let stderr = err_buf.trim();
                    return Err(if stderr.is_empty() {
                        format!("Download failed (HTTP/network error: {status})")
                    } else {
                        format!("Download failed: {stderr}")
                    });
                }
                break;
            }
            Ok(None) => {
                if let (Some(exp), Ok(meta)) = (expected_size, fs::metadata(&tmp)) {
                    if exp > 0 {
                        let ratio = (meta.len() as f64 / exp as f64).clamp(0.0, 1.0);
                        let pct = pct_start + (ratio * span) as u8;
                        if pct != last_pct {
                            last_pct = pct;
                            emit_progress(app, pct, pct as usize, 100);
                        }
                    }
                }
                thread::sleep(Duration::from_millis(250));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = fs::remove_file(&tmp);
                return Err(format!("Download interrupted: {e}"));
            }
        }
    }

    let meta = fs::metadata(&tmp).map_err(|e| format!("Downloaded file missing: {e}"))?;
    if meta.len() == 0 {
        let _ = fs::remove_file(&tmp);
        return Err("Downloaded file is empty".to_string());
    }

    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&tmp, dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Failed to move downloaded file into cache: {e}")
    })?;
    emit_progress(app, pct_end, pct_end as usize, 100);
    Ok(())
}

/// Fetches the latest stable official `janblade/OptiScaler-F5-DLSSNR-Multipass` release from GitHub.
pub fn fetch_latest_gitc_release() -> Result<GitcReleaseInfo, String> {
    let raw = curl_get_text(OPTI_RELEASES_API)?;
    let releases: Vec<serde_json::Value> = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid GitHub releases response: {e}"))?;

    for rel in releases {
        let draft = rel.get("draft").and_then(|v| v.as_bool()).unwrap_or(false);
        let pre = rel
            .get("prerelease")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if draft || pre {
            continue;
        }
        let tag = rel
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let ver = tag.trim_start_matches('v').to_string();
        if ver.is_empty() || tag.eq_ignore_ascii_case("nightly") {
            continue;
        }
        let Some(assets) = rel.get("assets").and_then(|v| v.as_array()) else {
            continue;
        };

        // Pick main release archive (e.g. `v0.1.42-Optiscaler-F5.zip`), skipping `Optional-*.zip`
        let main_zip = assets.iter().find(|a| {
            let name = a
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            name.ends_with(".zip")
                && !name.starts_with("optional")
                && name.contains("optiscaler")
        });

        let Some(zip_asset) = main_zip else {
            continue;
        };

        let zip_name = zip_asset
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let zip_url = zip_asset
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let zip_size = zip_asset
            .get("size")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if zip_url.is_empty() {
            continue;
        }

        let info = GitcReleaseInfo {
            version: ver,
            tag_name: tag.to_string(),
            published_at: rel
                .get("published_at")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            changelog: rel
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            zip_url,
            zip_name,
            zip_size,
            zip_sha256: parse_digest_sha256(zip_asset),
            sums_url: None,
        };

        save_cached_release_info(&info);
        return Ok(info);
    }

    Err("No stable OptiScaler-F5 release archive found on GitHub".to_string())
}

fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Vec<u64> {
        s.trim_start_matches('v')
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse::<u64>().ok())
            .collect()
    };
    let va = parse(a);
    let vb = parse(b);
    let len = va.len().max(vb.len());
    for i in 0..len {
        let x = *va.get(i).unwrap_or(&0);
        let y = *vb.get(i).unwrap_or(&0);
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => continue,
            ord => return ord,
        }
    }
    std::cmp::Ordering::Equal
}

fn ensure_release_zip_cached(
    rel: &GitcReleaseInfo,
    app: Option<&AppHandle>,
) -> Result<PathBuf, String> {
    let cache = cache_dir(OPTI_CACHE_BUCKET)?;
    let zip_path = cache.join(&rel.zip_name);

    if zip_path.is_file() {
        if let Some(ref expected) = rel.zip_sha256 {
            if let Ok(actual) = sha256_file(&zip_path) {
                if actual.eq_ignore_ascii_case(expected) {
                    emit_progress(app, 68, 68, 100);
                    return Ok(zip_path);
                }
            }
            let _ = fs::remove_file(&zip_path);
        } else if fs::metadata(&zip_path).map(|m| m.len() > 0).unwrap_or(false) {
            emit_progress(app, 68, 68, 100);
            return Ok(zip_path);
        }
    }

    curl_download_file_with_progress(
        &rel.zip_url,
        &zip_path,
        if rel.zip_size > 0 { Some(rel.zip_size) } else { None },
        app,
        10,
        68,
    )?;

    if let Some(ref expected) = rel.zip_sha256 {
        let actual = sha256_file(&zip_path)?;
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(&zip_path);
            return Err(format!(
                "SHA-256 verification failed for {} (expected {}..., got {}...). Download aborted.",
                rel.zip_name,
                &expected[..12],
                &actual[..12]
            ));
        }
    }

    Ok(zip_path)
}

// ---- Archive Payload Extraction for OptiScaler-F5 ----

struct StagedOptiFile {
    role: String,
    rel_dest: String, // relative to exe_dir (forward slashes)
    bytes: Vec<u8>,
}

fn should_skip_opti_entry(norm: &str) -> bool {
    let lower = norm.to_ascii_lowercase();
    if lower.is_empty()
        || lower.starts_with("optional/")
        || lower.starts_with("redist/")
        || lower.starts_with("docs/")
        || lower.starts_with("licenses/")
        || lower.starts_with("__macosx/")
    {
        return true;
    }
    // Skip loose top-level installer scripts & markdown docs
    if !lower.contains('/') {
        if lower.ends_with(".bat")
            || lower.ends_with(".sh")
            || lower.ends_with(".ps1")
            || lower.ends_with(".md")
            || lower.ends_with(".txt")
            || lower == "license"
        {
            return true;
        }
    }
    false
}

/// Extracts and validates the runtime payload from an official `v*-Optiscaler-F5.zip`.
/// Maps `OptiScaler.dll` -> `dxgi.dll`, preserves `nvngx.dll_dlssnr.dll`, `OptiScaler.ini`, and `OptiScaler/*`.
fn extract_optiscaler_payload_from_zip(zip_path: &Path) -> Result<Vec<StagedOptiFile>, String> {
    let f = fs::File::open(zip_path)
        .map_err(|e| format!("Failed to open OptiScaler-F5 archive: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(f).map_err(|e| format!("Corrupted OptiScaler-F5 archive: {e}"))?;

    // Detect if all non-directory entries share a single wrapper folder (e.g. `v0.1.42-Optiscaler-F5/`)
    let mut entry_names: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to inspect archive entry {i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        entry_names.push(entry.name().replace('\\', "/"));
    }

    let common_prefix: Option<String> = if !entry_names.is_empty() {
        let first_seg = entry_names[0].split('/').next().unwrap_or("").to_string();
        if !first_seg.is_empty()
            && !first_seg.eq_ignore_ascii_case("optiscaler")
            && entry_names
                .iter()
                .all(|n| n.starts_with(&format!("{first_seg}/")))
        {
            Some(format!("{first_seg}/"))
        } else {
            None
        }
    } else {
        None
    };

    let mut staged = Vec::new();
    let mut has_proxy = false;
    let mut has_forwarder = false;
    let mut has_ini = false;
    let mut has_f5low = false;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read archive entry {i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry.name().replace('\\', "/");
        let stripped = match common_prefix {
            Some(ref pref) => raw_name.strip_prefix(pref.as_str()).unwrap_or(&raw_name),
            None => raw_name.as_str(),
        };
        let norm = stripped.trim_start_matches('/');
        if should_skip_opti_entry(norm) {
            continue;
        }

        let lower = norm.to_ascii_lowercase();
        let (role, rel_dest) = if lower == "optiscaler.dll" {
            has_proxy = true;
            ("proxy_dll".to_string(), "dxgi.dll".to_string())
        } else if lower == "nvngx.dll_dlssnr.dll" {
            has_forwarder = true;
            ("nr_forwarder".to_string(), "nvngx.dll_dlssnr.dll".to_string())
        } else if lower == "optiscaler.ini" {
            has_ini = true;
            ("config_ini".to_string(), "OptiScaler.ini".to_string())
        } else if lower.starts_with("optiscaler/") {
            if lower == "optiscaler/plugins/f5low.dll" {
                has_f5low = true;
            }
            ("runtime_asset".to_string(), norm.to_string())
        } else {
            continue;
        };

        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed to extract {norm}: {e}"))?;

        staged.push(StagedOptiFile {
            role,
            rel_dest,
            bytes: buf,
        });
    }

    if !has_proxy || !has_forwarder || !has_ini || !has_f5low {
        return Err(format!(
            "OptiScaler-F5 archive is missing required files (proxy={has_proxy}, forwarder={has_forwarder}, ini={has_ini}, f5low={has_f5low})"
        ));
    }

    Ok(staged)
}

// ---- Status Inspection & Update Check ----

pub fn inspect_gitc(port: &PortInfo) -> GitcStatusReport {
    let exe_dir = resolve_exe_dir(port);
    let ini_path = exe_dir.join("OptiScaler.ini");
    let preflight = run_preflight(port);
    let manifest = load_manifest(port);
    let cached_rel = load_cached_release_info();
    let logs = load_logs(port);
    let saved_prefs = load_dlss5_prefs(port);

    let latest_version = cached_rel.as_ref().map(|r| r.version.clone());

    if let Some(ref m) = manifest {
        let is_f5 = m.engine == ENGINE_OPTISCALER_F5;
        let file_count = m.owned_files.len() + m.modified_files.len();
        let present_owned = m
            .owned_files
            .iter()
            .filter(|f| Path::new(&f.target_path).is_file())
            .count();
        let present_mod = m
            .modified_files
            .iter()
            .filter(|f| Path::new(&f.target_path).is_file())
            .count();
        let present_count = present_owned + present_mod;
        let backup_count = m
            .modified_files
            .iter()
            .filter(|f| f.backup_path.as_ref().map(|p| Path::new(p).is_file()).unwrap_or(false))
            .count();

        let has_update = if is_f5 {
            latest_version
                .as_deref()
                .map(|lv| compare_semver(lv, &m.version) == std::cmp::Ordering::Greater)
                .unwrap_or(false)
        } else {
            true // Legacy GITC Uplift -> upgrade available to OptiScaler-F5
        };

        let status = if present_count == 0 {
            "not_installed"
        } else if present_count < file_count {
            "broken"
        } else if has_update {
            "update_available"
        } else {
            "installed"
        };

        let mut total_bytes: u64 = 0;
        for f in &m.owned_files {
            if let Ok(meta) = fs::metadata(&f.target_path) {
                total_bytes += meta.len();
            }
        }
        for f in &m.modified_files {
            if let Ok(meta) = fs::metadata(&f.target_path) {
                total_bytes += meta.len();
            }
        }

        let current_settings = read_current_settings(&ini_path, Some(m));

        return GitcStatusReport {
            status: status.to_string(),
            engine: if is_f5 {
                ENGINE_OPTISCALER_F5.to_string()
            } else {
                "legacy".to_string()
            },
            installed_version: Some(m.version.clone()),
            latest_version,
            has_update,
            initial_preset: Some(m.initial_preset.clone()),
            saved_prefs,
            file_count,
            present_count,
            backup_count,
            size_bytes: if total_bytes > 0 { Some(total_bytes) } else { None },
            current_settings,
            preflight,
            logs,
        };
    }

    let current_settings = read_current_settings(&ini_path, None);
    let size_bytes = cached_rel.as_ref().and_then(|r| {
        if r.zip_size > 0 {
            Some(r.zip_size)
        } else {
            None
        }
    });

    GitcStatusReport {
        status: "not_installed".to_string(),
        engine: "none".to_string(),
        installed_version: None,
        latest_version,
        has_update: false,
        initial_preset: None,
        saved_prefs,
        file_count: 0,
        present_count: 0,
        backup_count: 0,
        size_bytes,
        current_settings,
        preflight,
        logs,
    }
}

pub fn check_gitc_update(port: Option<&PortInfo>) -> Result<GitcUpdateInfo, String> {
    let rel = fetch_latest_gitc_release()?;
    let manifest = port.and_then(load_manifest);
    let current = manifest.as_ref().map(|m| m.version.clone());
    let has_update = match manifest {
        Some(ref m) if m.engine != ENGINE_OPTISCALER_F5 => true,
        Some(ref m) => compare_semver(&rel.version, &m.version) == std::cmp::Ordering::Greater,
        None => false,
    };

    if let Some(p) = port {
        append_log(
            p,
            "info",
            "check_update",
            format!(
                "Checked official OptiScaler-F5 releases: latest v{} (installed: {})",
                rel.version,
                current.as_deref().unwrap_or("none")
            ),
        );
    }

    Ok(GitcUpdateInfo {
        current_version: current,
        latest_version: rel.version,
        has_update,
        published_at: rel.published_at,
        changelog: rel.changelog,
        zip_url: rel.zip_url,
        zip_size: rel.zip_size,
        zip_sha256: rel.zip_sha256,
        sums_url: rel.sums_url,
    })
}

// ---- Legacy GITC Uplift / ReShade Safe Cleanup ----

fn cleanup_legacy_gitc_if_present(port: &PortInfo) -> Result<(), String> {
    let exe_dir = resolve_exe_dir(port);

    // First preserve `GITC-Uplift\nvngx_dlssnr.dll` into `<exe_dir>\nvngx_dlssnr.dll` if needed!
    let legacy_nr = exe_dir.join("GITC-Uplift").join("nvngx_dlssnr.dll");
    let root_nr = exe_dir.join("nvngx_dlssnr.dll");
    if legacy_nr.is_file() && !root_nr.is_file() {
        if let Ok(bytes) = fs::read(&legacy_nr) {
            if validate_x64_pe_dll(&bytes).is_ok() {
                let _ = record_prereq_before_write(port, "nr_dll", &root_nr, &bytes);
                let _ = write_file_atomic(&root_nr, &bytes);
                append_log(
                    port,
                    "ok",
                    "migrate_nr_dll",
                    format!(
                        "Copied nvngx_dlssnr.dll from GITC-Uplift\\ to {}",
                        root_nr.display()
                    ),
                );
            }
        }
    }

    // If a legacy manifest exists, run clean legacy removal first
    if let Some(m) = load_manifest(port) {
        if m.engine != ENGINE_OPTISCALER_F5 {
            uninstall_legacy_gitc(port, &m, true)?;
            return Ok(());
        }
    }

    // Even without a legacy manifest, clean any Wiiz-owned legacy prereqs (like ReShade64.dll)
    let prereqs = load_prereqs(port);
    let mut keep = Vec::new();
    let mut removed_legacy = false;
    for pr in prereqs.files {
        if matches!(pr.role.as_str(), "reshade_dll" | "reshade_ini_fix")
            || pr
                .target_path
                .to_ascii_lowercase()
                .contains("\\gitc-uplift\\")
        {
            let target = Path::new(&pr.target_path);
            if pr.created_by_wiiz {
                if target.is_file() {
                    let _ = fs::remove_file(target);
                    removed_legacy = true;
                }
            } else if let Some(ref bp) = pr.backup_path {
                if Path::new(bp).is_file() {
                    let _ = fs::copy(bp, target);
                    removed_legacy = true;
                }
            }
        } else {
            keep.push(pr);
        }
    }
    if removed_legacy {
        if keep.is_empty() {
            remove_prereqs(port);
        } else {
            let _ = save_prereqs(port, &GitcPrereqLedger { files: keep });
        }
        for name in ["ReShade.log", "ReShade.log1", "ReShade.log2", "ReShadePreset.ini"] {
            let p = exe_dir.join(name);
            if p.is_file() {
                let _ = fs::remove_file(&p);
            }
        }
        prune_empty_dirs_under(&exe_dir.join("GITC-Uplift"));
        prune_empty_dirs_under(&exe_dir.join("reshade-shaders"));
    }

    Ok(())
}

fn uninstall_legacy_gitc(
    port: &PortInfo,
    manifest: &GitcManifest,
    keep_root_nr_dll: bool,
) -> Result<(), String> {
    let protected = other_mods_protected_paths(port, GITC_MOD_ID);
    let exe_dir = PathBuf::from(&manifest.exe_dir);

    for owned in &manifest.owned_files {
        let key = owned.target_path.to_ascii_lowercase();
        if protected.contains(&key) {
            continue;
        }
        let p = Path::new(&owned.target_path);
        if p.is_file() {
            let _ = fs::remove_file(p);
        }
    }

    for mf in &manifest.modified_files {
        let key = mf.target_path.to_ascii_lowercase();
        if protected.contains(&key) {
            continue;
        }
        let target = Path::new(&mf.target_path);
        if mf.created_by_wiiz {
            if target.is_file() {
                let _ = fs::remove_file(target);
            }
        } else if let Some(ref bp) = mf.backup_path {
            if Path::new(bp).is_file() {
                let _ = fs::copy(bp, target);
            }
        }
    }

    let prereqs = load_prereqs(port);
    let mut remaining = Vec::new();
    for pr in prereqs.files {
        let target = Path::new(&pr.target_path);
        let is_root_nr = pr.role == "nr_dll"
            && target
                .parent()
                .map(|par| par == exe_dir.as_path())
                .unwrap_or(false);
        if keep_root_nr_dll && is_root_nr {
            remaining.push(pr);
            continue;
        }
        if pr.created_by_wiiz {
            if target.is_file() {
                let _ = fs::remove_file(target);
            }
        } else if let Some(ref bp) = pr.backup_path {
            if Path::new(bp).is_file() {
                let _ = fs::copy(bp, target);
            }
        }
    }

    for name in [
        "ReShade.log",
        "ReShade.log1",
        "ReShade.log2",
        "ReShadePreset.ini",
        "ReShade.ini",
    ] {
        let p = exe_dir.join(name);
        if p.is_file() && !protected.contains(&p.to_string_lossy().to_ascii_lowercase()) {
            let _ = fs::remove_file(&p);
        }
    }

    prune_empty_dirs_under(&exe_dir.join("GITC-Uplift"));
    prune_empty_dirs_under(&exe_dir.join("reshade-shaders"));

    remove_manifest(port);
    if remaining.is_empty() {
        remove_prereqs(port);
    } else {
        let _ = save_prereqs(port, &GitcPrereqLedger { files: remaining });
    }
    Ok(())
}

// ---- Core Transactional Install, Update, Customize, Uninstall, Verify ----

/// Installs `OptiScaler-F5 (DLSS 5 + F5Low Frame Gen)` from an extracted/cached zip archive.
/// Separated cleanly from network download so unit tests can verify every edge case offline!
pub fn install_from_zip(
    app: Option<&AppHandle>,
    port: &PortInfo,
    version: &str,
    zip_path: &Path,
    preset_id: &str,
    manual: Option<GitcManualOptions>,
) -> Result<GitcStatusReport, String> {
    let preset = GitcPreset::from_str_id(preset_id)?;
    let overrides = preset.resolve_ini_overrides(manual)?;

    let preflight = run_preflight(port);
    if !preflight.port_valid {
        return Err("Selected port folder is invalid or missing.".to_string());
    }
    if !preflight.writable {
        return Err(format!(
            "Cannot write to {} — check folder permissions.",
            preflight.exe_dir
        ));
    }
    if !preflight.has_enough_space {
        return Err("Not enough free disk space (at least 500 MB required).".to_string());
    }

    // Save preferences for future sessions
    let _ = save_dlss5_prefs(port, preset.as_str(), manual);

    // Clean up any legacy ReShade / GITC Uplift install safely (preserving nvngx_dlssnr.dll!)
    cleanup_legacy_gitc_if_present(port)?;

    emit_progress(app, 70, 70, 100);
    let mut staged = extract_optiscaler_payload_from_zip(zip_path)?;

    // Patch OptiScaler.ini ONCE with user's chosen preset/custom config (unless DeveloperDefault)
    let mut applied_snapshot = HashMap::new();
    if let Some(ref ovs) = overrides {
        if let Some(ini_entry) = staged.iter_mut().find(|f| f.role == "config_ini") {
            let original_text = String::from_utf8_lossy(&ini_entry.bytes).to_string();
            let (patched, snap) = apply_optiscaler_overrides(&original_text, ovs);
            ini_entry.bytes = patched.into_bytes();
            applied_snapshot = snap;
        }
    }

    let exe_dir = resolve_exe_dir(port);
    let protected = other_mods_protected_paths(port, GITC_MOD_ID);
    let backup_root = port_backups_dir(&port.port_key, GITC_MOD_ID)?;

    // Preserve any existing backups if reinstalling over an already-Wiiz-managed OptiScaler-F5
    let existing_manifest = load_manifest(port).filter(|m| m.engine == ENGINE_OPTISCALER_F5);
    let mut prev_modified_map: HashMap<String, GitcModifiedFile> = HashMap::new();
    if let Some(ref em) = existing_manifest {
        for mf in &em.modified_files {
            prev_modified_map.insert(mf.target_path.to_ascii_lowercase(), mf.clone());
        }
    }

    // Transactional write with full rollback stack
    let mut newly_created: Vec<PathBuf> = Vec::new();
    let mut overwritten_rollbacks: Vec<(PathBuf, PathBuf)> = Vec::new(); // (target, backup)
    let mut owned_files: Vec<GitcOwnedFile> = Vec::new();
    let mut modified_files: Vec<GitcModifiedFile> = Vec::new();

    let total_files = staged.len().max(1);
    let result: Result<(), String> = (|| {
        for (idx, item) in staged.iter().enumerate() {
            let dest = safe_join(&exe_dir, &item.rel_dest)?;
            let dest_str = dest.to_string_lossy().to_string();
            let dest_key = dest_str.to_ascii_lowercase();

            if protected.contains(&dest_key) {
                return Err(format!(
                    "Conflict: {} is owned by another Wiiz mod and will not be overwritten.",
                    dest.display()
                ));
            }

            let written_hash = sha256_bytes(&item.bytes);

            if let Some(prev) = prev_modified_map.get(&dest_key) {
                // Already backed up on first install — never overwrite original `.orig.bak`!
                write_file_atomic(&dest, &item.bytes)?;
                modified_files.push(GitcModifiedFile {
                    target_path: dest_str,
                    backup_path: prev.backup_path.clone(),
                    original_sha256: prev.original_sha256.clone(),
                    written_sha256: written_hash,
                    created_by_wiiz: prev.created_by_wiiz,
                });
            } else if dest.is_file()
                && existing_manifest
                    .as_ref()
                    .map(|em| {
                        em.owned_files
                            .iter()
                            .any(|of| of.target_path.eq_ignore_ascii_case(&dest_str))
                    })
                    .unwrap_or(false)
            {
                // Previously owned & created by Wiiz
                write_file_atomic(&dest, &item.bytes)?;
                owned_files.push(GitcOwnedFile {
                    role: item.role.clone(),
                    target_path: dest_str,
                    sha256: written_hash,
                });
            } else if dest.is_file() {
                // Pre-existing user file -> create SHA-256 verified backup before replacing!
                let orig_hash = sha256_file(&dest)?;
                let bak_path = backup_root.join(safe_backup_filename(&item.rel_dest));
                if !bak_path.is_file() {
                    fs::copy(&dest, &bak_path).map_err(|e| {
                        format!("Failed to back up existing {}: {e}", dest.display())
                    })?;
                }
                write_file_atomic(&dest, &item.bytes)?;
                overwritten_rollbacks.push((dest.clone(), bak_path.clone()));
                modified_files.push(GitcModifiedFile {
                    target_path: dest_str,
                    backup_path: Some(bak_path.to_string_lossy().to_string()),
                    original_sha256: Some(orig_hash),
                    written_sha256: written_hash,
                    created_by_wiiz: false,
                });
            } else {
                // Brand new file created by Wiiz
                write_file_atomic(&dest, &item.bytes)?;
                newly_created.push(dest.clone());
                owned_files.push(GitcOwnedFile {
                    role: item.role.clone(),
                    target_path: dest_str,
                    sha256: written_hash,
                });
            }

            let pct = 72 + (((idx + 1) * 26) / total_files) as u8;
            emit_progress(app, pct.min(98), idx + 1, total_files);
        }
        Ok(())
    })();

    if let Err(err) = result {
        // FULL ROLLBACK — leave port 100% untouched
        for (target, bak) in overwritten_rollbacks.into_iter().rev() {
            if bak.is_file() {
                let _ = fs::copy(&bak, &target);
            }
        }
        for created in newly_created.into_iter().rev() {
            let _ = fs::remove_file(&created);
        }
        prune_empty_dirs_under(&exe_dir.join("OptiScaler"));
        append_log(
            port,
            "error",
            "install_rollback",
            format!("Install failed and rolled back cleanly: {err}"),
        );
        return Err(err);
    }

    let manifest = GitcManifest {
        mod_id: GITC_MOD_ID.to_string(),
        engine: ENGINE_OPTISCALER_F5.to_string(),
        version: version.to_string(),
        port_key: port.port_key.clone(),
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        exe_dir: exe_dir.to_string_lossy().to_string(),
        addon_dir: String::new(),
        shader_dir: String::new(),
        reshade_ini_path: String::new(),
        optiscaler_ini_path: exe_dir.join("OptiScaler.ini").to_string_lossy().to_string(),
        installed_at_unix: now_unix(),
        initial_preset: preset.as_str().to_string(),
        preset_applied_once: true,
        applied_snapshot,
        neural_sliders_installed: false,
        neural_sliders_version: None,
        owned_files,
        modified_files,
    };

    save_manifest(port, &manifest)?;
    emit_progress(app, 100, total_files, total_files);

    append_log(
        port,
        "ok",
        "install",
        format!(
            "Installed DLSS 5 + Frame Gen (OptiScaler-F5 v{version}, preset: {}, {} new files, {} backed up)",
            preset.as_str(),
            manifest.owned_files.len(),
            manifest.modified_files.len()
        ),
    );

    Ok(inspect_gitc(port))
}

/// Public Tauri entry point: downloads latest verified `OptiScaler-F5` release & installs it.
pub fn install_gitc(
    app: Option<&AppHandle>,
    port: &PortInfo,
    preset_id: &str,
    manual: Option<GitcManualOptions>,
    _install_neural_sliders: bool,
) -> Result<GitcStatusReport, String> {
    emit_progress(app, 3, 0, 100);
    let rel = match fetch_latest_gitc_release() {
        Ok(r) => r,
        Err(net_err) => {
            if let Some(cached) = load_cached_release_info() {
                cached
            } else {
                return Err(format!(
                    "Could not fetch OptiScaler-F5 release from GitHub: {net_err}"
                ));
            }
        }
    };
    emit_progress(app, 8, 8, 100);
    let zip_path = ensure_release_zip_cached(&rel, app)?;
    install_from_zip(app, port, &rel.version, &zip_path, preset_id, manual)
}

/// Updates an existing `OptiScaler-F5` installation from a new zip archive while STRICTLY preserving
/// the user's `OptiScaler.ini` (never overwrites in-game edits or re-applies presets!).
pub fn update_from_zip(
    app: Option<&AppHandle>,
    port: &PortInfo,
    new_version: &str,
    zip_path: &Path,
) -> Result<GitcStatusReport, String> {
    let mut manifest = load_manifest(port)
        .ok_or_else(|| "DLSS 5 is not installed on this port".to_string())?;

    // If upgrading from legacy ReShade GITC Uplift, perform full clean migration instead
    if manifest.engine != ENGINE_OPTISCALER_F5 {
        let prefs = load_dlss5_prefs(port);
        return install_from_zip(
            app,
            port,
            new_version,
            zip_path,
            &prefs.preset,
            Some(prefs.manual),
        );
    }

    let exe_dir = PathBuf::from(&manifest.exe_dir);
    let protected = other_mods_protected_paths(port, GITC_MOD_ID);
    let backup_root = port_backups_dir(&port.port_key, GITC_MOD_ID)?;
    let staged = extract_optiscaler_payload_from_zip(zip_path)?;

    let mut existing_owned: HashMap<String, GitcOwnedFile> = manifest
        .owned_files
        .iter()
        .map(|f| (f.target_path.to_ascii_lowercase(), f.clone()))
        .collect();
    let mut existing_modified: HashMap<String, GitcModifiedFile> = manifest
        .modified_files
        .iter()
        .map(|f| (f.target_path.to_ascii_lowercase(), f.clone()))
        .collect();

    let mut new_owned: Vec<GitcOwnedFile> = Vec::new();
    let mut new_modified: Vec<GitcModifiedFile> = Vec::new();
    let mut keep_keys: HashSet<String> = HashSet::new();

    let total = staged.len().max(1);
    for (idx, item) in staged.iter().enumerate() {
        let dest = safe_join(&exe_dir, &item.rel_dest)?;
        let dest_str = dest.to_string_lossy().to_string();
        let dest_key = dest_str.to_ascii_lowercase();
        keep_keys.insert(dest_key.clone());

        // CRITICAL: Never overwrite OptiScaler.ini on update (preserves all user in-game edits!)
        if item.role == "config_ini" && dest.is_file() {
            if let Some(of) = existing_owned.remove(&dest_key) {
                new_owned.push(of);
            } else if let Some(mf) = existing_modified.remove(&dest_key) {
                new_modified.push(mf);
            }
            continue;
        }

        if protected.contains(&dest_key) {
            continue;
        }

        let written_hash = sha256_bytes(&item.bytes);
        if let Some(mut mf) = existing_modified.remove(&dest_key) {
            write_file_atomic(&dest, &item.bytes)?;
            mf.written_sha256 = written_hash;
            new_modified.push(mf);
        } else if existing_owned.remove(&dest_key).is_some() {
            write_file_atomic(&dest, &item.bytes)?;
            new_owned.push(GitcOwnedFile {
                role: item.role.clone(),
                target_path: dest_str,
                sha256: written_hash,
            });
        } else if dest.is_file() {
            let orig_hash = sha256_file(&dest)?;
            let bak_path = backup_root.join(safe_backup_filename(&item.rel_dest));
            if !bak_path.is_file() {
                fs::copy(&dest, &bak_path)
                    .map_err(|e| format!("Failed to back up {}: {e}", dest.display()))?;
            }
            write_file_atomic(&dest, &item.bytes)?;
            new_modified.push(GitcModifiedFile {
                target_path: dest_str,
                backup_path: Some(bak_path.to_string_lossy().to_string()),
                original_sha256: Some(orig_hash),
                written_sha256: written_hash,
                created_by_wiiz: false,
            });
        } else {
            write_file_atomic(&dest, &item.bytes)?;
            new_owned.push(GitcOwnedFile {
                role: item.role.clone(),
                target_path: dest_str,
                sha256: written_hash,
            });
        }

        let pct = 72 + (((idx + 1) * 26) / total) as u8;
        emit_progress(app, pct.min(98), idx + 1, total);
    }

    // Remove obsolete owned files that were dropped in the new release
    for (old_key, old_owned) in existing_owned {
        if !keep_keys.contains(&old_key) && !protected.contains(&old_key) {
            let p = Path::new(&old_owned.target_path);
            if p.is_file() {
                let _ = fs::remove_file(p);
            }
        }
    }
    // Keep any remaining modified_files records (restorable on uninstall)
    for (_, rem_mod) in existing_modified {
        new_modified.push(rem_mod);
    }

    manifest.version = new_version.to_string();
    manifest.owned_files = new_owned;
    manifest.modified_files = new_modified;
    save_manifest(port, &manifest)?;
    emit_progress(app, 100, total, total);

    append_log(
        port,
        "ok",
        "update",
        format!("Updated DLSS 5 (OptiScaler-F5) to v{new_version} — OptiScaler.ini preserved untouched"),
    );

    Ok(inspect_gitc(port))
}

pub fn update_gitc(app: Option<&AppHandle>, port: &PortInfo) -> Result<GitcStatusReport, String> {
    emit_progress(app, 5, 0, 100);
    let rel = fetch_latest_gitc_release()?;
    let zip_path = ensure_release_zip_cached(&rel, app)?;
    update_from_zip(app, port, &rel.version, &zip_path)
}

/// Explicitly changes preset / manual customization on an already-installed DLSS 5 port
/// (or saves pre-install preferences when not installed yet!).
pub fn change_gitc_preset(
    port: &PortInfo,
    preset_id: &str,
    manual: Option<GitcManualOptions>,
) -> Result<GitcStatusReport, String> {
    let preset = GitcPreset::from_str_id(preset_id)?;
    let _ = save_dlss5_prefs(port, preset.as_str(), manual);

    let Some(mut manifest) = load_manifest(port) else {
        // Not installed yet — preferences saved cleanly in AppData without touching the port folder!
        return Ok(inspect_gitc(port));
    };

    if manifest.engine != ENGINE_OPTISCALER_F5 {
        return Err("Please install or update to the new DLSS 5 (OptiScaler-F5) engine first.".to_string());
    }

    let overrides = preset.resolve_ini_overrides(manual)?;
    let ini_path = PathBuf::from(&manifest.optiscaler_ini_path);

    if let Some(ref ovs) = overrides {
        let current = fs::read_to_string(&ini_path).unwrap_or_default();
        let (updated, snapshot) = apply_optiscaler_overrides(&current, ovs);
        let new_bytes = updated.as_bytes();
        write_file_atomic(&ini_path, new_bytes)?;
        let new_hash = sha256_bytes(new_bytes);

        let ini_key = ini_path.to_string_lossy().to_ascii_lowercase();
        for of in &mut manifest.owned_files {
            if of.target_path.eq_ignore_ascii_case(&ini_key) {
                of.sha256 = new_hash.clone();
            }
        }
        for mf in &mut manifest.modified_files {
            if mf.target_path.eq_ignore_ascii_case(&ini_key) {
                mf.written_sha256 = new_hash.clone();
            }
        }
        manifest.applied_snapshot = snapshot;
    } else {
        // Developer Default: do not force overrides; clear snapshot
        manifest.applied_snapshot.clear();
    }

    manifest.initial_preset = preset.as_str().to_string();
    save_manifest(port, &manifest)?;

    append_log(
        port,
        "ok",
        "customize",
        format!("Applied DLSS 5 customization ({}) to OptiScaler.ini", preset.as_str()),
    );

    Ok(inspect_gitc(port))
}

/// 100% Clean Uninstall:
/// 1. Verifies SHA-256 of EVERY backup BEFORE touching anything.
/// 2. Restores every pre-existing file 1:1 from backup.
/// 3. Deletes every file Wiiz newly created (`dxgi.dll`, `OptiScaler.ini`, `nvngx.dll_dlssnr.dll`, `OptiScaler/*`, `nvngx_dlssnr.dll`).
/// 4. Removes runtime logs (`OptiScaler.log`, `f5low.log`) only if Wiiz owned `dxgi.dll`.
/// 5. Prunes every empty directory created by Wiiz.
/// 6. Never touches VODKA/game files or other Wiiz mods (`wiiz-menu`, `wiiz-localization`).
pub fn uninstall_gitc(port: &PortInfo) -> Result<GitcStatusReport, String> {
    let Some(manifest) = load_manifest(port) else {
        // Still clean any orphaned prereqs if present
        let _ = cleanup_legacy_gitc_if_present(port);
        return Ok(inspect_gitc(port));
    };

    if manifest.engine != ENGINE_OPTISCALER_F5 {
        uninstall_legacy_gitc(port, &manifest, false)?;
        if let Ok(bdir) = port_backups_dir(&port.port_key, GITC_MOD_ID) {
            let _ = fs::remove_dir_all(bdir);
        }
        append_log(port, "ok", "uninstall", "Uninstalled legacy GITC Uplift cleanly");
        return Ok(inspect_gitc(port));
    }

    let protected = other_mods_protected_paths(port, GITC_MOD_ID);
    let exe_dir = PathBuf::from(&manifest.exe_dir);
    let prereqs = load_prereqs(port);

    // STEP 1: Verify integrity of ALL backups BEFORE modifying a single file on disk!
    for mf in &manifest.modified_files {
        if protected.contains(&mf.target_path.to_ascii_lowercase()) {
            continue;
        }
        if !mf.created_by_wiiz {
            if let (Some(ref bp), Some(ref expected)) = (&mf.backup_path, &mf.original_sha256) {
                let bpath = Path::new(bp);
                if !bpath.is_file() {
                    return Err(format!(
                        "Backup missing for {}; aborting uninstall to protect your original files.",
                        mf.target_path
                    ));
                }
                let actual = sha256_file(bpath)?;
                if !actual.eq_ignore_ascii_case(expected) {
                    return Err(format!(
                        "Backup integrity check failed for {}; aborting uninstall.",
                        mf.target_path
                    ));
                }
            }
        }
    }
    for pr in &prereqs.files {
        if protected.contains(&pr.target_path.to_ascii_lowercase()) {
            continue;
        }
        if !pr.created_by_wiiz {
            if let (Some(ref bp), Some(ref expected)) = (&pr.backup_path, &pr.original_sha256) {
                let bpath = Path::new(bp);
                if !bpath.is_file() {
                    return Err(format!(
                        "Backup missing for {}; aborting uninstall.",
                        pr.target_path
                    ));
                }
                let actual = sha256_file(bpath)?;
                if !actual.eq_ignore_ascii_case(expected) {
                    return Err(format!(
                        "Backup integrity check failed for {}; aborting uninstall.",
                        pr.target_path
                    ));
                }
            }
        }
    }

    let mut removed_count = 0usize;
    let mut restored_count = 0usize;
    let mut skipped_shared = 0usize;
    let wiiz_owned_proxy = manifest.owned_files.iter().any(|f| f.role == "proxy_dll");

    // STEP 2: Remove every file newly created by Wiiz
    for owned in &manifest.owned_files {
        let key = owned.target_path.to_ascii_lowercase();
        if protected.contains(&key) {
            skipped_shared += 1;
            continue;
        }
        let target = Path::new(&owned.target_path);
        if target.is_file() {
            fs::remove_file(target).map_err(|e| {
                format!(
                    "Cannot remove {} — close the game if it is running ({e})",
                    target.display()
                )
            })?;
            removed_count += 1;
        }
    }

    // STEP 3: Restore every pre-existing user file 1:1 from verified backup
    for mf in &manifest.modified_files {
        let key = mf.target_path.to_ascii_lowercase();
        if protected.contains(&key) {
            skipped_shared += 1;
            continue;
        }
        let target = Path::new(&mf.target_path);
        if mf.created_by_wiiz {
            if target.is_file() {
                let _ = fs::remove_file(target);
                removed_count += 1;
            }
        } else if let Some(ref bp) = mf.backup_path {
            let bpath = Path::new(bp);
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::copy(bpath, target)
                .map_err(|e| format!("Failed to restore {}: {e}", target.display()))?;
            restored_count += 1;
        }
    }

    // STEP 4: Clean or restore prereqs (e.g. nvngx_dlssnr.dll)
    let mut remaining_prereqs = Vec::new();
    for pr in prereqs.files {
        let key = pr.target_path.to_ascii_lowercase();
        if protected.contains(&key) {
            skipped_shared += 1;
            remaining_prereqs.push(pr);
            continue;
        }
        let target = Path::new(&pr.target_path);
        if pr.created_by_wiiz {
            if target.is_file() {
                fs::remove_file(target).map_err(|e| {
                    format!(
                        "Cannot remove {} — close the game if it is running ({e})",
                        target.display()
                    )
                })?;
                removed_count += 1;
            }
        } else if let Some(ref bp) = pr.backup_path {
            let bpath = Path::new(bp);
            fs::copy(bpath, target)
                .map_err(|e| format!("Failed to restore {}: {e}", target.display()))?;
            restored_count += 1;
        }
    }

    // STEP 5: Clean runtime logs created by OptiScaler/F5Low ONLY if Wiiz owned dxgi.dll
    if wiiz_owned_proxy {
        for log_rel in ["OptiScaler.log", "f5low.log", "OptiScaler\\plugins\\f5low.log"] {
            let lp = exe_dir.join(log_rel);
            let lkey = lp.to_string_lossy().to_ascii_lowercase();
            if lp.is_file() && !protected.contains(&lkey) {
                let _ = fs::remove_file(&lp);
            }
        }
    }

    // STEP 6: Prune empty directories bottom-up (never removes non-empty user dirs!)
    prune_empty_dirs_under(&exe_dir.join("OptiScaler"));
    prune_empty_dirs_under(&exe_dir.join("GITC-Uplift"));

    // STEP 7: Remove manifest, prereqs ledger, and backup directory
    remove_manifest(port);
    if remaining_prereqs.is_empty() {
        remove_prereqs(port);
        if let Ok(bdir) = port_backups_dir(&port.port_key, GITC_MOD_ID) {
            let _ = fs::remove_dir_all(bdir);
        }
    } else {
        let _ = save_prereqs(
            port,
            &GitcPrereqLedger {
                files: remaining_prereqs,
            },
        );
    }

    append_log(
        port,
        "ok",
        "uninstall",
        format!(
            "Cleanly uninstalled DLSS 5 ({removed_count} removed, {restored_count} restored 1:1, {skipped_shared} shared preserved)"
        ),
    );

    Ok(inspect_gitc(port))
}

/// Verifies integrity of every installed DLSS 5 file + runtime dependencies + backups.
pub fn verify_gitc(port: &PortInfo) -> Result<GitcVerifyReport, String> {
    let manifest = load_manifest(port)
        .ok_or_else(|| "DLSS 5 is not installed on this port".to_string())?;
    let preflight = run_preflight(port);
    let exe_dir = PathBuf::from(&manifest.exe_dir);

    let mut ok = 0usize;
    let mut missing = 0usize;
    let mut modified = 0usize;
    let mut backups_ok = 0usize;

    for owned in &manifest.owned_files {
        let p = Path::new(&owned.target_path);
        if !p.is_file() {
            missing += 1;
            continue;
        }
        // User is allowed to edit OptiScaler.ini in-game via Insert — never flag it as broken!
        if owned.role == "config_ini" {
            ok += 1;
            continue;
        }
        match sha256_file(p) {
            Ok(h) if h.eq_ignore_ascii_case(&owned.sha256) => ok += 1,
            _ => modified += 1,
        }
    }

    for mf in &manifest.modified_files {
        let p = Path::new(&mf.target_path);
        if !p.is_file() {
            missing += 1;
            continue;
        }
        let is_ini = p
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.eq_ignore_ascii_case("OptiScaler.ini"))
            .unwrap_or(false);
        if is_ini {
            ok += 1;
        } else {
            match sha256_file(p) {
                Ok(h) if h.eq_ignore_ascii_case(&mf.written_sha256) => ok += 1,
                _ => modified += 1,
            }
        }
        if let (Some(ref bp), Some(ref orig)) = (&mf.backup_path, &mf.original_sha256) {
            if let Ok(bh) = sha256_file(Path::new(bp)) {
                if bh.eq_ignore_ascii_case(orig) {
                    backups_ok += 1;
                }
            }
        }
    }

    let total = manifest.owned_files.len() + manifest.modified_files.len();
    let nr_dll_present = preflight.nr_dll_status == "present";
    let forwarder_present = exe_dir.join("nvngx.dll_dlssnr.dll").is_file();
    let f5low_present = exe_dir.join("OptiScaler").join("plugins").join("f5low.dll").is_file();
    let intact = missing == 0 && modified == 0 && total > 0 && forwarder_present && f5low_present;

    append_log(
        port,
        if intact { "ok" } else { "warn" },
        "verify",
        format!(
            "Verification: {ok}/{total} intact, {missing} missing, {modified} modified, {backups_ok} backups ok (nvngx_dlssnr.dll: {})",
            preflight.nr_dll_status
        ),
    );

    Ok(GitcVerifyReport {
        total,
        ok,
        missing,
        modified,
        nr_dll_present,
        forwarder_present,
        f5low_present,
        backups_ok,
        intact,
    })
}

// ---- nvngx_dlssnr.dll Management (OptiScaler-F5 root path: <exe_dir>\nvngx_dlssnr.dll) ----

fn validate_x64_pe_dll(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 0x100 || &bytes[0..2] != b"MZ" {
        return Err("File is not a valid Windows DLL (missing MZ header)".to_string());
    }
    let pe_off = u32::from_le_bytes([bytes[0x3c], bytes[0x3d], bytes[0x3e], bytes[0x3f]]) as usize;
    if pe_off + 24 > bytes.len() || &bytes[pe_off..pe_off + 4] != b"PE\0\0" {
        return Err("File is not a valid Windows PE DLL".to_string());
    }
    let machine = u16::from_le_bytes([bytes[pe_off + 4], bytes[pe_off + 5]]);
    if machine != 0x8664 {
        return Err("DLL is not a 64-bit (x64) binary".to_string());
    }
    Ok(())
}

fn find_rhi_cached_nr_dll() -> Option<String> {
    let local = dirs::data_local_dir()?;
    let rhi_root = local.join("RHI");
    if !rhi_root.is_dir() {
        return None;
    }
    let mut stack = vec![rhi_root];
    let mut visited = 0usize;
    while let Some(dir) = stack.pop() {
        if visited > 120 {
            break;
        }
        visited += 1;
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if name.eq_ignore_ascii_case("nvngx_dlssnr.dll") {
                        return Some(p.to_string_lossy().to_string());
                    }
                }
            } else if p.is_dir() {
                stack.push(p);
            }
        }
    }
    None
}

pub fn list_nr_dll_versions() -> Result<Vec<NrDllVersionOption>, String> {
    let raw = curl_get_text(RHI_DLSS_MANIFEST_URL)?;
    let doc: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid RHI dlss_manifest.json: {e}"))?;
    let arr = doc
        .get("dlssnr")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "No dlssnr entries found in RHI manifest".to_string())?;

    let mut out = Vec::new();
    for item in arr {
        let Some(ver) = item.get("version").and_then(|v| v.as_str()) else {
            continue;
        };
        if !ver.eq_ignore_ascii_case(NR_RTX50_VERSION)
            && !ver.eq_ignore_ascii_case(NR_CROSSGEN_VERSION)
        {
            continue;
        }
        let Some(url) = item.get("url").and_then(|v| v.as_str()) else {
            continue;
        };
        if !url.starts_with(RHI_ALLOWED_RELEASE_PREFIX) {
            continue;
        }
        out.push(NrDllVersionOption {
            version: ver.to_string(),
            url: url.to_string(),
        });
    }
    if out.is_empty() {
        return Err("No valid NR DLL versions available in RHI manifest".to_string());
    }
    Ok(out)
}

/// Downloads a verified `nvngx_dlssnr.dll` build from RHI's official release manifest and installs
/// it directly to `<exe_dir>\nvngx_dlssnr.dll` (per OptiScaler-F5 `INSTALL-DLSSNR.md`).
pub fn install_nr_dll_version(
    port: &PortInfo,
    version: &str,
    url: &str,
) -> Result<GitcStatusReport, String> {
    if !url.starts_with(RHI_ALLOWED_RELEASE_PREFIX) {
        return Err("Rejected untrusted download URL for nvngx_dlssnr.dll".to_string());
    }
    let preflight = run_preflight(port);
    if !preflight.port_valid || !preflight.writable {
        return Err("Target port folder is invalid or not writable".to_string());
    }

    let safe_ver: String = version
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cache = cache_dir(OPTI_CACHE_BUCKET)?;
    let zip_path = cache.join(format!("nvngx_dlssnr_{safe_ver}.zip"));

    if !zip_path.is_file() {
        curl_download_file_with_progress(url, &zip_path, None, None, 0, 100)?;
    }

    let zfile = fs::File::open(&zip_path)
        .map_err(|e| format!("Failed to open downloaded NR DLL archive: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(zfile).map_err(|e| format!("Corrupted NR DLL archive: {e}"))?;

    let mut dll_bytes: Option<Vec<u8>> = None;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read NR DLL archive entry: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let fname = Path::new(entry.name())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if fname.eq_ignore_ascii_case("nvngx_dlssnr.dll") {
            let mut buf = Vec::new();
            entry
                .read_to_end(&mut buf)
                .map_err(|e| format!("Failed to extract nvngx_dlssnr.dll: {e}"))?;
            dll_bytes = Some(buf);
            break;
        }
    }

    let bytes = dll_bytes.ok_or_else(|| "Archive did not contain nvngx_dlssnr.dll".to_string())?;
    validate_x64_pe_dll(&bytes)?;

    let exe_dir = resolve_exe_dir(port);
    let dest = exe_dir.join("nvngx_dlssnr.dll");

    let hash = sha256_bytes(&bytes);
    let expected_hash = if version.eq_ignore_ascii_case(NR_RTX50_VERSION) {
        SHA256_RTX50_ONLY_310_9_16
    } else if version.eq_ignore_ascii_case(NR_CROSSGEN_VERSION) {
        SHA256_RTX20_30_40_COMPAT_310_9_16
    } else {
        return Err(format!("Unsupported Neural Rendering version: {version}"));
    };
    if !hash.eq_ignore_ascii_case(expected_hash) {
        return Err(format!(
            "Neural Rendering runtime verification failed for {version} (expected {}..., got {}...).",
            &expected_hash[..12],
            &hash[..12]
        ));
    }
    record_prereq_before_write(port, "nr_dll", &dest, &bytes)?;
    write_file_atomic(&dest, &bytes)?;

    append_log(
        port,
        "ok",
        "install_nr_dll",
        format!(
            "Installed nvngx_dlssnr.dll ({version}) to {} (SHA-256: {}...)",
            dest.display(),
            &hash[..12]
        ),
    );

    Ok(inspect_gitc(port))
}

/// Automatically picks and installs the exact recommended `nvngx_dlssnr.dll` build
/// for the user's detected GPU (RTX 50 -> original `310.9.16`, RTX 20/30/40 ->
/// cross-generation `310.9.16 (20/30/40/50)`, which also works on RTX 50).
pub fn install_recommended_nr_dll(port: &PortInfo) -> Result<GitcStatusReport, String> {
    let preflight = run_preflight(port);
    let versions = list_nr_dll_versions()?;
    let target_ver = preflight.recommended_nr_version.as_str();

    let chosen = versions
        .iter()
        .find(|v| v.version.eq_ignore_ascii_case(target_ver))
        .ok_or_else(|| {
            format!(
                "The required Neural Rendering runtime ({target_ver}) is not available in the current manifest."
            )
        })?;

    install_nr_dll_version(port, &chosen.version, &chosen.url)
}

/// Copies a local `nvngx_dlssnr.dll` (from legacy `GITC-Uplift\` or RHI's cache) to `<exe_dir>\nvngx_dlssnr.dll`.
pub fn copy_existing_nr_dll_to_uplift(port: &PortInfo) -> Result<GitcStatusReport, String> {
    let exe_dir = resolve_exe_dir(port);
    let legacy_dll = exe_dir.join("GITC-Uplift").join("nvngx_dlssnr.dll");
    let source = if legacy_dll.is_file() {
        legacy_dll
    } else if let Some(cached) = find_rhi_cached_nr_dll() {
        PathBuf::from(cached)
    } else {
        return Err("No local nvngx_dlssnr.dll found to copy".to_string());
    };
    import_nr_dll(port, &source)
}

/// Imports a user-selected `nvngx_dlssnr.dll` into `<exe_dir>\nvngx_dlssnr.dll`.
pub fn import_nr_dll(port: &PortInfo, source_path: &Path) -> Result<GitcStatusReport, String> {
    if !source_path.is_file() {
        return Err("Selected DLL file does not exist".to_string());
    }
    let bytes =
        fs::read(source_path).map_err(|e| format!("Failed to read selected DLL: {e}"))?;
    validate_x64_pe_dll(&bytes)?;

    let exe_dir = resolve_exe_dir(port);
    let dest = exe_dir.join("nvngx_dlssnr.dll");
    if source_path
        .to_string_lossy()
        .eq_ignore_ascii_case(&dest.to_string_lossy())
    {
        return Ok(inspect_gitc(port));
    }

    record_prereq_before_write(port, "nr_dll", &dest, &bytes)?;
    let hash = sha256_bytes(&bytes);
    write_file_atomic(&dest, &bytes)?;

    append_log(
        port,
        "ok",
        "import_nr_dll",
        format!(
            "Imported nvngx_dlssnr.dll into {} (SHA-256: {}...)",
            dest.display(),
            &hash[..12]
        ),
    );

    Ok(inspect_gitc(port))
}

// ---- Unit Tests ----

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::PortKind;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn make_test_port(root: &Path, key: &str) -> PortInfo {
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(root.join("vodka.exe"), b"MZ_VODKA_EXE").unwrap();
        PortInfo {
            kind: PortKind::Vodka,
            label: "VODKA".to_string(),
            port_key: key.to_string(),
            root_path: root.to_string_lossy().to_string(),
            loader_dir: Some(root.to_string_lossy().to_string()),
            mods_dir: mods.to_string_lossy().to_string(),
            darner_home: None,
            open_key: "F4".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        }
    }

    const SAMPLE_STOCK_INI: &str = "\
[Upscalers]\r\n\
Dx12Upscaler = auto\r\n\
\r\n\
[FrameGen]\r\n\
External = auto\r\n\
Enabled = auto\r\n\
FGInput = auto\r\n\
FGOutput = auto\r\n\
SkipReset = auto\r\n\
\r\n\
[XeFG]\r\n\
InterpolationCount = auto\r\n\
LowLatencyOutput = auto\r\n\
\r\n\
[Framerate]\r\n\
LowLatencyInput = auto\r\n\
\r\n\
[DLSS]\r\n\
RenderPresetOverride = auto\r\n\
RenderPresetForAll = auto\r\n\
\r\n\
[Menu]\r\n\
ShortcutKey = auto\r\n\
ShowFps = auto\r\n\
FpsShortcutKey = auto\r\n\
\r\n\
[Plugins]\r\n\
LoadReshade = auto\r\n\
\r\n\
[Memory]\r\n\
ProtectMemory = auto\r\n\
\r\n\
[DlssNr]\r\n\
Enabled = auto\r\n\
WorkingScale = auto\r\n\
Style = auto\r\n\
SkinProtection = auto\r\n\
Passes = auto\r\n\
NativeMotionProfile = auto\r\n\
NativeLowLatency = auto\r\n\
NativeLowLatencyBoost = auto\r\n";

    fn build_mock_optiscaler_zip(path: &Path, version_marker: &[u8]) {
        let f = fs::File::create(path).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let opt = SimpleFileOptions::default();

        z.start_file("OptiScaler.dll", opt).unwrap();
        z.write_all(version_marker).unwrap();

        z.start_file("nvngx.dll_dlssnr.dll", opt).unwrap();
        z.write_all(b"FORWARDER_V1").unwrap();

        z.start_file("OptiScaler.ini", opt).unwrap();
        z.write_all(SAMPLE_STOCK_INI.as_bytes()).unwrap();

        z.start_file("OptiScaler/plugins/f5low.dll", opt).unwrap();
        z.write_all(b"F5LOW_PLUGIN_BIN").unwrap();

        z.start_file("OptiScaler/libxess_fg.dll", opt).unwrap();
        z.write_all(b"XESS_FG_BIN").unwrap();

        z.start_file("OptiScaler/LUTs/AgX-Blender.cube", opt).unwrap();
        z.write_all(b"LUT_DATA").unwrap();

        // Clutter files that MUST be skipped cleanly
        z.start_file("setup_windows.bat", opt).unwrap();
        z.write_all(b"@echo off").unwrap();
        z.start_file("INSTALL-DLSSNR.md", opt).unwrap();
        z.write_all(b"# guide").unwrap();
        z.start_file("Optional/nvngx.dll_dlssnr.dll", opt).unwrap();
        z.write_all(b"OPTIONAL_PORT").unwrap();

        z.finish().unwrap();
    }

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("wiiz_dlss5_test_{name}_{}", now_unix()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn clean_install_customization_and_100pct_clean_uninstall() {
        let root = temp_dir("clean_cycle");
        let port = make_test_port(&root, "test_dlss5_clean");
        let zip_p = root.join("v0.1.42-Optiscaler-F5.zip");
        build_mock_optiscaler_zip(&zip_p, b"OPTISCALER_042");

        // Install with Balanced preset
        let rep = install_from_zip(None, &port, "0.1.42", &zip_p, "balanced", None).unwrap();
        assert!(rep.status == "installed" || rep.status == "update_available", "unexpected status: {}", rep.status);
        assert_eq!(rep.engine, "optiscaler-f5");
        assert_eq!(rep.installed_version.as_deref(), Some("0.1.42"));
        assert!(root.join("dxgi.dll").is_file());
        assert!(root.join("nvngx.dll_dlssnr.dll").is_file());
        assert!(root.join("OptiScaler.ini").is_file());
        assert!(root.join("OptiScaler/plugins/f5low.dll").is_file());
        assert!(!root.join("setup_windows.bat").exists());
        assert!(!root.join("INSTALL-DLSSNR.md").exists());

        // Verify real INI settings written & ShortcutKey untouched!
        let ini_txt = fs::read_to_string(root.join("OptiScaler.ini")).unwrap();
        let nr = parse_ini_section(&ini_txt, "DlssNr");
        let fg = parse_ini_section(&ini_txt, "FrameGen");
        let xefg = parse_ini_section(&ini_txt, "XeFG");
        let fr = parse_ini_section(&ini_txt, "Framerate");
        let menu = parse_ini_section(&ini_txt, "Menu");
        assert_eq!(nr.get("Enabled").map(|s| s.as_str()), Some("false"));
        assert_eq!(nr.get("WorkingScale").map(|s| s.as_str()), Some("0.75"));
        assert_eq!(nr.get("SkinProtection").map(|s| s.as_str()), Some("true"));
        assert_eq!(nr.get("Passes").map(|s| s.as_str()), Some("1"));
        assert_eq!(nr.get("NativeLowLatencyBoost").map(|s| s.as_str()), Some("true"));
        assert_eq!(fg.get("Enabled").map(|s| s.as_str()), Some("true"));
        assert_eq!(fg.get("FGInput").map(|s| s.as_str()), Some("Upscaler"));
        assert_eq!(fg.get("FGOutput").map(|s| s.as_str()), Some("F5Low"));
        assert_eq!(xefg.get("InterpolationCount").map(|s| s.as_str()), Some("2"));
        assert_eq!(xefg.get("LowLatencyOutput").map(|s| s.as_str()), Some("reflex"));
        assert_eq!(fr.get("LowLatencyInput").map(|s| s.as_str()), Some("auto"));
        assert_eq!(menu.get("ShortcutKey").map(|s| s.as_str()), Some("auto"));
        assert_eq!(menu.get("ShowFps").map(|s| s.as_str()), Some("true"));
        assert!(!rep.current_settings.user_modified);

        // Apply custom settings post-install (4x FG, Cinematic style, 100% scale, 2 passes, FPS off)
        let custom = GitcManualOptions {
            nr_enabled: true,
            working_scale_pct: 100,
            style: 2,
            skin_protection: false,
            pass_count: 2,
            fg_enabled: true,
            fg_multiplier: 3,
            show_fps: false,
        };
        let rep2 = change_gitc_preset(&port, "custom", Some(custom)).unwrap();
        assert_eq!(rep2.current_settings.working_scale_pct, Some(100));
        assert_eq!(rep2.current_settings.style, Some(2));
        assert_eq!(rep2.current_settings.skin_protection, Some(false));
        assert_eq!(rep2.current_settings.pass_count, Some(2));
        assert_eq!(rep2.current_settings.fg_multiplier, Some(3));
        assert_eq!(rep2.current_settings.show_fps, Some(false));
        assert!(!rep2.current_settings.user_modified);

        // Simulate runtime log file created by OptiScaler
        fs::write(root.join("OptiScaler.log"), b"runtime log").unwrap();

        // Clean uninstall
        let after = uninstall_gitc(&port).unwrap();
        assert_eq!(after.status, "not_installed");
        assert!(!root.join("dxgi.dll").exists());
        assert!(!root.join("nvngx.dll_dlssnr.dll").exists());
        assert!(!root.join("OptiScaler.ini").exists());
        assert!(!root.join("OptiScaler.log").exists());
        assert!(!root.join("OptiScaler").exists());
        // VODKA core executable untouched!
        assert_eq!(fs::read(root.join("vodka.exe")).unwrap(), b"MZ_VODKA_EXE");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn preserves_in_game_user_edits_across_restart_and_update() {
        let root = temp_dir("preserve_edits");
        let port = make_test_port(&root, "test_dlss5_edits");
        let zip_v1 = root.join("v0.1.41.zip");
        let zip_v2 = root.join("v0.1.42.zip");
        build_mock_optiscaler_zip(&zip_v1, b"OPTISCALER_041");
        build_mock_optiscaler_zip(&zip_v2, b"OPTISCALER_042_NEW");

        install_from_zip(None, &port, "0.1.41", &zip_v1, "balanced", None).unwrap();

        // Simulate user opening Insert menu in-game and editing WorkingScale = 0.62 & Passes = 2
        let ini_path = root.join("OptiScaler.ini");
        let raw = fs::read_to_string(&ini_path).unwrap();
        let edited = upsert_ini_section_keys(&raw, "DlssNr", &[("WorkingScale", "0.62"), ("Passes", "2")]);
        fs::write(&ini_path, &edited).unwrap();

        // Inspect detects in-game edit and NEVER reverts it
        let insp = inspect_gitc(&port);
        assert!(insp.current_settings.user_modified);
        assert_eq!(insp.current_settings.pass_count, Some(2));

        // Update to v0.1.42 -> dxgi.dll updates, OptiScaler.ini stays 100% untouched!
        let upd = update_from_zip(None, &port, "0.1.42", &zip_v2).unwrap();
        assert_eq!(upd.installed_version.as_deref(), Some("0.1.42"));
        assert_eq!(fs::read(root.join("dxgi.dll")).unwrap(), b"OPTISCALER_042_NEW");
        let ini_after = fs::read_to_string(&ini_path).unwrap();
        let nr_after = parse_ini_section(&ini_after, "DlssNr");
        assert_eq!(nr_after.get("WorkingScale").map(|s| s.as_str()), Some("0.62"));
        assert_eq!(nr_after.get("Passes").map(|s| s.as_str()), Some("2"));

        // Verify passes even when OptiScaler.ini was customized in-game!
        let vr = verify_gitc(&port).unwrap();
        assert!(vr.intact);

        uninstall_gitc(&port).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn restores_preexisting_user_optiscaler_1_to_1_on_uninstall() {
        let root = temp_dir("backup_restore");
        let port = make_test_port(&root, "test_dlss5_bak");
        let zip_p = root.join("v0.1.42.zip");
        build_mock_optiscaler_zip(&zip_p, b"NEW_OPTISCALER_BIN");

        // Pre-existing user files (like Desktop Frame Gen!)
        fs::write(root.join("dxgi.dll"), b"USER_ORIGINAL_DXGI_BYTES").unwrap();
        fs::write(root.join("OptiScaler.ini"), b"; USER ORIGINAL INI\r\n[Menu]\r\nShowFps = false\r\n").unwrap();
        fs::create_dir_all(root.join("OptiScaler/plugins")).unwrap();
        fs::write(root.join("OptiScaler/plugins/f5low.dll"), b"USER_ORIGINAL_F5LOW").unwrap();
        // Other Wiiz mods coexisting
        fs::write(root.join("mods/WiizMenu.asi"), b"MENU_ASI").unwrap();
        fs::write(root.join("mods/WiizArabic.asi"), b"ARABIC_ASI").unwrap();

        let rep = install_from_zip(None, &port, "0.1.42", &zip_p, "max_quality", None).unwrap();
        assert_eq!(rep.backup_count, 3);
        assert_eq!(fs::read(root.join("dxgi.dll")).unwrap(), b"NEW_OPTISCALER_BIN");
        assert!(root.join("nvngx.dll_dlssnr.dll").is_file());

        // Uninstall must restore exact original bytes 1:1 and delete Wiiz-only files!
        let after = uninstall_gitc(&port).unwrap();
        assert_eq!(after.status, "not_installed");
        assert_eq!(fs::read(root.join("dxgi.dll")).unwrap(), b"USER_ORIGINAL_DXGI_BYTES");
        assert_eq!(
            fs::read_to_string(root.join("OptiScaler.ini")).unwrap(),
            "; USER ORIGINAL INI\r\n[Menu]\r\nShowFps = false\r\n"
        );
        assert_eq!(
            fs::read(root.join("OptiScaler/plugins/f5low.dll")).unwrap(),
            b"USER_ORIGINAL_F5LOW"
        );
        // Newly added Wiiz files removed cleanly
        assert!(!root.join("nvngx.dll_dlssnr.dll").exists());
        assert!(!root.join("OptiScaler/libxess_fg.dll").exists());
        // Other Wiiz mods 100% untouched!
        assert_eq!(fs::read(root.join("mods/WiizMenu.asi")).unwrap(), b"MENU_ASI");
        assert_eq!(fs::read(root.join("mods/WiizArabic.asi")).unwrap(), b"ARABIC_ASI");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn developer_default_leaves_stock_ini_untouched() {
        let root = temp_dir("dev_default");
        let port = make_test_port(&root, "test_dlss5_devdef");
        let zip_p = root.join("v0.1.42.zip");
        build_mock_optiscaler_zip(&zip_p, b"OPTI_BIN");

        install_from_zip(None, &port, "0.1.42", &zip_p, "developer_default", None).unwrap();
        let ini_after = fs::read_to_string(root.join("OptiScaler.ini")).unwrap();
        assert_eq!(ini_after, SAMPLE_STOCK_INI);

        uninstall_gitc(&port).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_reshade_gitc_cleaned_and_nr_dll_migrated_on_install() {
        let root = temp_dir("legacy_migrate");
        let port = make_test_port(&root, "test_dlss5_legacy");
        let zip_p = root.join("v0.1.42.zip");
        build_mock_optiscaler_zip(&zip_p, b"OPTI_042");

        // Build a valid minimal x64 PE DLL in legacy `GITC-Uplift\nvngx_dlssnr.dll`
        let mut fake_pe = vec![0u8; 0x200];
        fake_pe[0..2].copy_from_slice(b"MZ");
        fake_pe[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        fake_pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        fake_pe[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        fs::create_dir_all(root.join("GITC-Uplift")).unwrap();
        fs::write(root.join("GITC-Uplift/nvngx_dlssnr.dll"), &fake_pe).unwrap();
        fs::write(root.join("ReShade64.dll"), b"LEGACY_RESHADE").unwrap();
        fs::write(root.join("gitc-uplift.addon64"), b"LEGACY_ADDON").unwrap();

        // Save legacy manifest & prereqs ledger simulating our previous ReShade/GITC install
        let legacy_m = GitcManifest {
            mod_id: GITC_MOD_ID.to_string(),
            engine: String::new(), // legacy!
            version: "2.1.0".to_string(),
            port_key: port.port_key.clone(),
            port_root: port.root_path.clone(),
            mods_dir: port.mods_dir.clone(),
            exe_dir: root.to_string_lossy().to_string(),
            addon_dir: root.to_string_lossy().to_string(),
            shader_dir: root.join("reshade-shaders/Shaders").to_string_lossy().to_string(),
            reshade_ini_path: root.join("ReShade.ini").to_string_lossy().to_string(),
            optiscaler_ini_path: String::new(),
            installed_at_unix: 1,
            initial_preset: "balanced".to_string(),
            preset_applied_once: true,
            applied_snapshot: HashMap::new(),
            neural_sliders_installed: false,
            neural_sliders_version: None,
            owned_files: vec![GitcOwnedFile {
                role: "addon".to_string(),
                target_path: root.join("gitc-uplift.addon64").to_string_lossy().to_string(),
                sha256: sha256_bytes(b"LEGACY_ADDON"),
            }],
            modified_files: Vec::new(),
        };
        save_manifest(&port, &legacy_m).unwrap();
        save_prereqs(
            &port,
            &GitcPrereqLedger {
                files: vec![
                    GitcPrereqRecord {
                        role: "reshade_dll".to_string(),
                        target_path: root.join("ReShade64.dll").to_string_lossy().to_string(),
                        created_by_wiiz: true,
                        backup_path: None,
                        original_sha256: None,
                        written_sha256: sha256_bytes(b"LEGACY_RESHADE"),
                    },
                    GitcPrereqRecord {
                        role: "nr_dll".to_string(),
                        target_path: root
                            .join("GITC-Uplift/nvngx_dlssnr.dll")
                            .to_string_lossy()
                            .to_string(),
                        created_by_wiiz: true,
                        backup_path: None,
                        original_sha256: None,
                        written_sha256: sha256_bytes(&fake_pe),
                    },
                ],
            },
        )
        .unwrap();

        // Install OptiScaler-F5 -> must migrate nvngx_dlssnr.dll to root AND delete legacy ReShade/GITC!
        let rep = install_from_zip(None, &port, "0.1.42", &zip_p, "balanced", None).unwrap();
        assert_eq!(rep.engine, "optiscaler-f5");
        assert!(root.join("nvngx_dlssnr.dll").is_file());
        assert_eq!(rep.preflight.nr_dll_status, "present");
        assert!(!root.join("ReShade64.dll").exists());
        assert!(!root.join("gitc-uplift.addon64").exists());
        assert!(!root.join("GITC-Uplift").exists());

        // Uninstall must also remove the migrated nvngx_dlssnr.dll cleanly!
        let after = uninstall_gitc(&port).unwrap();
        assert_eq!(after.status, "not_installed");
        assert!(!root.join("nvngx_dlssnr.dll").exists());
        assert!(!root.join("dxgi.dll").exists());
        assert!(!root.join("OptiScaler").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn preinstall_customization_saves_without_creating_port_files() {
        let root = temp_dir("pre_custom");
        let port = make_test_port(&root, "test_dlss5_precustom");

        let custom = GitcManualOptions {
            nr_enabled: true,
            working_scale_pct: 50,
            style: 1,
            skin_protection: false,
            pass_count: 1,
            fg_enabled: true,
            fg_multiplier: 1, // 2x
            show_fps: false,
        };
        let rep = change_gitc_preset(&port, "custom", Some(custom)).unwrap();
        assert_eq!(rep.status, "not_installed");
        assert_eq!(rep.saved_prefs.preset, "custom");
        assert_eq!(rep.saved_prefs.manual.fg_multiplier, 1);
        // Zero stray files created in port folder!
        assert!(!root.join("OptiScaler.ini").exists());
        assert!(!root.join("dxgi.dll").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nvidia_wddm_driver_version_parsing_and_min_check() {
        assert_eq!(parse_nvidia_wddm_version("32.0.16.2147").as_deref(), Some("621.47"));
        assert_eq!(parse_nvidia_wddm_version("32.0.16.1656").as_deref(), Some("616.56"));
        assert_eq!(parse_nvidia_wddm_version("32.0.15.6636").as_deref(), Some("566.36"));
        assert!(driver_version_at_least("621.47", 616, 56));
        assert!(driver_version_at_least("616.56", 616, 56));
        assert!(!driver_version_at_least("566.36", 616, 56));
        assert!(!driver_version_at_least("616.55", 616, 56));
    }
}
