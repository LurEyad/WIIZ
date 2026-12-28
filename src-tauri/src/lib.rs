mod cars;
mod customize;
mod discord_rpc;
mod gitc_uplift;
mod installer;
mod localization;
mod packages;
mod police;
mod port;
mod settings;
mod updater;
mod vise;

use cars::{CarsConfig, CarsStateReport, ZftCarEntry};
use customize::MenuConfig;
use gitc_uplift::{
    GitcManualOptions, GitcStatusReport, GitcUpdateInfo, GitcVerifyReport, NrDllVersionOption,
};
use installer::{ModStatusReport, VerifyReport};
use localization::{
    ArabicFontOption, LocalizationConfig, LocalizationStatusReport, LocalizationUpdateInfo,
    LocalizationVerifyReport,
};
use packages::PackageMeta;
use police::PoliceConfig;
use port::PortInfo;
use serde::Serialize;
use settings::AppSettings;
use std::path::Path;
use std::process::Command;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use updater::AppUpdatesReport;
use vise::{
    CharacterEditorConfig, ContractorConfig, HustlingConfig, HustlingStateReport, MapConfig,
    PandaMartConfig, RentConfig,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BootstrapState {
    settings: AppSettings,
    port: Option<PortInfo>,
    detected_ports: Vec<PortInfo>,
    packages: Vec<PackageMeta>,
    statuses: Vec<ModStatusReport>,
    localization: Option<LocalizationStatusReport>,
    gitc_uplift: Option<GitcStatusReport>,
    cars: CarsStateReport,
    hustling: HustlingStateReport,
    rent_config: RentConfig,
    contractor_config: ContractorConfig,
    pandamart_config: PandaMartConfig,
    police_config: PoliceConfig,
    character_editor_config: CharacterEditorConfig,
    map_config: MapConfig,
    fonts: Vec<ArabicFontOption>,
    data_dir: String,
}

fn current_port(settings: &mut AppSettings) -> (Option<PortInfo>, Vec<PortInfo>) {
    let detected = port::auto_detect_ports();

    if let Some(ref saved) = settings.port_path {
        if let Ok(info) = port::resolve_port(Path::new(saved)) {
            if info.valid {
                return (Some(info), detected);
            }
        }
    }

    if let Some(first) = detected.first().cloned() {
        settings.port_path = Some(first.root_path.clone());
        let _ = settings::save_settings(settings);
        return (Some(first), detected);
    }

    (None, detected)
}

async fn run_blocking<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("Background task failed: {e}"))?
}

fn collect_port_statuses(
    p: &PortInfo,
) -> (
    Vec<ModStatusReport>,
    Option<LocalizationStatusReport>,
    Option<GitcStatusReport>,
) {
    let mut statuses = Vec::new();
    let mut loc_report: Option<LocalizationStatusReport> = None;

    if let Ok(rep) = installer::inspect_status(p, "wiiz-menu") {
        statuses.push(rep);
    }
    if let Ok(rep) = installer::inspect_status(p, cars::CARS_MOD_ID) {
        statuses.push(rep);
    }
    if let Ok(rep) = installer::inspect_status(p, police::POLICE_MOD_ID) {
        statuses.push(rep);
    }
    if let Ok(rep) = installer::inspect_status(p, discord_rpc::DISCORD_RPC_MOD_ID) {
        statuses.push(rep);
    }
    for &vise_id in vise::VISE_GAMEPLAY_MOD_IDS {
        if let Ok(rep) = vise::inspect_vise_mod_status(p, vise_id) {
            statuses.push(rep);
        }
    }
    if let Ok(loc) = localization::inspect_localization(p) {
        let status = match loc.status.as_str() {
            "installed" => "installed",
            "update_available" => "update_available",
            "broken" => "broken",
            _ => "not_installed",
        };
        statuses.push(ModStatusReport {
            mod_id: localization::LOC_MOD_ID.to_string(),
            status: status.to_string(),
            installed_version: loc.installed_version.clone(),
            managed_by_wiiz: true,
            file_count: loc.file_count,
            present_count: loc.present_count,
        });
        loc_report = Some(loc);
    }
    let gitc = gitc_uplift::inspect_gitc(p);
    let gitc_status = match gitc.status.as_str() {
        "installed" => "installed",
        "update_available" => "update_available",
        "broken" => "broken",
        _ => "not_installed",
    };
    statuses.push(ModStatusReport {
        mod_id: gitc_uplift::GITC_MOD_ID.to_string(),
        status: gitc_status.to_string(),
        installed_version: gitc.installed_version.clone(),
        managed_by_wiiz: gitc_uplift::load_manifest(p).is_some(),
        file_count: gitc.file_count,
        present_count: gitc.present_count,
    });
    (statuses, loc_report, Some(gitc))
}

fn build_bootstrap(
    app_settings: AppSettings,
    active_port: Option<PortInfo>,
    detected_ports: Vec<PortInfo>,
) -> Result<BootstrapState, String> {
    let (statuses, loc_report, gitc_report) = if let Some(ref p) = active_port {
        collect_port_statuses(p)
    } else {
        (Vec::new(), None, None)
    };

    let data_dir = settings::data_dir()?.to_string_lossy().to_string();

    let cars_state = cars::get_cars_state(active_port.as_ref());
    let hustling_state = vise::get_hustling_state(active_port.as_ref());

    Ok(BootstrapState {
        settings: app_settings,
        port: active_port,
        detected_ports,
        packages: packages::list_embedded_packages(),
        statuses,
        localization: loc_report,
        gitc_uplift: gitc_report,
        cars: cars_state,
        hustling: hustling_state,
        rent_config: vise::load_rent_config(),
        contractor_config: vise::load_contractor_config(),
        pandamart_config: vise::load_pandamart_config(),
        police_config: police::load_police_config(),
        character_editor_config: vise::load_character_editor_config(),
        map_config: vise::load_map_config(),
        fonts: localization::list_arabic_fonts(),
        data_dir,
    })
}

fn set_port_path_sync(path: String) -> Result<BootstrapState, String> {
    let resolved = port::resolve_port(Path::new(&path))?;
    let _ = port::ensure_port_dirs(&resolved);
    let mut s = settings::load_settings();
    s.port_path = Some(resolved.root_path.clone());
    settings::save_settings(&s)?;
    let detected = port::auto_detect_ports();
    build_bootstrap(s, Some(resolved), detected)
}

#[tauri::command]
async fn bootstrap() -> Result<BootstrapState, String> {
    run_blocking(|| {
        let mut app_settings = settings::load_settings();
        let (active_port, detected_ports) = current_port(&mut app_settings);
        build_bootstrap(app_settings, active_port, detected_ports)
    })
    .await
}

#[tauri::command]
async fn set_locale(locale: String) -> Result<(), String> {
    run_blocking(move || {
        let mut s = settings::load_settings();
        s.locale = locale;
        settings::save_settings(&s)
    })
    .await
}

#[tauri::command]
async fn detect_ports() -> Result<BootstrapState, String> {
    run_blocking(|| {
        let mut s = settings::load_settings();
        let detected = port::auto_detect_ports();
        let active = s
            .port_path
            .as_deref()
            .and_then(|p| port::resolve_port(Path::new(p)).ok())
            .filter(|p| p.valid)
            .or_else(|| {
                let first = detected.first().cloned();
                if let Some(ref f) = first {
                    s.port_path = Some(f.root_path.clone());
                    let _ = settings::save_settings(&s);
                }
                first
            });
        build_bootstrap(s, active, detected)
    })
    .await
}

#[tauri::command]
async fn set_port_path(path: String) -> Result<BootstrapState, String> {
    run_blocking(move || set_port_path_sync(path)).await
}

#[tauri::command]
async fn pick_port_exe(app: AppHandle) -> Result<Option<BootstrapState>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Executable", &["exe"])
        .blocking_pick_file();

    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("Invalid selected path: {e}"))?;
    let state =
        run_blocking(move || set_port_path_sync(path.to_string_lossy().to_string())).await?;
    Ok(Some(state))
}

#[tauri::command]
async fn pick_port_folder(app: AppHandle) -> Result<Option<BootstrapState>, String> {
    let picked = app.dialog().file().blocking_pick_folder();
    let Some(folder_path) = picked else {
        return Ok(None);
    };
    let path = folder_path
        .into_path()
        .map_err(|e| format!("Invalid selected folder: {e}"))?;
    let state =
        run_blocking(move || set_port_path_sync(path.to_string_lossy().to_string())).await?;
    Ok(Some(state))
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    if !Path::new(&path).exists() {
        return Err("Folder does not exist".to_string());
    }
    Command::new("explorer")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("Failed to open folder: {e}"))?;
    Ok(())
}

fn require_port() -> Result<PortInfo, String> {
    let s = settings::load_settings();
    let path = s
        .port_path
        .ok_or_else(|| "No port folder is selected yet".to_string())?;
    port::resolve_port(Path::new(&path))
}

#[tauri::command]
async fn refresh_statuses() -> Result<Vec<ModStatusReport>, String> {
    run_blocking(|| {
        let p = require_port()?;
        let (statuses, _, _) = collect_port_statuses(&p);
        Ok(statuses)
    })
    .await
}

#[tauri::command]
async fn install_mod(app: AppHandle, mod_id: String) -> Result<ModStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        if vise::is_vise_mod(&mod_id) {
            return vise::install_vise_mod(Some(&app), &p, &mod_id);
        }
        installer::install_mod(&app, &p, &mod_id)
    })
    .await
}

#[tauri::command]
async fn uninstall_mod(mod_id: String) -> Result<ModStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        if vise::is_vise_mod(&mod_id) {
            return vise::uninstall_vise_mod(&p, &mod_id);
        }
        installer::uninstall_mod(&p, &mod_id)
    })
    .await
}

#[tauri::command]
async fn verify_mod(mod_id: String) -> Result<VerifyReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        if vise::is_vise_mod(&mod_id) {
            return vise::verify_vise_mod(&p, &mod_id);
        }
        installer::verify_mod(&p, &mod_id)
    })
    .await
}

#[tauri::command]
async fn get_menu_config() -> Result<MenuConfig, String> {
    run_blocking(|| {
        let p = require_port()?;
        Ok(customize::load_menu_config(&p))
    })
    .await
}

#[tauri::command]
async fn save_menu_config(config: MenuConfig) -> Result<(), String> {
    run_blocking(move || {
        let p = require_port()?;
        customize::save_menu_config(&p, &config)
    })
    .await
}

// ---- Wizz Arabic Localization commands ----

#[tauri::command]
async fn inspect_localization() -> Result<LocalizationStatusReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        localization::inspect_localization(&p)
    })
    .await
}

#[tauri::command]
async fn install_localization(
    app: AppHandle,
    config: LocalizationConfig,
) -> Result<LocalizationStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        localization::install_localization(&app, &p, &config)
    })
    .await
}

#[tauri::command]
async fn customize_localization(
    app: AppHandle,
    config: LocalizationConfig,
) -> Result<LocalizationStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        localization::customize_localization(Some(&app), &p, &config)
    })
    .await
}

#[tauri::command]
async fn uninstall_localization() -> Result<LocalizationStatusReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        localization::uninstall_localization(&p)
    })
    .await
}

#[tauri::command]
async fn verify_localization() -> Result<LocalizationVerifyReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        localization::verify_localization(&p)
    })
    .await
}

#[tauri::command]
async fn import_custom_arabic_font(
    app: AppHandle,
) -> Result<Option<Vec<ArabicFontOption>>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("LAF1 Arabic Font Patch", &["bin"])
        .blocking_pick_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("Invalid selected font path: {e}"))?;
    let fonts = run_blocking(move || {
        localization::import_custom_font_file(&path)?;
        Ok(localization::list_arabic_fonts())
    })
    .await?;
    Ok(Some(fonts))
}

#[tauri::command]
async fn check_localization_update() -> Result<LocalizationUpdateInfo, String> {
    run_blocking(|| {
        let port = require_port().ok();
        localization::check_localization_update(port.as_ref())
    })
    .await
}

#[tauri::command]
async fn apply_localization_update(
    app: AppHandle,
    download_url: String,
    version: String,
) -> Result<LocalizationStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        localization::download_and_update_localization(&app, &p, &download_url, &version)
    })
    .await
}

// ---- GITC Uplift (DLSS Neural Rendering) commands ----

#[tauri::command]
async fn inspect_gitc_uplift() -> Result<GitcStatusReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        Ok(gitc_uplift::inspect_gitc(&p))
    })
    .await
}

#[tauri::command]
async fn check_gitc_update() -> Result<GitcUpdateInfo, String> {
    run_blocking(|| {
        let port = require_port().ok();
        gitc_uplift::check_gitc_update(port.as_ref())
    })
    .await
}

#[tauri::command]
async fn install_gitc_uplift(
    app: AppHandle,
    preset: String,
    manual: Option<GitcManualOptions>,
    install_neural_sliders: bool,
) -> Result<GitcStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        gitc_uplift::install_gitc(Some(&app), &p, &preset, manual, install_neural_sliders)
    })
    .await
}

#[tauri::command]
async fn update_gitc_uplift(app: AppHandle) -> Result<GitcStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        gitc_uplift::update_gitc(Some(&app), &p)
    })
    .await
}

#[tauri::command]
async fn change_gitc_preset(
    preset: String,
    manual: Option<GitcManualOptions>,
) -> Result<GitcStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        gitc_uplift::change_gitc_preset(&p, &preset, manual)
    })
    .await
}

#[tauri::command]
async fn uninstall_gitc_uplift() -> Result<GitcStatusReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        gitc_uplift::uninstall_gitc(&p)
    })
    .await
}

#[tauri::command]
async fn verify_gitc_uplift() -> Result<GitcVerifyReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        gitc_uplift::verify_gitc(&p)
    })
    .await
}

#[tauri::command]
async fn list_nr_dll_versions() -> Result<Vec<NrDllVersionOption>, String> {
    run_blocking(gitc_uplift::list_nr_dll_versions).await
}

#[tauri::command]
async fn install_nr_dll_version(version: String, url: String) -> Result<GitcStatusReport, String> {
    run_blocking(move || {
        let p = require_port()?;
        gitc_uplift::install_nr_dll_version(&p, &version, &url)
    })
    .await
}

#[tauri::command]
async fn install_recommended_nr_dll() -> Result<GitcStatusReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        gitc_uplift::install_recommended_nr_dll(&p)
    })
    .await
}

#[tauri::command]
async fn copy_existing_nr_dll_to_uplift() -> Result<GitcStatusReport, String> {
    run_blocking(|| {
        let p = require_port()?;
        gitc_uplift::copy_existing_nr_dll_to_uplift(&p)
    })
    .await
}

#[tauri::command]
async fn pick_nr_dll(app: AppHandle) -> Result<Option<GitcStatusReport>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("NVIDIA DLSS-NR Runtime (nvngx_dlssnr.dll)", &["dll"])
        .blocking_pick_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("Invalid selected DLL path: {e}"))?;
    let report = run_blocking(move || {
        let p = require_port()?;
        gitc_uplift::import_nr_dll(&p, &path)
    })
    .await?;
    Ok(Some(report))
}

#[tauri::command]
async fn get_cars_settings() -> Result<CarsStateReport, String> {
    run_blocking(|| {
        let mut s = settings::load_settings();
        let (p, _) = current_port(&mut s);
        Ok(cars::get_cars_state(p.as_ref()))
    })
    .await
}

#[tauri::command]
async fn save_cars_settings(config: CarsConfig) -> Result<CarsStateReport, String> {
    run_blocking(move || {
        let mut s = settings::load_settings();
        let (p, _) = current_port(&mut s);
        cars::save_cars_settings(p.as_ref(), config)
    })
    .await
}

#[tauri::command]
async fn pick_and_import_car_model(
    app: AppHandle,
) -> Result<Option<(Vec<ZftCarEntry>, CarsStateReport)>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("GTA VI Vehicle (.zft, .rar, .zip)", &["zft", "rar", "zip"])
        .blocking_pick_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("Invalid selected file path: {e}"))?;
    let res = run_blocking(move || {
        let mut s = settings::load_settings();
        let (p, _) = current_port(&mut s);
        cars::import_car_zft(p.as_ref(), &path)
    })
    .await?;
    Ok(Some(res))
}

#[tauri::command]
async fn delete_car_model(car_id: String) -> Result<CarsStateReport, String> {
    run_blocking(move || {
        let mut s = settings::load_settings();
        let (p, _) = current_port(&mut s);
        cars::delete_car_zft(p.as_ref(), &car_id)
    })
    .await
}

#[tauri::command]
async fn open_cars_models_folder() -> Result<(), String> {
    run_blocking(|| {
        let mut s = settings::load_settings();
        let (p, _) = current_port(&mut s);
        let dir = if let Some(ref port) = p {
            if cars::is_cars_installed(port) {
                let d = cars::port_cars_dir(port);
                let _ = std::fs::create_dir_all(&d);
                d
            } else {
                cars::cars_library_dir()?
            }
        } else {
            cars::cars_library_dir()?
        };
        Command::new("explorer.exe")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Could not open folder: {e}"))?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn get_hustling_settings() -> Result<HustlingStateReport, String> {
    run_blocking(|| {
        let s = settings::load_settings();
        let p = s
            .port_path
            .as_deref()
            .and_then(|path| port::resolve_port(Path::new(path)).ok())
            .filter(|info| info.valid);
        Ok(vise::get_hustling_state(p.as_ref()))
    })
    .await
}

#[tauri::command]
async fn save_hustling_settings(config: HustlingConfig) -> Result<HustlingStateReport, String> {
    run_blocking(move || {
        let s = settings::load_settings();
        let p = s
            .port_path
            .as_deref()
            .and_then(|path| port::resolve_port(Path::new(path)).ok())
            .filter(|info| info.valid);
        vise::save_hustling_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn save_rent_settings(config: RentConfig) -> Result<RentConfig, String> {
    run_blocking(move || {
        let p = require_port().ok();
        vise::save_rent_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn save_contractor_settings(config: ContractorConfig) -> Result<ContractorConfig, String> {
    run_blocking(move || {
        let p = require_port().ok();
        vise::save_contractor_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn save_pandamart_settings(config: PandaMartConfig) -> Result<PandaMartConfig, String> {
    run_blocking(move || {
        let p = require_port().ok();
        vise::save_pandamart_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn save_character_editor_settings(
    config: CharacterEditorConfig,
) -> Result<CharacterEditorConfig, String> {
    run_blocking(move || {
        let p = require_port().ok();
        vise::save_character_editor_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn save_map_settings(config: MapConfig) -> Result<MapConfig, String> {
    run_blocking(move || {
        let p = require_port().ok();
        vise::save_map_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn get_police_settings() -> Result<PoliceConfig, String> {
    run_blocking(|| Ok(police::load_police_config())).await
}

#[tauri::command]
async fn save_police_settings(config: PoliceConfig) -> Result<PoliceConfig, String> {
    run_blocking(move || {
        let p = require_port().ok();
        police::save_police_settings(p.as_ref(), &config)
    })
    .await
}

#[tauri::command]
async fn check_app_updates() -> Result<AppUpdatesReport, String> {
    run_blocking(|| {
        let p = require_port().ok();
        Ok(updater::check_app_updates(p.as_ref()))
    })
    .await
}

#[tauri::command]
async fn apply_launcher_update(app: AppHandle) -> Result<(), String> {
    run_blocking(move || updater::apply_launcher_update(&app)).await
}

#[tauri::command]
async fn apply_remote_mod_update(app: AppHandle, mod_id: String) -> Result<BootstrapState, String> {
    run_blocking(move || {
        let p = require_port()?;
        updater::apply_remote_mod_update(&app, &p, &mod_id)?;
        let s = settings::load_settings();
        let detected = port::auto_detect_ports();
        build_bootstrap(s, Some(p), detected)
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            set_locale,
            detect_ports,
            set_port_path,
            pick_port_exe,
            pick_port_folder,
            open_folder,
            refresh_statuses,
            install_mod,
            uninstall_mod,
            verify_mod,
            get_menu_config,
            save_menu_config,
            get_cars_settings,
            save_cars_settings,
            pick_and_import_car_model,
            delete_car_model,
            open_cars_models_folder,
            get_hustling_settings,
            save_hustling_settings,
            save_rent_settings,
            save_contractor_settings,
            save_pandamart_settings,
            save_character_editor_settings,
            save_map_settings,
            get_police_settings,
            save_police_settings,
            inspect_localization,
            install_localization,
            customize_localization,
            uninstall_localization,
            verify_localization,
            import_custom_arabic_font,
            check_localization_update,
            apply_localization_update,
            inspect_gitc_uplift,
            check_gitc_update,
            install_gitc_uplift,
            update_gitc_uplift,
            change_gitc_preset,
            uninstall_gitc_uplift,
            verify_gitc_uplift,
            pick_nr_dll,
            list_nr_dll_versions,
            install_nr_dll_version,
            install_recommended_nr_dll,
            copy_existing_nr_dll_to_uplift,
            check_app_updates,
            apply_launcher_update,
            apply_remote_mod_update,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Wiiz");
}
