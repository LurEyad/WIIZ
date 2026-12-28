import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  CheckCircle2,
  Cpu,
  Download,
  Eye,
  FolderSearch,
  Gamepad2,
  Info,
  Layers,
  Plus,
  RefreshCw,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Trash2,
} from "lucide-react";
import { Button } from "@/components/ui/Button";
import {
  CharacterEditorHeroControls,
  ContractorHeroControls,
  HustlingHeroControls,
  MapHeroControls,
  OpenMenuShortcut,
  PandaMartHeroControls,
  RentHeroControls,
} from "@/components/ui/GamepadIcons";
import { StatusDot, type Tone } from "@/components/ui/Status";
import { MODS } from "@/core/catalog";
import { hasBackend } from "@/core/backend";
import { useAppStore } from "@/store/app";
import { useNavigation } from "@/store/navigation";
import { useLocalized } from "@/i18n/useLocalized";
import { useSettings } from "@/store/settings";
import type { LocalizationConfig, ModDefinition, ModInstallStatus } from "@/core/types";
import { MenuCustomizeDrawer } from "./MenuCustomizeDrawer";
import { LocalizationDrawer } from "./LocalizationDrawer";
import { FontPreviewModal } from "./FontPreviewModal";
import { HustlingDrawer } from "./HustlingDrawer";
import { GameplayModDrawer, type GameplayDrawerModId } from "./GameplayModDrawer";
import { CharacterEditorDrawer } from "./CharacterEditorDrawer";
import { cn } from "@/lib/cn";

const TOP_PORTS = ["VODKA", "Darner", "Tequila", "LARP"];

function formatSize(bytes: number): string {
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(1)} MB`;
}

function statusTone(status: ModInstallStatus): Tone {
  switch (status) {
    case "installed":
      return "ok";
    case "update_available":
      return "accent";
    case "broken":
      return "danger";
    case "installing":
      return "accent";
    default:
      return "idle";
  }
}

const DEFAULT_LOC_CFG: LocalizationConfig = {
  scope: "full",
  fontId: "almarai",
  mode: "hook",
  includeXx: false,
  rebuildSource: false,
};

export function ModsPage() {
  const { t } = useTranslation();
  const l = useLocalized();
  const locale = useSettings((s) => s.locale);
  const isAr = locale === "ar";
  const go = useNavigation((s) => s.go);

  const port = useAppStore((s) => s.port);
  const packages = useAppStore((s) => s.packages);
  const statuses = useAppStore((s) => s.statuses);
  const localization = useAppStore((s) => s.localization);
  const characterEditorConfig = useAppStore((s) => s.characterEditorConfig);
  const mapConfig = useAppStore((s) => s.mapConfig);
  const fonts = useAppStore((s) => s.fonts);
  const locVerify = useAppStore((s) => s.locVerify);
  const busyModId = useAppStore((s) => s.busyModId);
  const progress = useAppStore((s) => s.progress);
  const lastVerify = useAppStore((s) => s.lastVerify);
  const appUpdates = useAppStore((s) => s.appUpdates);

  const installMod = useAppStore((s) => s.installMod);
  const applyRemoteModUpdate = useAppStore((s) => s.applyRemoteModUpdate);
  const uninstallMod = useAppStore((s) => s.uninstallMod);
  const verifyMod = useAppStore((s) => s.verifyMod);
  const installLocalization = useAppStore((s) => s.installLocalization);
  const customizeLocalization = useAppStore((s) => s.customizeLocalization);
  const uninstallLocalization = useAppStore((s) => s.uninstallLocalization);
  const verifyLocalization = useAppStore((s) => s.verifyLocalization);
  const showToast = useAppStore((s) => s.showToast);

  const [selectedId, setSelectedId] = useState<string>(MODS[0].id);
  const [menuCustomizeOpen, setMenuCustomizeOpen] = useState(false);
  const [hustlingDrawerOpen, setHustlingDrawerOpen] = useState(false);
  const [characterEditorDrawerOpen, setCharacterEditorDrawerOpen] = useState(false);
  const [gameplayDrawerModId, setGameplayDrawerModId] = useState<GameplayDrawerModId | null>(null);
  const [locDrawerOpen, setLocDrawerOpen] = useState(false);
  const [quickPreviewOpen, setQuickPreviewOpen] = useState(false);

  const selected = MODS.find((m) => m.id === selectedId) ?? MODS[0];
  const isLoc = selected.id === "wiiz-localization";
  const isHustling = selected.id === "wiiz-hustling";
  const isCharacterEditor = selected.id === "wiiz-character-editor";
  const isExtraGameplay =
    selected.id === "wiiz-rent" ||
    selected.id === "wiiz-contractor" ||
    selected.id === "wiiz-pandamart" ||
    selected.id === "wiiz-map";
  const meta = packages[selected.id];
  const verify = lastVerify[selected.id];
  const isBusy = busyModId === selected.id;

  const getModStatus = (mod: ModDefinition): ModInstallStatus => {
    if (busyModId === mod.id) return "installing";
    const remoteUpdate = appUpdates?.modUpdates?.[mod.id];
    if (mod.id === "wiiz-localization") {
      const base = localization?.status ?? "not_installed";
      if (base === "installed" && remoteUpdate) return "update_available";
      return base;
    }
    const base = statuses[mod.id]?.status ?? "not_installed";
    if (base === "installed" && remoteUpdate) return "update_available";
    return base;
  };

  const currentStatus = getModStatus(selected);
  const activeFont = fonts.find((f) => f.id === (localization?.config.fontId ?? "almarai")) ?? fonts[0];

  const openCustomizeForSelected = () => {
    if (isLoc) setLocDrawerOpen(true);
    else if (isHustling) setHustlingDrawerOpen(true);
    else if (isCharacterEditor) setCharacterEditorDrawerOpen(true);
    else if (isExtraGameplay) setGameplayDrawerModId(selected.id as GameplayDrawerModId);
    else setMenuCustomizeOpen(true);
  };

  /**
   * First-time Install:
   * - Customizable mods immediately open their Customize & Install sheet so the
   *   user configures language/keys/font/preset right when clicking Install.
   * - Non-customizable mods (e.g. Discord Status) install directly in one click.
   */
  const handleInstallClick = async () => {
    if (selected.customizable) {
      openCustomizeForSelected();
      return;
    }
    try {
      await installMod(selected.id);
      showToast("ok", t("mods.toasts.installed", { name: l(selected.name) }));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  /** Direct Update / Repair while keeping all user settings intact. */
  const handleUpdateOrRepair = async () => {
    // If a newer remote version is published in catalog.json, download & apply it cleanly!
    const remoteUpdate = appUpdates?.modUpdates?.[selected.id];
    if (remoteUpdate && currentStatus === "update_available") {
      try {
        await applyRemoteModUpdate(selected.id);
        showToast("ok", t("mods.toasts.updated", { name: l(selected.name) }));
      } catch (e) {
        showToast("danger", String(e));
      }
      return;
    }
    try {
      if (isLoc) {
        const rep = await installLocalization(localization?.config ?? DEFAULT_LOC_CFG);
        showToast(
          "ok",
          t("localization.toasts.updated", { version: rep.installedVersion ?? rep.bundledVersion }),
        );
      } else {
        await installMod(selected.id);
        showToast("ok", t("mods.toasts.updated", { name: l(selected.name) }));
      }
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleUninstall = async () => {
    try {
      if (isLoc) {
        await uninstallLocalization();
        showToast("ok", t("localization.toasts.uninstalled"));
      } else {
        await uninstallMod(selected.id);
        showToast("ok", t("mods.toasts.uninstalled", { name: l(selected.name) }));
      }
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleVerify = async () => {
    try {
      if (isLoc) {
        const res = await verifyLocalization();
        if (res.intact) showToast("ok", t("mods.toasts.verifyOk"));
        else showToast("danger", t("mods.toasts.verifyFailed"));
      } else {
        const res = await verifyMod(selected.id);
        if (res.intact) showToast("ok", t("mods.toasts.verifyOk"));
        else showToast("danger", t("mods.toasts.verifyFailed"));
      }
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleQuickSelectFont = async (fontId: string) => {
    if (!hasBackend || !port?.valid) return;
    if (localization && (localization.status === "installed" || localization.status === "update_available")) {
      try {
        await customizeLocalization({ ...localization.config, fontId });
        showToast("ok", t("localization.toasts.customized"));
      } catch (e) {
        showToast("danger", String(e));
      }
    } else {
      setLocDrawerOpen(true);
    }
  };

  const isModInstalled = (mod: ModDefinition) => {
    const st = getModStatus(mod);
    return st === "installed" || st === "update_available" || st === "broken";
  };

  const availableMods = MODS;
  const installedMods = availableMods.filter(isModInstalled);
  const notInstalledMods = availableMods.filter((m) => !isModInstalled(m));

  const renderLibraryItem = (mod: ModDefinition, installedGroup: boolean) => {
    const active = mod.id === selected.id;
    const st = getModStatus(mod);
    return (
      <button
        key={mod.id}
        type="button"
        onClick={() => setSelectedId(mod.id)}
        className={cn(
          "group relative flex min-h-0 max-h-[82px] w-full flex-1 items-center gap-2.5 rounded-xl border px-2.5 py-1.5 text-start transition-all duration-150",
          active
            ? "border-accent/55 bg-raised shadow-[0_6px_20px_rgba(0,0,0,0.35),inset_0_1px_0_rgba(255,255,255,0.06)]"
            : "border-line/35 bg-raised/25 hover:border-line/80 hover:bg-raised/65",
        )}
      >
        {/* Active vertical indicator bar */}
        {active && (
          <span
            aria-hidden
            className="absolute start-0 top-1/2 h-7 w-[3px] -translate-y-1/2 rounded-full bg-gradient-to-b from-[#ff5e7a] via-[#f4723c] to-[#ffd166]"
          />
        )}

        {/* Crisp artwork thumbnail */}
        <div
          className={cn(
            "relative h-[40px] w-[66px] shrink-0 overflow-hidden rounded-lg border transition-all",
            active ? "border-accent/45" : "border-white/10",
          )}
        >
          <img
            src={mod.artwork}
            alt={l(mod.name)}
            style={{ objectPosition: mod.artPosition }}
            className={cn(
              "h-full w-full object-cover transition-all duration-200",
              active
                ? "scale-[1.04] brightness-100"
                : installedGroup
                  ? "brightness-[0.84] group-hover:scale-[1.05] group-hover:brightness-100"
                  : "brightness-[0.68] saturate-[0.78] group-hover:scale-[1.05] group-hover:brightness-95 group-hover:saturate-100",
            )}
            draggable={false}
          />
        </div>

        {/* Name & concise tagline */}
        <div className="min-w-0 flex-1">
          <div className="flex items-center justify-between gap-2">
            <span
              className={cn(
                "truncate text-[14px] font-extrabold leading-snug",
                active ? "text-fg" : installedGroup ? "text-fg/92" : "text-fg-soft group-hover:text-fg",
              )}
            >
              {l(mod.name)}
            </span>

            {st === "update_available" ? (
              <span className="shrink-0 rounded-full bg-accent/18 px-1.5 py-0.5 text-[9.5px] font-extrabold text-accent">
                {isAr ? "تحديث" : "Update"}
              </span>
            ) : st === "broken" ? (
              <span className="shrink-0 rounded-full bg-danger/18 px-1.5 py-0.5 text-[9.5px] font-extrabold text-danger">
                {isAr ? "إصلاح" : "Fix"}
              </span>
            ) : installedGroup ? (
              <StatusDot tone="ok" />
            ) : (
              <span className="grid size-5 shrink-0 place-items-center rounded-md border border-line/80 bg-well/80 text-fg-muted transition-colors group-hover:border-accent/40 group-hover:text-accent">
                <Plus size={11} strokeWidth={2.5} />
              </span>
            )}
          </div>
          <div className="mt-0.5 truncate text-[11px] font-medium leading-tight text-fg-muted">
            {l(mod.tagline)}
          </div>
        </div>
      </button>
    );
  };

  // Detect control widget stat for the selected mod
  const controlStat = selected.stats.find(
    (s) =>
      s.kind === "shortcut" ||
      s.kind === "hustling_controls" ||
      s.kind === "rent_controls" ||
      s.kind === "contractor_controls" ||
      s.kind === "pandamart_controls" ||
      s.kind === "character_editor_controls" ||
      s.kind === "map_controls",
  );
  const highlightStats = selected.stats.filter((s) => !s.kind);

  const activeVerifyOk =
    (!isLoc && verify?.intact) || (isLoc && locVerify?.intact);

  const activeVerifyFail =
    (!isLoc && verify && !verify.intact) || (isLoc && locVerify && !locVerify.intact);

  return (
    <div className="relative flex h-full w-full overflow-hidden">
      {/* Start Column: Clean Mod Library */}
      <aside className="flex w-[320px] shrink-0 flex-col border-e border-line/70 bg-shell/55">
        <div className="flex items-center justify-between border-b border-line/60 px-4 py-2.5">
          <div className="flex items-center gap-2">
            <Layers size={15} className="text-accent" />
            <span className="text-[13px] font-extrabold text-fg">
              {isAr ? "مكتبة المودات" : "Mod Library"}
            </span>
          </div>
          <span className="rounded-full border border-line/80 bg-raised px-2.5 py-0.5 text-[11px] font-bold text-fg-soft">
            {t("mods.installedSummary", { installed: installedMods.length, total: availableMods.length })}
          </span>
        </div>

        <div className="flex min-h-0 flex-1 flex-col gap-2 overflow-hidden px-3 py-2">
          {installedMods.length > 0 && (
            <div
              className="flex min-h-0 flex-col"
              style={{ flexGrow: installedMods.length, flexBasis: 0 }}
            >
              <div className="mb-1 flex shrink-0 items-center justify-between px-1.5">
                <span className="flex items-center gap-1.5 text-[11px] font-extrabold uppercase tracking-wider text-fg-muted rtl:tracking-normal">
                  <StatusDot tone="ok" />
                  {isAr ? "المثبّتة" : "Installed"}
                </span>
                <span className="text-[10.5px] font-bold text-ok">{installedMods.length}</span>
              </div>
              <div className="flex min-h-0 flex-1 flex-col gap-1.5">
                {installedMods.map((mod) => renderLibraryItem(mod, true))}
              </div>
            </div>
          )}

          {notInstalledMods.length > 0 && (
            <div
              className={cn(
                "flex min-h-0 flex-col",
                installedMods.length > 0 && "border-t border-line/60 pt-2",
              )}
              style={{ flexGrow: notInstalledMods.length, flexBasis: 0 }}
            >
              <div className="mb-1 flex shrink-0 items-center justify-between px-1.5">
                <span className="flex items-center gap-1.5 text-[11px] font-extrabold uppercase tracking-wider text-fg-muted rtl:tracking-normal">
                  <StatusDot tone="idle" />
                  {isAr ? "غير مثبّتة" : "Available"}
                </span>
                <span className="text-[10.5px] font-bold text-fg-muted">{notInstalledMods.length}</span>
              </div>
              <div className="flex min-h-0 flex-1 flex-col gap-1.5">
                {notInstalledMods.map((mod) => renderLibraryItem(mod, false))}
              </div>
            </div>
          )}
        </div>
      </aside>

      {/* Main Stage: Editorial Cinematic Showcase */}
      <div className="scroll-area flex-1 p-6">
        <div className="mx-auto flex max-w-[960px] flex-col gap-4">
          {/* 1. Full-Bleed Cinematic Hero Card */}
          <section className="relative flex min-h-[345px] flex-col justify-between overflow-hidden rounded-2xl border border-white/[0.08] bg-raised shadow-[0_18px_48px_rgba(0,0,0,0.45)]">
            {/* Cross-fading GTA VI artwork backdrop */}
            <div aria-hidden className="pointer-events-none absolute inset-0 select-none overflow-hidden">
              {MODS.map((mod) => (
                <img
                  key={mod.id}
                  src={mod.artwork}
                  alt=""
                  loading="eager"
                  decoding="sync"
                  style={{ objectPosition: mod.heroArtPosition }}
                  className={cn(
                    "absolute inset-0 h-full w-full object-cover transition-opacity duration-300 ease-out will-change-[opacity]",
                    mod.id === selected.id ? "opacity-[0.72]" : "opacity-0",
                  )}
                  draggable={false}
                />
              ))}

              {/* Directional readability scrim: vibrant artwork on open side, crisp contrast under text */}
              <div
                className="absolute inset-0"
                style={{
                  background: isAr
                    ? "linear-gradient(to left, rgba(13,15,20,0.96) 0%, rgba(13,15,20,0.82) 38%, rgba(13,15,20,0.34) 68%, rgba(13,15,20,0.08) 100%)"
                    : "linear-gradient(to right, rgba(13,15,20,0.96) 0%, rgba(13,15,20,0.82) 38%, rgba(13,15,20,0.34) 68%, rgba(13,15,20,0.08) 100%)",
                }}
              />
              {/* Bottom gradient for crisp action bar */}
              <div
                className="absolute inset-0"
                style={{
                  background:
                    "linear-gradient(to top, rgba(13,15,20,0.94) 0%, rgba(13,15,20,0.38) 32%, rgba(13,15,20,0.04) 68%, rgba(13,15,20,0.28) 100%)",
                }}
              />
            </div>

            {/* Hero Top Content */}
            <div className="relative z-10 flex flex-1 flex-col justify-between p-6">
              {/* Top Meta Pills */}
              <div className="flex flex-wrap items-center gap-2">
                <span
                  className={cn(
                    "inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-[11.5px] font-extrabold backdrop-blur-md",
                    currentStatus === "installed" && "border-ok/30 bg-ok/12 text-ok",
                    currentStatus === "update_available" && "border-accent/40 bg-accent/16 text-accent",
                    currentStatus === "broken" && "border-danger/40 bg-danger/15 text-danger",
                    (currentStatus === "not_installed" || currentStatus === "soon" || currentStatus === "installing") &&
                      "border-white/12 bg-black/45 text-fg-soft",
                  )}
                >
                  <StatusDot tone={statusTone(currentStatus)} />
                  {t(`mods.status.${currentStatus}`)}
                </span>

                {meta && (
                  <span
                    dir="ltr"
                    className="rounded-full border border-white/10 bg-black/45 px-2.5 py-1 text-[11px] font-bold text-fg-soft backdrop-blur-md"
                  >
                    {formatSize(meta.installedSize)}
                  </span>
                )}

                {isLoc && localization && (currentStatus === "installed" || currentStatus === "update_available") && (
                  <>
                    <span className="rounded-full border border-sky/30 bg-sky/14 px-2.5 py-1 text-[11px] font-bold text-sky backdrop-blur-md">
                      {t(`localization.scope.${localization.config.scope}`)}
                    </span>
                    {activeFont && (
                      <span className="rounded-full border border-white/10 bg-black/45 px-2.5 py-1 text-[11px] font-bold text-fg-soft backdrop-blur-md">
                        {isAr ? activeFont.nameAr : activeFont.nameEn}
                      </span>
                    )}
                  </>
                )}

                {activeVerifyOk && (
                  <span className="ms-auto inline-flex items-center gap-1.5 rounded-full border border-ok/30 bg-ok/12 px-2.5 py-1 text-[11px] font-bold text-ok backdrop-blur-md">
                    <CheckCircle2 size={13} />
                    {t("mods.verifyBadgeOk")}
                  </span>
                )}
                {activeVerifyFail && (
                  <span className="ms-auto inline-flex items-center gap-1.5 rounded-full border border-danger/35 bg-danger/15 px-2.5 py-1 text-[11px] font-bold text-danger backdrop-blur-md">
                    <Info size={13} />
                    {isAr ? "يحتاج إصلاح" : "Needs repair"}
                  </span>
                )}
              </div>

              {/* Title & Concise Tagline */}
              <div className="my-5 max-w-[580px]">
                <h1 className="text-[32px] font-extrabold leading-tight tracking-[-0.02em] text-white drop-shadow-[0_2px_12px_rgba(0,0,0,0.65)] rtl:tracking-normal">
                  {l(selected.name)}
                </h1>
                <p className="mt-1.5 text-[14px] font-medium leading-relaxed text-fg-soft drop-shadow-[0_1px_6px_rgba(0,0,0,0.75)]">
                  {l(selected.tagline)}
                </p>
              </div>

              {/* Live progress bar */}
              {isBusy && progress && progress.modId === selected.id && (
                <div className="mb-4 max-w-[440px]">
                  <div className="mb-1.5 flex items-center justify-between text-[12px] font-bold text-fg-soft">
                    <span>
                      {isLoc ? t("localization.installingProgress") : t("mods.installingProgress")}
                    </span>
                    <span dir="ltr">{progress.percent}%</span>
                  </div>
                  <div className="h-2 overflow-hidden rounded-full bg-black/50">
                    <div
                      className="h-full rounded-full bg-gradient-to-r from-[#ff5e7a] via-[#f4723c] to-[#ffd166] transition-all duration-150"
                      style={{ width: `${progress.percent}%` }}
                    />
                  </div>
                </div>
              )}

              {/* Clean, Focused Action Bar */}
              <div className="flex flex-wrap items-center gap-2.5">
                {!port?.valid ? (
                  <>
                    <Button
                      variant="primary"
                      icon={<FolderSearch size={15} strokeWidth={2.2} />}
                      onClick={() => go("settings")}
                    >
                      {t("mods.selectPortFirst")}
                    </Button>
                    {isLoc && (
                      <Button variant="secondary" icon={<Eye size={14} />} onClick={() => setQuickPreviewOpen(true)}>
                        {t("localization.fonts.preview")}
                      </Button>
                    )}
                  </>
                ) : currentStatus === "installed" || currentStatus === "update_available" ? (
                  <>
                    {/* Update button for ALL mods including Arabic Localization & Frame Gen! */}
                    {currentStatus === "update_available" && (
                      <Button
                        variant="primary"
                        icon={<RefreshCw size={15} strokeWidth={2.2} />}
                        disabled={isBusy || !hasBackend}
                        onClick={() => void handleUpdateOrRepair()}
                      >
                        {t("mods.actions.update")}
                      </Button>
                    )}

                    {/* Customize appears ONLY after the mod is installed */}
                    {selected.customizable && (
                      <Button
                        variant={currentStatus === "update_available" ? "secondary" : "primary"}
                        icon={<SlidersHorizontal size={15} strokeWidth={2.2} />}
                        disabled={isBusy}
                        onClick={openCustomizeForSelected}
                      >
                        {t("mods.actions.customize")}
                      </Button>
                    )}

                    <Button
                      variant="secondary"
                      icon={<ShieldCheck size={14} strokeWidth={2} />}
                      disabled={isBusy || !hasBackend}
                      onClick={() => void handleVerify()}
                    >
                      {t("mods.actions.verify")}
                    </Button>

                    <Button
                      variant="ghost"
                      icon={<Trash2 size={14} strokeWidth={2} />}
                      disabled={isBusy || !hasBackend}
                      onClick={() => void handleUninstall()}
                      className="text-fg-soft hover:bg-danger/15 hover:text-danger"
                    >
                      {isLoc ? t("localization.actions.remove") : t("mods.actions.uninstall")}
                    </Button>
                  </>
                ) : currentStatus === "broken" ? (
                  <>
                    <Button
                      variant="primary"
                      icon={<RefreshCw size={15} strokeWidth={2.2} />}
                      disabled={isBusy || !hasBackend}
                      onClick={() => void handleUpdateOrRepair()}
                    >
                      {t("mods.actions.repair")}
                    </Button>
                    <Button
                      variant="ghost"
                      icon={<Trash2 size={14} strokeWidth={2} />}
                      disabled={isBusy || !hasBackend}
                      onClick={() => void handleUninstall()}
                      className="text-fg-soft hover:bg-danger/15 hover:text-danger"
                    >
                      {isLoc ? t("localization.actions.remove") : t("mods.actions.uninstall")}
                    </Button>
                  </>
                ) : (
                  /* NOT INSTALLED: Single clean Install CTA — opens customization immediately on click! */
                  <>
                    <Button
                      variant="primary"
                      icon={<Download size={15} strokeWidth={2.2} />}
                      disabled={isBusy || !hasBackend}
                      onClick={() => void handleInstallClick()}
                    >
                      {isBusy ? t("mods.status.installing") : t("mods.actions.install")}
                    </Button>
                    {isLoc && (
                      <Button variant="secondary" icon={<Eye size={14} />} onClick={() => setQuickPreviewOpen(true)}>
                        {t("localization.fonts.preview")}
                      </Button>
                    )}
                  </>
                )}
              </div>
            </div>
          </section>

          {/* 2. Clean 2-Card Bento Details Grid */}
          <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
            {/* Overview & Top Supported Ports Card */}
            <section
              className={cn(
                "flex flex-col justify-between rounded-2xl border border-line/80 bg-raised/70 p-5 shadow-[0_6px_24px_rgba(0,0,0,0.2)]",
                controlStat || isLoc ? "lg:col-span-7" : "lg:col-span-12",
              )}
            >
              <div>
                <div className="mb-2.5 flex items-center gap-2 text-[12px] font-extrabold text-fg-muted">
                  <Sparkles size={14} className="text-accent" />
                  <span>{isAr ? "عن المود" : "Overview"}</span>
                </div>
                <p className="text-[13.5px] font-medium leading-[1.7] text-fg-soft">
                  {l(selected.description)}
                </p>

                {highlightStats.length > 0 && (
                  <div className="mt-4 flex flex-wrap gap-2.5">
                    {highlightStats.map((st, idx) => (
                      <div
                        key={idx}
                        className="rounded-xl border border-line/80 bg-well/75 px-3.5 py-2"
                      >
                        <div dir={st.ltr ? "ltr" : undefined} className="text-[14px] font-extrabold text-fg">
                          {l(st.value)}
                        </div>
                        <div className="mt-0.5 text-[11px] font-medium text-fg-muted">{l(st.label)}</div>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {/* Clean Top 4 Supported Ports */}
              <div className="mt-5 flex flex-wrap items-center justify-between gap-2 border-t border-line/70 pt-3.5">
                <div className="flex items-center gap-1.5 text-[11.5px] font-bold text-fg-muted">
                  <Cpu size={13} className="text-fg-muted" />
                  <span>{isAr ? "أشهر البورتات المدعومة" : "Top Supported Ports"}</span>
                </div>
                <div dir="ltr" className="flex flex-wrap items-center gap-1.5">
                  {TOP_PORTS.map((portName) => (
                    <span
                      key={portName}
                      className="rounded-md border border-line/90 bg-well px-2 py-0.5 text-[10.5px] font-extrabold tracking-wide text-fg-soft"
                    >
                      {portName}
                    </span>
                  ))}
                </div>
              </div>
            </section>

            {/* Controls / Quick Access Card */}
            {(controlStat || isLoc) && (
              <section className="flex flex-col justify-between rounded-2xl border border-line/80 bg-raised/70 p-5 shadow-[0_6px_24px_rgba(0,0,0,0.2)] lg:col-span-5">
                {controlStat ? (
                  <div>
                    <div className="mb-3 flex items-center gap-2 text-[12px] font-extrabold text-fg-muted">
                      <Gamepad2 size={14} className="text-accent" />
                      <span>{isAr ? "التحكم والاختصارات" : "Controls & Shortcuts"}</span>
                    </div>

                    <div className="rounded-xl border border-line/70 bg-well/75 p-4">
                      {controlStat.kind === "shortcut" ? (
                        <OpenMenuShortcut openKey={port?.openKey ?? "F4"} />
                      ) : controlStat.kind === "hustling_controls" ? (
                        <HustlingHeroControls />
                      ) : controlStat.kind === "rent_controls" ? (
                        <RentHeroControls locale={locale} />
                      ) : controlStat.kind === "contractor_controls" ? (
                        <ContractorHeroControls locale={locale} />
                      ) : controlStat.kind === "pandamart_controls" ? (
                        <PandaMartHeroControls locale={locale} />
                      ) : controlStat.kind === "character_editor_controls" ? (
                        <CharacterEditorHeroControls
                          locale={locale}
                          editorKey={characterEditorConfig.editorKey}
                          padOpen={characterEditorConfig.padOpen}
                        />
                      ) : controlStat.kind === "map_controls" ? (
                        <MapHeroControls
                          locale={locale}
                          keyOpen={mapConfig.keyOpen}
                          keyGps={mapConfig.keyGps}
                          padOpen={mapConfig.padOpen}
                        />
                      ) : null}
                    </div>
                  </div>
                ) : isLoc ? (
                  <div className="flex h-full flex-col justify-between">
                    <div>
                      <div className="mb-3 flex items-center gap-2 text-[12px] font-extrabold text-fg-muted">
                        <Eye size={14} className="text-sky" />
                        <span>{isAr ? "الخط العربي" : "Arabic Font"}</span>
                      </div>
                      <div className="rounded-xl border border-line/70 bg-well/75 p-4">
                        <div className="text-[14px] font-extrabold text-fg">
                          {activeFont ? (isAr ? activeFont.nameAr : activeFont.nameEn) : "Almarai"}
                        </div>
                        <p className="mt-1 text-[12px] font-medium text-fg-muted">
                          {activeFont ? (isAr ? activeFont.styleAr : activeFont.styleEn) : ""}
                        </p>
                      </div>
                    </div>

                    <div className="mt-4">
                      <Button
                        variant="secondary"
                        icon={<Eye size={14} />}
                        onClick={() => setQuickPreviewOpen(true)}
                        className="w-full"
                      >
                        {t("localization.fonts.preview")}
                      </Button>
                    </div>
                  </div>
                ) : null}
              </section>
            )}
          </div>
        </div>
      </div>

      {/* Drawers & Modals */}
      <MenuCustomizeDrawer open={menuCustomizeOpen} onClose={() => setMenuCustomizeOpen(false)} />
      <HustlingDrawer open={hustlingDrawerOpen} onClose={() => setHustlingDrawerOpen(false)} />
      <CharacterEditorDrawer
        open={characterEditorDrawerOpen}
        onClose={() => setCharacterEditorDrawerOpen(false)}
      />
      <GameplayModDrawer modId={gameplayDrawerModId} onClose={() => setGameplayDrawerModId(null)} />
      <LocalizationDrawer open={locDrawerOpen} onClose={() => setLocDrawerOpen(false)} />
      <FontPreviewModal
        open={quickPreviewOpen}
        fonts={fonts}
        initialFontId={localization?.config.fontId ?? "almarai"}
        onSelect={(fontId) => void handleQuickSelectFont(fontId)}
        onClose={() => setQuickPreviewOpen(false)}
      />
    </div>
  );
}
