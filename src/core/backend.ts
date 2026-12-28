import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppUpdatesReport,
  ArabicFontOption,
  BootstrapState,
  CarsConfig,
  CarsStateReport,
  CharacterEditorConfig,
  ContractorConfig,
  ZftCarEntry,
  GitcManualOptions,
  GitcPresetId,
  GitcStatusReport,
  GitcUpdateInfo,
  GitcVerifyReport,
  HustlingConfig,
  HustlingStateReport,
  Locale,
  LocalizationConfig,
  LocalizationStatusReport,
  LocalizationUpdateInfo,
  LocalizationVerifyReport,
  MapConfig,
  MenuConfig,
  ModStatusReport,
  NrDllVersionOption,
  PandaMartConfig,
  PoliceConfig,
  ProgressEvent,
  RentConfig,
  VerifyReport,
} from "./types";

export const hasBackend = isTauri();

export const backend = {
  bootstrap: () => invoke<BootstrapState>("bootstrap"),
  setLocale: (locale: Locale) => invoke<void>("set_locale", { locale }),
  detectPorts: () => invoke<BootstrapState>("detect_ports"),
  setPortPath: (path: string) => invoke<BootstrapState>("set_port_path", { path }),
  pickPortExe: () => invoke<BootstrapState | null>("pick_port_exe"),
  pickPortFolder: () => invoke<BootstrapState | null>("pick_port_folder"),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),

  // Mod Menu
  refreshStatuses: () => invoke<ModStatusReport[]>("refresh_statuses"),
  installMod: (modId: string) => invoke<ModStatusReport>("install_mod", { modId }),
  uninstallMod: (modId: string) => invoke<ModStatusReport>("uninstall_mod", { modId }),
  verifyMod: (modId: string) => invoke<VerifyReport>("verify_mod", { modId }),
  getMenuConfig: () => invoke<MenuConfig>("get_menu_config"),
  saveMenuConfig: (config: MenuConfig) => invoke<void>("save_menu_config", { config }),

  // Wiiz Cars
  getCarsSettings: () => invoke<CarsStateReport>("get_cars_settings"),
  saveCarsSettings: (config: CarsConfig) => invoke<CarsStateReport>("save_cars_settings", { config }),
  pickAndImportCarModel: () =>
    invoke<[ZftCarEntry[], CarsStateReport] | null>("pick_and_import_car_model"),
  deleteCarModel: (carId: string) => invoke<CarsStateReport>("delete_car_model", { carId }),
  openCarsModelsFolder: () => invoke<void>("open_cars_models_folder"),

  // VISE Gameplay Mods
  getHustlingSettings: () => invoke<HustlingStateReport>("get_hustling_settings"),
  saveHustlingSettings: (config: HustlingConfig) =>
    invoke<HustlingStateReport>("save_hustling_settings", { config }),
  saveRentSettings: (config: RentConfig) => invoke<RentConfig>("save_rent_settings", { config }),
  saveContractorSettings: (config: ContractorConfig) =>
    invoke<ContractorConfig>("save_contractor_settings", { config }),
  savePandaMartSettings: (config: PandaMartConfig) =>
    invoke<PandaMartConfig>("save_pandamart_settings", { config }),
  saveCharacterEditorSettings: (config: CharacterEditorConfig) =>
    invoke<CharacterEditorConfig>("save_character_editor_settings", { config }),
  saveMapSettings: (config: MapConfig) =>
    invoke<MapConfig>("save_map_settings", { config }),

  // Wiiz Police
  getPoliceSettings: () => invoke<PoliceConfig>("get_police_settings"),
  savePoliceSettings: (config: PoliceConfig) =>
    invoke<PoliceConfig>("save_police_settings", { config }),

  // Wizz Arabic Localization
  inspectLocalization: () => invoke<LocalizationStatusReport>("inspect_localization"),
  installLocalization: (config: LocalizationConfig) =>
    invoke<LocalizationStatusReport>("install_localization", { config }),
  customizeLocalization: (config: LocalizationConfig) =>
    invoke<LocalizationStatusReport>("customize_localization", { config }),
  uninstallLocalization: () => invoke<LocalizationStatusReport>("uninstall_localization"),
  verifyLocalization: () => invoke<LocalizationVerifyReport>("verify_localization"),
  importCustomArabicFont: () => invoke<ArabicFontOption[] | null>("import_custom_arabic_font"),
  checkLocalizationUpdate: () => invoke<LocalizationUpdateInfo>("check_localization_update"),
  applyLocalizationUpdate: (downloadUrl: string, version: string) =>
    invoke<LocalizationStatusReport>("apply_localization_update", { downloadUrl, version }),

  // DLSS 5 + F5Low Frame Gen (OptiScaler-F5)
  inspectGitcUplift: () => invoke<GitcStatusReport>("inspect_gitc_uplift"),
  checkGitcUpdate: () => invoke<GitcUpdateInfo>("check_gitc_update"),
  installGitcUplift: (
    preset: GitcPresetId,
    manual: GitcManualOptions | null,
    installNeuralSliders: boolean,
  ) => invoke<GitcStatusReport>("install_gitc_uplift", { preset, manual, installNeuralSliders }),
  updateGitcUplift: () => invoke<GitcStatusReport>("update_gitc_uplift"),
  changeGitcPreset: (preset: GitcPresetId, manual: GitcManualOptions | null) =>
    invoke<GitcStatusReport>("change_gitc_preset", { preset, manual }),
  uninstallGitcUplift: () => invoke<GitcStatusReport>("uninstall_gitc_uplift"),
  verifyGitcUplift: () => invoke<GitcVerifyReport>("verify_gitc_uplift"),
  pickNrDll: () => invoke<GitcStatusReport | null>("pick_nr_dll"),
  listNrDllVersions: () => invoke<NrDllVersionOption[]>("list_nr_dll_versions"),
  installNrDllVersion: (version: string, url: string) =>
    invoke<GitcStatusReport>("install_nr_dll_version", { version, url }),
  installRecommendedNrDll: () => invoke<GitcStatusReport>("install_recommended_nr_dll"),
  copyExistingNrDllToUplift: () => invoke<GitcStatusReport>("copy_existing_nr_dll_to_uplift"),

  // Launcher Self-Update & Online Mod Catalog
  checkAppUpdates: () => invoke<AppUpdatesReport>("check_app_updates"),
  applyLauncherUpdate: () => invoke<void>("apply_launcher_update"),
  applyRemoteModUpdate: (modId: string) => invoke<BootstrapState>("apply_remote_mod_update", { modId }),

  onProgress: (cb: (e: ProgressEvent) => void): Promise<UnlistenFn> =>
    listen<ProgressEvent>("wiiz://progress", (ev) => cb(ev.payload)),
};
