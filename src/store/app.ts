import { create } from "zustand";
import { backend, hasBackend } from "@/core/backend";
import { useSettings } from "./settings";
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
  LocalizationConfig,
  LocalizationStatusReport,
  LocalizationUpdateInfo,
  LocalizationVerifyReport,
  MapConfig,
  ModStatusReport,
  NrDllVersionOption,
  PackageMeta,
  PandaMartConfig,
  PoliceConfig,
  PortInfo,
  ProgressEvent,
  RentConfig,
  VerifyReport,
} from "@/core/types";

export interface ToastMessage {
  id: number;
  tone: "ok" | "danger" | "accent";
  text: string;
}

export interface AllModsVerifySummary {
  checked: number;
  healthy: number;
  broken: number;
}

const DEFAULT_FONTS: ArabicFontOption[] = [
  {
    id: "almarai",
    nameEn: "Almarai (Default)",
    nameAr: "المراعي (الافتراضي)",
    styleEn: "Crisp & clear — ideal for menus and subtitles",
    styleAr: "واضح وعصري — ممتاز للقوائم والحوارات",
    previewFamily: "Almarai",
    builtIn: true,
    sizeBytes: 926819,
    archivePath: "fonts/ar_font_almarai.bin",
    customPath: null,
  },
  {
    id: "cairo",
    nameEn: "Cairo",
    nameAr: "القاهرة",
    styleEn: "Modern & balanced — sharp geometric Arabic",
    styleAr: "حديث ومتوازن — خطوط هندسية حادة وواضحة",
    previewFamily: "Cairo",
    builtIn: true,
    sizeBytes: 926819,
    archivePath: "fonts/ar_font_cairo.bin",
    customPath: null,
  },
  {
    id: "thmanyah_sans",
    nameEn: "Thmanyah Sans",
    nameAr: "ثمانية",
    styleEn: "Clean editorial — smooth and comfortable reading",
    styleAr: "تحريري أنيق — قراءة مريحة وسلسة",
    previewFamily: "Cairo",
    builtIn: true,
    sizeBytes: 926819,
    archivePath: "fonts/ar_font_thmanyah_sans.bin",
    customPath: null,
  },
  {
    id: "tajawal",
    nameEn: "Tajawal",
    nameAr: "تجوال",
    styleEn: "Soft & readable — natural subtitle flow",
    styleAr: "ناعم ومريح للعين — انسيابية عالية في الحوارات",
    previewFamily: "Tajawal",
    builtIn: true,
    sizeBytes: 926819,
    archivePath: "fonts/ar_font_tajawal.bin",
    customPath: null,
  },
];

interface AppState {
  ready: boolean;
  port: PortInfo | null;
  detectedPorts: PortInfo[];
  packages: Record<string, PackageMeta>;
  statuses: Record<string, ModStatusReport>;
  localization: LocalizationStatusReport | null;
  gitcUplift: GitcStatusReport | null;
  cars: CarsStateReport | null;
  hustling: HustlingStateReport | null;
  rentConfig: RentConfig;
  contractorConfig: ContractorConfig;
  pandamartConfig: PandaMartConfig;
  policeConfig: PoliceConfig;
  characterEditorConfig: CharacterEditorConfig;
  mapConfig: MapConfig;
  fonts: ArabicFontOption[];
  locVerify: LocalizationVerifyReport | null;
  locUpdate: LocalizationUpdateInfo | null;
  gitcVerify: GitcVerifyReport | null;
  gitcUpdate: GitcUpdateInfo | null;
  nrDllVersions: NrDllVersionOption[];
  dataDir: string;
  busyModId: string | null;
  progress: ProgressEvent | null;
  lastVerify: Record<string, VerifyReport>;
  allModsVerify: AllModsVerifySummary | null;
  appUpdates: AppUpdatesReport | null;
  checkingUpdates: boolean;
  updatingLauncher: boolean;
  toast: ToastMessage | null;

  init: () => Promise<void>;
  applyBootstrap: (data: BootstrapState) => void;
  detectPorts: () => Promise<PortInfo | null>;
  pickPortExe: () => Promise<PortInfo | null>;
  pickPortFolder: () => Promise<PortInfo | null>;
  selectPort: (path: string) => Promise<void>;
  openFolder: (path: string) => Promise<void>;

  // Mod Menu
  installMod: (modId: string) => Promise<ModStatusReport>;
  uninstallMod: (modId: string) => Promise<ModStatusReport>;
  verifyMod: (modId: string) => Promise<VerifyReport>;

  // Wizz Arabic Localization
  installLocalization: (config: LocalizationConfig) => Promise<LocalizationStatusReport>;
  customizeLocalization: (config: LocalizationConfig) => Promise<LocalizationStatusReport>;
  uninstallLocalization: () => Promise<LocalizationStatusReport>;
  verifyLocalization: () => Promise<LocalizationVerifyReport>;
  importCustomArabicFont: () => Promise<ArabicFontOption[] | null>;
  checkLocalizationUpdate: () => Promise<LocalizationUpdateInfo>;
  applyLocalizationUpdate: (url: string, version: string) => Promise<LocalizationStatusReport>;

  // GITC Uplift (DLSS Neural Rendering)
  refreshGitcUplift: () => Promise<GitcStatusReport | null>;
  checkGitcUpdate: () => Promise<GitcUpdateInfo>;
  installGitcUplift: (
    preset: GitcPresetId,
    manual: GitcManualOptions | null,
    installNeuralSliders: boolean,
  ) => Promise<GitcStatusReport>;
  updateGitcUplift: () => Promise<GitcStatusReport>;
  changeGitcPreset: (preset: GitcPresetId, manual: GitcManualOptions | null) => Promise<GitcStatusReport>;
  uninstallGitcUplift: () => Promise<GitcStatusReport>;
  verifyGitcUplift: () => Promise<GitcVerifyReport>;
  pickNrDll: () => Promise<GitcStatusReport | null>;
  loadNrDllVersions: () => Promise<NrDllVersionOption[]>;
  installNrDllVersion: (version: string, url: string) => Promise<GitcStatusReport>;
  installRecommendedNrDll: () => Promise<GitcStatusReport>;
  copyExistingNrDllToUplift: () => Promise<GitcStatusReport>;

  // Wiiz Cars
  refreshCars: () => Promise<CarsStateReport | null>;
  saveCarsSettings: (config: CarsConfig) => Promise<CarsStateReport>;
  importCarModel: () => Promise<ZftCarEntry[] | null>;
  deleteCarModel: (carId: string) => Promise<CarsStateReport>;
  openCarsModelsFolder: () => Promise<void>;

  // VISE Gameplay Mods
  refreshHustling: () => Promise<HustlingStateReport | null>;
  saveHustlingSettings: (config: HustlingConfig) => Promise<HustlingStateReport>;
  saveRentSettings: (config: RentConfig) => Promise<RentConfig>;
  saveContractorSettings: (config: ContractorConfig) => Promise<ContractorConfig>;
  savePandaMartSettings: (config: PandaMartConfig) => Promise<PandaMartConfig>;
  saveCharacterEditorSettings: (config: CharacterEditorConfig) => Promise<CharacterEditorConfig>;
  saveMapSettings: (config: MapConfig) => Promise<MapConfig>;
  savePoliceSettings: (config: PoliceConfig) => Promise<PoliceConfig>;

  showToast: (tone: ToastMessage["tone"], text: string) => void;
  clearToast: () => void;
  setAllModsVerify: (summary: AllModsVerifySummary | null) => void;
  checkAppUpdates: (silent?: boolean) => Promise<AppUpdatesReport | null>;
  applyLauncherUpdate: () => Promise<void>;
  applyRemoteModUpdate: (modId: string) => Promise<void>;
}

let toastSeq = 0;
let toastTimer: number | undefined;
let progressSubscribed = false;

function locToModStatus(rep: LocalizationStatusReport): ModStatusReport {
  return {
    modId: "wiiz-localization",
    status:
      rep.status === "installed" || rep.status === "update_available" || rep.status === "broken"
        ? rep.status
        : "not_installed",
    installedVersion: rep.installedVersion,
    managedByWiiz: true,
    fileCount: rep.fileCount,
    presentCount: rep.presentCount,
  };
}

function gitcToModStatus(rep: GitcStatusReport): ModStatusReport {
  return {
    modId: "gitc-uplift",
    status:
      rep.status === "installed" || rep.status === "update_available"
        ? "installed"
        : rep.status === "broken"
          ? "broken"
          : "not_installed",
    installedVersion: rep.installedVersion,
    managedByWiiz: rep.fileCount > 0,
    fileCount: rep.fileCount,
    presentCount: rep.presentCount,
  };
}

export const useAppStore = create<AppState>()((set, get) => ({
  ready: !hasBackend,
  port: null,
  detectedPorts: [],
  packages: {},
  statuses: {},
  localization: null,
  gitcUplift: null,
  cars: null,
  hustling: null,
  rentConfig: { language: "ar", gangTakeovers: true, rentMultiplier: 1.0, editorEnabled: false },
  contractorConfig: {
    language: "ar",
    hudEnabled: true,
    payToBuckme: true,
    gpsRoute: true,
    keyAnywhere: "F2",
  },
  pandamartConfig: { language: "ar" },
  characterEditorConfig: {
    language: "ar",
    editorKey: "F6",
    padOpen: "R1+Right",
    hollowFix: true,
    ui3: true,
  },
  mapConfig: {
    language: "ar",
    keyOpen: "N",
    keyMark: "J",
    keyGps: "G",
    padOpen: true,
    rangeM: 0,
    hideFound: true,
  },
  policeConfig: {
    language: "ar",
    radioKey: "T",
    controllerChord: "l3_r3",
    offerInterval: 90,
    radioChatter: 1,
    volume: 70,
    dispatchVoice: true,
    dispatchChime: true,
    dialogueVoice: true,
    emergencySpill: 1,
    resistancePercent: 20,
    calloutShooting: true,
    calloutPursuit: true,
    calloutStoreAlarm: true,
    calloutMedical: true,
    calloutStabbing: true,
  },
  fonts: DEFAULT_FONTS,
  locVerify: null,
  locUpdate: null,
  gitcVerify: null,
  gitcUpdate: null,
  nrDllVersions: [],
  dataDir: "%APPDATA%\\Wiiz",
  busyModId: null,
  progress: null,
  lastVerify: {},
  allModsVerify: null,
  appUpdates: null,
  checkingUpdates: false,
  updatingLauncher: false,
  toast: null,

  applyBootstrap: (data) => {
    const packages = Object.fromEntries(data.packages.map((p) => [p.id, p]));
    const statuses = Object.fromEntries(data.statuses.map((s) => [s.modId, s]));
    set({
      ready: true,
      port: data.port,
      detectedPorts: data.detectedPorts,
      packages,
      statuses,
      localization: data.localization,
      gitcUplift: data.gitcUplift,
      cars: data.cars,
      hustling: data.hustling,
      rentConfig: data.rentConfig,
      contractorConfig: data.contractorConfig,
      pandamartConfig: data.pandamartConfig,
      policeConfig: data.policeConfig,
      characterEditorConfig: data.characterEditorConfig,
      mapConfig: data.mapConfig,
      fonts: data.fonts.length > 0 ? data.fonts : DEFAULT_FONTS,
      locVerify: null,
      gitcVerify: null,
      allModsVerify: null,
      dataDir: data.dataDir,
    });
    if (data.settings.locale === "ar" || data.settings.locale === "en") {
      useSettings.getState().setLocale(data.settings.locale, false);
    }
  },

  init: async () => {
    if (!hasBackend) return;
    if (!progressSubscribed) {
      progressSubscribed = true;
      void backend.onProgress((ev) => set({ progress: ev }));
    }
    try {
      const data = await backend.bootstrap();
      get().applyBootstrap(data);
      // Silently check GitHub Releases for Launcher & per-mod updates in background
      void get()
        .checkGitcUpdate()
        .catch(() => {});
      void get()
        .checkAppUpdates(true)
        .catch(() => {});
    } catch (e) {
      set({ ready: true });
      get().showToast("danger", String(e));
    }
  },

  detectPorts: async () => {
    if (!hasBackend) return null;
    const data = await backend.detectPorts();
    get().applyBootstrap(data);
    return data.port;
  },

  pickPortExe: async () => {
    if (!hasBackend) return null;
    const data = await backend.pickPortExe();
    if (!data) return null;
    get().applyBootstrap(data);
    return data.port;
  },

  pickPortFolder: async () => {
    if (!hasBackend) return null;
    const data = await backend.pickPortFolder();
    if (!data) return null;
    get().applyBootstrap(data);
    return data.port;
  },

  selectPort: async (path) => {
    if (!hasBackend) return;
    const data = await backend.setPortPath(path);
    get().applyBootstrap(data);
  },

  openFolder: async (path) => {
    if (!hasBackend) return;
    await backend.openFolder(path);
  },

  installMod: async (modId) => {
    set({ busyModId: modId, progress: { modId, percent: 0, current: 0, total: 1 } });
    try {
      const report = await backend.installMod(modId);
      const all = await backend.refreshStatuses().catch(() => null);
      set((s) => ({
        statuses: all
          ? { ...s.statuses, ...Object.fromEntries(all.map((r) => [r.modId, r])), [modId]: report }
          : { ...s.statuses, [modId]: report },
        busyModId: null,
        progress: null,
      }));
      if (modId === "wiiz-hustling") {
        void get().refreshHustling();
      }
      return report;
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },

  uninstallMod: async (modId) => {
    set({ busyModId: modId, progress: null });
    try {
      const report = await backend.uninstallMod(modId);
      const all = await backend.refreshStatuses().catch(() => null);
      set((s) => {
        const nextVerify = { ...s.lastVerify };
        delete nextVerify[modId];
        return {
          statuses: all
            ? { ...s.statuses, ...Object.fromEntries(all.map((r) => [r.modId, r])), [modId]: report }
            : { ...s.statuses, [modId]: report },
          lastVerify: nextVerify,
          busyModId: null,
        };
      });
      if (modId === "wiiz-hustling") {
        void get().refreshHustling();
      }
      return report;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  verifyMod: async (modId) => {
    set({ busyModId: modId });
    try {
      const report = await backend.verifyMod(modId);
      set((s) => ({
        lastVerify: { ...s.lastVerify, [modId]: report },
        busyModId: null,
      }));
      return report;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  installLocalization: async (config) => {
    set({
      busyModId: "wiiz-localization",
      progress: { modId: "wiiz-localization", percent: 5, current: 0, total: 5 },
    });
    try {
      const rep = await backend.installLocalization(config);
      const all = await backend.refreshStatuses().catch(() => null);
      set((s) => ({
        localization: rep,
        statuses: all
          ? {
              ...s.statuses,
              ...Object.fromEntries(all.map((r) => [r.modId, r])),
              "wiiz-localization": locToModStatus(rep),
            }
          : { ...s.statuses, "wiiz-localization": locToModStatus(rep) },
        locVerify: null,
        busyModId: null,
        progress: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },

  customizeLocalization: async (config) => {
    set({
      busyModId: "wiiz-localization",
      progress: { modId: "wiiz-localization", percent: 15, current: 1, total: 5 },
    });
    try {
      const rep = await backend.customizeLocalization(config);
      set((s) => ({
        localization: rep,
        statuses: { ...s.statuses, "wiiz-localization": locToModStatus(rep) },
        locVerify: null,
        busyModId: null,
        progress: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },

  uninstallLocalization: async () => {
    set({ busyModId: "wiiz-localization", progress: null });
    try {
      const rep = await backend.uninstallLocalization();
      const all = await backend.refreshStatuses().catch(() => null);
      set((s) => ({
        localization: rep,
        statuses: all
          ? {
              ...s.statuses,
              ...Object.fromEntries(all.map((r) => [r.modId, r])),
              "wiiz-localization": locToModStatus(rep),
            }
          : { ...s.statuses, "wiiz-localization": locToModStatus(rep) },
        locVerify: null,
        busyModId: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  verifyLocalization: async () => {
    set({ busyModId: "wiiz-localization" });
    try {
      const res = await backend.verifyLocalization();
      const rep = await backend.inspectLocalization().catch(() => get().localization);
      set({ locVerify: res, localization: rep, busyModId: null });
      return res;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  importCustomArabicFont: async () => {
    if (!hasBackend) return null;
    const updated = await backend.importCustomArabicFont();
    if (updated) set({ fonts: updated });
    return updated;
  },

  checkLocalizationUpdate: async () => {
    const info = await backend.checkLocalizationUpdate();
    set({ locUpdate: info });
    return info;
  },

  applyLocalizationUpdate: async (url, version) => {
    set({
      busyModId: "wiiz-localization",
      progress: { modId: "wiiz-localization", percent: 10, current: 0, total: 5 },
    });
    try {
      const rep = await backend.applyLocalizationUpdate(url, version);
      set((s) => ({
        localization: rep,
        statuses: { ...s.statuses, "wiiz-localization": locToModStatus(rep) },
        locUpdate: s.locUpdate ? { ...s.locUpdate, hasUpdate: false, currentVersion: version } : null,
        busyModId: null,
        progress: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },

  refreshGitcUplift: async () => {
    if (!hasBackend) return null;
    try {
      const rep = await backend.inspectGitcUplift();
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
      }));
      return rep;
    } catch {
      return null;
    }
  },

  checkGitcUpdate: async () => {
    const info = await backend.checkGitcUpdate();
    const rep = await backend.inspectGitcUplift().catch(() => get().gitcUplift);
    set((s) => ({
      gitcUpdate: info,
      gitcUplift: rep,
      statuses: rep ? { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) } : s.statuses,
    }));
    return info;
  },

  installGitcUplift: async (preset, manual, installNeuralSliders) => {
    set({
      busyModId: "gitc-uplift",
      progress: { modId: "gitc-uplift", percent: 5, current: 0, total: 5 },
    });
    try {
      const rep = await backend.installGitcUplift(preset, manual, installNeuralSliders);
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        gitcVerify: null,
        busyModId: null,
        progress: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },

  updateGitcUplift: async () => {
    set({
      busyModId: "gitc-uplift",
      progress: { modId: "gitc-uplift", percent: 5, current: 0, total: 5 },
    });
    try {
      const rep = await backend.updateGitcUplift();
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        gitcUpdate: s.gitcUpdate
          ? { ...s.gitcUpdate, hasUpdate: false, currentVersion: rep.installedVersion }
          : null,
        gitcVerify: null,
        busyModId: null,
        progress: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },

  changeGitcPreset: async (preset, manual) => {
    set({ busyModId: "gitc-uplift" });
    try {
      const rep = await backend.changeGitcPreset(preset, manual);
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        busyModId: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  uninstallGitcUplift: async () => {
    set({ busyModId: "gitc-uplift", progress: null });
    try {
      const rep = await backend.uninstallGitcUplift();
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        gitcVerify: null,
        busyModId: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  verifyGitcUplift: async () => {
    set({ busyModId: "gitc-uplift" });
    try {
      const res = await backend.verifyGitcUplift();
      const rep = await backend.inspectGitcUplift().catch(() => get().gitcUplift);
      set({ gitcVerify: res, gitcUplift: rep, busyModId: null });
      return res;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  pickNrDll: async () => {
    if (!hasBackend) return null;
    const rep = await backend.pickNrDll();
    if (rep) {
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
      }));
    }
    return rep;
  },

  loadNrDllVersions: async () => {
    const list = await backend.listNrDllVersions();
    set({ nrDllVersions: list });
    return list;
  },

  installNrDllVersion: async (version, url) => {
    set({ busyModId: "gitc-uplift" });
    try {
      const rep = await backend.installNrDllVersion(version, url);
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        busyModId: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  installRecommendedNrDll: async () => {
    set({ busyModId: "gitc-uplift" });
    try {
      const rep = await backend.installRecommendedNrDll();
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        busyModId: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  copyExistingNrDllToUplift: async () => {
    set({ busyModId: "gitc-uplift" });
    try {
      const rep = await backend.copyExistingNrDllToUplift();
      set((s) => ({
        gitcUplift: rep,
        statuses: { ...s.statuses, "gitc-uplift": gitcToModStatus(rep) },
        busyModId: null,
      }));
      return rep;
    } catch (err) {
      set({ busyModId: null });
      throw err;
    }
  },

  refreshCars: async () => {
    if (!hasBackend) return null;
    const rep = await backend.getCarsSettings();
    set({ cars: rep });
    return rep;
  },

  saveCarsSettings: async (config) => {
    const rep = await backend.saveCarsSettings(config);
    set({ cars: rep });
    return rep;
  },

  importCarModel: async () => {
    if (!hasBackend) return null;
    const res = await backend.pickAndImportCarModel();
    if (!res) return null;
    const [entries, state] = res;
    set({ cars: state });
    return entries;
  },

  deleteCarModel: async (carId) => {
    const state = await backend.deleteCarModel(carId);
    set({ cars: state });
    return state;
  },

  openCarsModelsFolder: async () => {
    if (!hasBackend) return;
    await backend.openCarsModelsFolder();
  },

  refreshHustling: async () => {
    if (!hasBackend) return null;
    const rep = await backend.getHustlingSettings();
    set({ hustling: rep });
    return rep;
  },

  saveHustlingSettings: async (config) => {
    const rep = await backend.saveHustlingSettings(config);
    set({ hustling: rep });
    return rep;
  },

  saveRentSettings: async (config) => {
    const saved = await backend.saveRentSettings(config);
    set({ rentConfig: saved });
    return saved;
  },

  saveContractorSettings: async (config) => {
    const saved = await backend.saveContractorSettings(config);
    set({ contractorConfig: saved });
    return saved;
  },

  savePandaMartSettings: async (config) => {
    const saved = await backend.savePandaMartSettings(config);
    set({ pandamartConfig: saved });
    return saved;
  },

  saveCharacterEditorSettings: async (config) => {
    const saved = await backend.saveCharacterEditorSettings(config);
    set({ characterEditorConfig: saved });
    return saved;
  },

  saveMapSettings: async (config) => {
    const saved = await backend.saveMapSettings(config);
    set({ mapConfig: saved });
    return saved;
  },

  savePoliceSettings: async (config) => {
    const saved = await backend.savePoliceSettings(config);
    set({ policeConfig: saved });
    return saved;
  },

  showToast: (tone, text) => {
    const id = ++toastSeq;
    set({ toast: { id, tone, text } });
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      if (get().toast?.id === id) set({ toast: null });
    }, 4500);
  },

  clearToast: () => set({ toast: null }),
  setAllModsVerify: (summary) => set({ allModsVerify: summary }),

  checkAppUpdates: async (silent = false) => {
    if (!hasBackend) return null;
    set({ checkingUpdates: true });
    try {
      const rep = await backend.checkAppUpdates();
      set({ appUpdates: rep, checkingUpdates: false });
      const isAr = useSettings.getState().locale === "ar";
      const modUpdateCount = Object.values(rep.modUpdates).filter((u) => u.installedVersion !== null).length;

      if (rep.hasLauncherUpdate && rep.launcherLatestVersion) {
        get().showToast(
          "accent",
          isAr
            ? `يتوفر تحديث جديد للانشر Wiiz (v${rep.launcherLatestVersion})`
            : `New Wiiz launcher update available (v${rep.launcherLatestVersion})`,
        );
      } else if (modUpdateCount > 0) {
        get().showToast(
          "accent",
          isAr
            ? `يتوفر تحديث لـ ${modUpdateCount} مود مثبّت`
            : `Updates available for ${modUpdateCount} installed mod(s)`,
        );
      } else if (!silent) {
        if (rep.online) {
          get().showToast(
            "ok",
            isAr ? "اللانشر وجميع المودات على أحدث إصدار" : "Wiiz and all mods are up to date",
          );
        } else {
          get().showToast(
            "accent",
            isAr
              ? "تعذّر الوصول لخادم التحديثات حالياً — جميع المودات المدمجة جاهزة للعمل"
              : "Could not reach update server right now — all bundled mods remain ready",
          );
        }
      }
      return rep;
    } catch (err) {
      set({ checkingUpdates: false });
      if (!silent) get().showToast("danger", String(err));
      return null;
    }
  },

  applyLauncherUpdate: async () => {
    if (!hasBackend) return;
    set({
      updatingLauncher: true,
      progress: { modId: "__launcher__", percent: 5, current: 0, total: 3 },
    });
    try {
      await backend.applyLauncherUpdate();
    } catch (err) {
      set({ updatingLauncher: false, progress: null });
      throw err;
    }
  },

  applyRemoteModUpdate: async (modId) => {
    if (!hasBackend) return;
    set({ busyModId: modId, progress: { modId, percent: 5, current: 0, total: 4 } });
    try {
      const state = await backend.applyRemoteModUpdate(modId);
      get().applyBootstrap(state);
      set((s) => {
        if (!s.appUpdates) return { busyModId: null, progress: null };
        const nextMods = { ...s.appUpdates.modUpdates };
        delete nextMods[modId];
        return {
          appUpdates: { ...s.appUpdates, modUpdates: nextMods },
          busyModId: null,
          progress: null,
        };
      });
    } catch (err) {
      set({ busyModId: null, progress: null });
      throw err;
    }
  },
}));
