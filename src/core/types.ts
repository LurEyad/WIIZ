export type Locale = "en" | "ar";

export type LocalizedText = Record<Locale, string>;

export type PortKind =
  | "vodka"
  | "tequila"
  | "whiskey"
  | "larp"
  | "larpmorebetter"
  | "shadder"
  | "nerr"
  | "bandaid"
  | "minixs"
  | "victory"
  | "darner"
  | "mandy"
  | "kelvaroq"
  | "custom";

export interface PortInfo {
  kind: PortKind;
  label: string;
  portKey: string;
  rootPath: string;
  loaderDir: string | null;
  modsDir: string;
  darnerHome: string | null;
  openKey: string;
  sourceLayout: string | null;
  hasNativeArabicHook: boolean;
  valid: boolean;
}

export interface PackageMeta {
  id: string;
  version: string;
  installedSize: number;
  fileCount: number;
  stringCount?: number | null;
  dialogueCount?: number | null;
}

export type ModInstallStatus = "not_installed" | "installed" | "update_available" | "broken" | "installing" | "soon";

export interface ModStatusReport {
  modId: string;
  status: "not_installed" | "installed" | "update_available" | "broken";
  installedVersion: string | null;
  managedByWiiz: boolean;
  fileCount: number;
  presentCount: number;
}

export interface VerifyReport {
  modId: string;
  total: number;
  ok: number;
  missing: number;
  modified: number;
  intact: boolean;
}

export interface ProgressEvent {
  modId: string;
  percent: number;
  current: number;
  total: number;
}

export interface MenuConfig {
  language: string;
  menuKey: string;
  menuX: number;
  menuWidth: number;
  showLogo: boolean;
  showHints: boolean;
  styledHeadings: boolean;
}

export type LocalizationScope = "full" | "custom" | "dialogue";
export type LocalizationMode = "hook" | "fit" | "probe";

export interface LocalizationSections {
  dialogues: boolean;
  street: boolean;
  missions: boolean;
  ui: boolean;
  vehicles: boolean;
  weapons: boolean;
  clothing: boolean;
  phone: boolean;
}

export interface LocalizationConfig {
  scope: LocalizationScope;
  fontId: string;
  mode: LocalizationMode;
  includeXx: boolean;
  rebuildSource: boolean;
  sections?: LocalizationSections;
}

export interface ArabicFontOption {
  id: string;
  nameEn: string;
  nameAr: string;
  styleEn: string;
  styleAr: string;
  previewFamily: string;
  builtIn: boolean;
  sizeBytes: number;
  archivePath: string | null;
  customPath: string | null;
}

export interface OperationLogEntry {
  timestampUnix: number;
  level: "info" | "ok" | "warn" | "error";
  action: string;
  message: string;
}

export interface LocalizationStatusReport {
  status: "not_installed" | "installed" | "update_available" | "broken";
  installedVersion: string | null;
  bundledVersion: string;
  config: LocalizationConfig;
  hookStatus: "source_patched" | "native_hook" | "files_ready_hook_needed";
  sourceLayout: string | null;
  portLabel: string;
  portRoot: string;
  totalStrings: number;
  activeStrings: number;
  fileCount: number;
  presentCount: number;
  backupCount: number;
  backupsIntact: boolean;
  logs: OperationLogEntry[];
}

export interface LocalizationVerifyReport {
  total: number;
  ok: number;
  missing: number;
  modified: number;
  backupsChecked: number;
  backupsOk: number;
  intact: boolean;
}

export interface LocalizationUpdateInfo {
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  publishedAt: string;
  changelog: string;
  downloadUrl: string | null;
}

export type GitcPresetId = "max_quality" | "balanced" | "light" | "custom" | "developer_default";

export interface GitcManualOptions {
  nrEnabled: boolean;
  workingScalePct: number; // 100 | 75 | 50
  style: number; // 0 = Standard | 1 = Natural | 2 = Cinematic
  skinProtection: boolean;
  passCount: number; // 1 | 2 | 3
  fgEnabled: boolean;
  fgMultiplier: number; // 1 = 2x | 2 = 3x | 3 = 4x
  showFps: boolean;
}

export interface Dlss5Prefs {
  preset: GitcPresetId | string;
  manual: GitcManualOptions;
}

export interface NrDllVersionOption {
  version: string;
  url: string;
}

export interface GitcCurrentSettings {
  iniExists: boolean;
  nrEnabled: boolean | null;
  workingScalePct: number | null;
  style: number | null;
  skinProtection: boolean | null;
  passCount: number | null;
  fgEnabled: boolean | null;
  fgMultiplier: number | null;
  showFps: boolean | null;
  userModified: boolean;
}

export interface GitcConflictItem {
  kind: "wrong_nr_dll_gen" | "reshade_conflict" | "existing_optiscaler" | string;
  severity: "warn" | "error" | "info";
  fileName: string;
  filePath: string;
  messageEn: string;
  messageAr: string;
  suggestionEn: string;
  suggestionAr: string;
}

export interface GitcPreflightReport {
  portValid: boolean;
  portLabel: string;
  exeDir: string;
  writable: boolean;
  freeSpaceMb: number | null;
  hasEnoughSpace: boolean;
  gpuName: string | null;
  driverVersion: string | null;
  driverMeetsMin: boolean;
  recommendedNrVersion: string;
  recommendedNrReasonEn: string;
  recommendedNrReasonAr: string;
  isNvidia: boolean;
  isRtx: boolean;
  isRtx50: boolean;
  nrDllStatus: "present" | "in_legacy_subfolder" | "missing" | string;
  nrDllPath: string;
  nrDllSha256: string | null;
  rhiCachedNrDll: string | null;
  legacyGitcPresent: boolean;
  existingOptiscalerPresent: boolean;
  conflicts: GitcConflictItem[];
}

export interface GitcStatusReport {
  status: "not_installed" | "installed" | "update_available" | "broken";
  engine: "optiscaler-f5" | "legacy" | "none" | string;
  installedVersion: string | null;
  latestVersion: string | null;
  hasUpdate: boolean;
  initialPreset: GitcPresetId | string | null;
  savedPrefs: Dlss5Prefs;
  fileCount: number;
  presentCount: number;
  backupCount: number;
  sizeBytes: number | null;
  currentSettings: GitcCurrentSettings;
  preflight: GitcPreflightReport;
  logs: OperationLogEntry[];
}

export interface GitcVerifyReport {
  total: number;
  ok: number;
  missing: number;
  modified: number;
  nrDllPresent: boolean;
  forwarderPresent: boolean;
  f5lowPresent: boolean;
  backupsOk: number;
  intact: boolean;
}

export interface RemoteModUpdateInfo {
  modId: string;
  installedVersion: string | null;
  latestVersion: string;
  url: string;
  sha256: string;
  size: number;
}

export interface AppUpdatesReport {
  online: boolean;
  releasesRepo: string;
  launcherCurrentVersion: string;
  launcherLatestVersion: string | null;
  hasLauncherUpdate: boolean;
  launcherDownloadUrl: string | null;
  launcherSha256: string | null;
  launcherSize: number | null;
  launcherNotesAr: string | null;
  launcherNotesEn: string | null;
  modUpdates: Record<string, RemoteModUpdateInfo>;
  checkedAt: string;
}

export interface GitcUpdateInfo {
  currentVersion: string | null;
  latestVersion: string;
  hasUpdate: boolean;
  publishedAt: string;
  changelog: string;
  zipUrl: string;
  zipSize: number;
  zipSha256: string | null;
  sumsUrl: string | null;
}

export interface ModStat {
  value: LocalizedText;
  label: LocalizedText;
  ltr?: boolean;
  kind?:
    | "shortcut"
    | "ports"
    | "home_key"
    | "hustling_controls"
    | "rent_controls"
    | "contractor_controls"
    | "pandamart_controls"
    | "police_controls"
    | "character_editor_controls"
    | "map_controls";
}

export interface ZftCarEntry {
  id: string;
  label: string;
  targetVehicle: string;
  libraryFile: string;
  deployedFile: string;
  sizeBytes: number;
  virtBytes: number;
  physBytes: number;
  enabled: boolean;
}

export interface CarsConfig {
  enabled: boolean;
  cars: ZftCarEntry[];
}

export interface CarsStateReport {
  config: CarsConfig;
  activeCount: number;
  logTail: string | null;
}

export interface HustlingConfig {
  language: string;
  keyMenu: string;
  keyUse: string;
  keyYes: string;
  keyNo: string;
  keyLater: string;
  keyAdmin: string;
  adminEnabled: boolean;
  wallpaperEnabled: boolean;
  showBag?: boolean;
}

export interface ViseConflictWarning {
  code: string;
  severity: "info" | "warn" | "error" | string;
  messageEn: string;
  messageAr: string;
}

export interface HustlingStateReport {
  status: ModStatusReport;
  config: HustlingConfig;
  viseReady: boolean;
  menuKeyInUse: string;
  conflicts: ViseConflictWarning[];
}

export interface RentConfig {
  language: string;
  gangTakeovers: boolean;
  rentMultiplier: number;
  editorEnabled: boolean;
}

export interface ContractorConfig {
  language: string;
  hudEnabled: boolean;
  payToBuckme: boolean;
  gpsRoute: boolean;
  keyAnywhere: string;
}

export interface PandaMartConfig {
  language: string;
}

export interface CharacterEditorConfig {
  language: string;
  editorKey: string;
  padOpen: string;
  hollowFix: boolean;
  ui3: boolean;
}

export interface MapConfig {
  language: string;
  keyOpen: string;
  keyMark: string;
  keyGps: string;
  padOpen: boolean;
  rangeM: number;
  hideFound: boolean;
}

export interface PoliceConfig {
  language: string;
  radioKey: string;
  controllerChord: string;
  offerInterval: number;
  radioChatter: number;
  volume: number;
  dispatchVoice: boolean;
  dispatchChime: boolean;
  dialogueVoice: boolean;
  emergencySpill: number;
  resistancePercent: number;
  calloutShooting: boolean;
  calloutPursuit: boolean;
  calloutStoreAlarm: boolean;
  calloutMedical: boolean;
  calloutStabbing: boolean;
}

export type ModCategory = "core" | "gameplay";

export interface ModDefinition {
  id: string;
  category: ModCategory;
  name: LocalizedText;
  tagline: LocalizedText;
  description: LocalizedText;
  artwork: string;
  artPosition: string;
  heroArtPosition: string;
  bundled: boolean;
  customizable: boolean;
  accent: "orange" | "sky" | "emerald" | "violet";
  stats: ModStat[];
  components?: LocalizedText[];
}

export interface AppSettings {
  locale: Locale;
  portPath: string | null;
}

export interface BootstrapState {
  settings: AppSettings;
  port: PortInfo | null;
  detectedPorts: PortInfo[];
  packages: PackageMeta[];
  statuses: ModStatusReport[];
  localization: LocalizationStatusReport | null;
  gitcUplift: GitcStatusReport | null;
  cars: CarsStateReport;
  hustling: HustlingStateReport;
  rentConfig: RentConfig;
  contractorConfig: ContractorConfig;
  pandamartConfig: PandaMartConfig;
  policeConfig: PoliceConfig;
  characterEditorConfig: CharacterEditorConfig;
  mapConfig: MapConfig;
  fonts: ArabicFontOption[];
  dataDir: string;
}
