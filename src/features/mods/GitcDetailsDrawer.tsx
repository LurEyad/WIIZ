import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Download,
  FilePlus2,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import { Button } from "@/components/ui/Button";
import { hasBackend } from "@/core/backend";
import { useAppStore } from "@/store/app";
import { useSettings } from "@/store/settings";
import type { GitcManualOptions, GitcPresetId } from "@/core/types";
import { DEFAULT_MANUAL_OPTIONS, GITC_PRESETS, GitcManualFields } from "./GitcInstallModal";
import { cn } from "@/lib/cn";

function formatDiskSpace(mb: number, locale: string): string {
  if (mb >= 1024 * 1024) {
    const tb = (mb / (1024 * 1024)).toFixed(2);
    return locale === "ar" ? `${tb} تيرا` : `${tb} TB`;
  }
  if (mb >= 1024) {
    const gb = (mb / 1024).toFixed(1);
    return locale === "ar" ? `${gb} قيقا` : `${gb} GB`;
  }
  return locale === "ar" ? `${mb} ميقا` : `${mb} MB`;
}

export function GitcDetailsDrawer({
  open,
  initialMode = "details",
  onClose,
}: {
  open: boolean;
  initialMode?: "details" | "customize";
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const locale = useSettings((s) => s.locale);

  const gitc = useAppStore((s) => s.gitcUplift);
  const gitcUpdate = useAppStore((s) => s.gitcUpdate);
  const nrDllVersions = useAppStore((s) => s.nrDllVersions);
  const busyModId = useAppStore((s) => s.busyModId);
  const progress = useAppStore((s) => s.progress);
  const checkGitcUpdate = useAppStore((s) => s.checkGitcUpdate);
  const updateGitcUplift = useAppStore((s) => s.updateGitcUplift);
  const changeGitcPreset = useAppStore((s) => s.changeGitcPreset);
  const uninstallGitcUplift = useAppStore((s) => s.uninstallGitcUplift);
  const verifyGitcUplift = useAppStore((s) => s.verifyGitcUplift);
  const pickNrDll = useAppStore((s) => s.pickNrDll);
  const loadNrDllVersions = useAppStore((s) => s.loadNrDllVersions);
  const installNrDllVersion = useAppStore((s) => s.installNrDllVersion);
  const installRecommendedNrDll = useAppStore((s) => s.installRecommendedNrDll);
  const copyExistingNrDllToUplift = useAppStore((s) => s.copyExistingNrDllToUplift);
  const showToast = useAppStore((s) => s.showToast);

  const [checking, setChecking] = useState(false);
  const [changingPreset, setChangingPreset] = useState(false);
  const [pendingPreset, setPendingPreset] = useState<GitcPresetId>("balanced");
  const [pendingManual, setPendingManual] = useState<GitcManualOptions>(DEFAULT_MANUAL_OPTIONS);
  const [nrVersionsOpen, setNrVersionsOpen] = useState(false);
  const [loadingVersions, setLoadingVersions] = useState(false);
  const [logsOpen, setLogsOpen] = useState(false);

  useEffect(() => {
    if (!open || !gitc) return;
    const isInstalled = gitc.status === "installed" || gitc.status === "update_available";
    const cur = gitc.currentSettings;
    const raw = (isInstalled ? gitc.initialPreset : gitc.savedPrefs?.preset) ?? "balanced";
    const normalized: GitcPresetId =
      raw === "high_quality"
        ? "max_quality"
        : raw === "performance"
          ? "light"
          : GITC_PRESETS.includes(raw as GitcPresetId)
            ? (raw as GitcPresetId)
            : "balanced";
    setPendingPreset(normalized);
    if (isInstalled && cur.iniExists) {
      setPendingManual({
        nrEnabled: cur.nrEnabled ?? DEFAULT_MANUAL_OPTIONS.nrEnabled,
        workingScalePct: cur.workingScalePct ?? DEFAULT_MANUAL_OPTIONS.workingScalePct,
        style: cur.style ?? DEFAULT_MANUAL_OPTIONS.style,
        skinProtection: cur.skinProtection ?? DEFAULT_MANUAL_OPTIONS.skinProtection,
        passCount:
          cur.passCount && cur.passCount >= 1 && cur.passCount <= 3
            ? cur.passCount
            : DEFAULT_MANUAL_OPTIONS.passCount,
        fgEnabled: cur.fgEnabled ?? DEFAULT_MANUAL_OPTIONS.fgEnabled,
        fgMultiplier:
          cur.fgMultiplier && cur.fgMultiplier >= 1 && cur.fgMultiplier <= 3
            ? cur.fgMultiplier
            : DEFAULT_MANUAL_OPTIONS.fgMultiplier,
        showFps: cur.showFps ?? DEFAULT_MANUAL_OPTIONS.showFps,
      });
    } else {
      setPendingManual(gitc.savedPrefs?.manual ?? DEFAULT_MANUAL_OPTIONS);
    }
    setChangingPreset(initialMode === "customize");
  }, [open, initialMode, gitc]);

  if (!open || !gitc) return null;

  const isBusy = busyModId === "gitc-uplift";
  const isInstalled = gitc.status === "installed" || gitc.status === "update_available";
  const pf = gitc.preflight;
  const cur = gitc.currentSettings;

  const handleCheckUpdate = async () => {
    setChecking(true);
    try {
      const info = await checkGitcUpdate();
      if (info.hasUpdate) {
        showToast("accent", t("gitc.toasts.updateAvailable", { version: info.latestVersion }));
      } else {
        showToast("ok", t("gitc.toasts.upToDate", { version: info.latestVersion }));
      }
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setChecking(false);
    }
  };

  const handleUpdate = async () => {
    try {
      const rep = await updateGitcUplift();
      showToast("ok", t("gitc.toasts.updated", { version: rep.installedVersion ?? "" }));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleApplyPresetChange = async () => {
    try {
      await changeGitcPreset(pendingPreset, pendingPreset === "custom" ? pendingManual : null);
      setChangingPreset(false);
      showToast("ok", isInstalled ? t("gitc.toasts.presetChanged") : t("gitc.toasts.prefsSaved"));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleToggleNrVersions = async () => {
    const next = !nrVersionsOpen;
    setNrVersionsOpen(next);
    if (next && nrDllVersions.length === 0) {
      setLoadingVersions(true);
      try {
        await loadNrDllVersions();
      } catch (e) {
        showToast("danger", String(e));
      } finally {
        setLoadingVersions(false);
      }
    }
  };

  const handleInstallNrVersion = async (version: string, url: string) => {
    try {
      await installNrDllVersion(version, url);
      setNrVersionsOpen(false);
      showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleInstallRecommendedNr = async () => {
    try {
      await installRecommendedNrDll();
      setNrVersionsOpen(false);
      showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleCopyNr = async () => {
    try {
      await copyExistingNrDllToUplift();
      showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleVerify = async () => {
    try {
      const res = await verifyGitcUplift();
      if (res.intact) {
        showToast("ok", t("gitc.toasts.verifyOk", { count: res.ok }));
      } else {
        showToast("danger", t("gitc.toasts.verifyFail", { missing: res.missing, modified: res.modified }));
      }
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleUninstall = async () => {
    try {
      await uninstallGitcUplift();
      showToast("ok", t("gitc.toasts.uninstalled"));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handlePickDll = async () => {
    try {
      const rep = await pickNrDll();
      if (rep) showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const fgMultText = cur.fgMultiplier ? `${cur.fgMultiplier + 1}x` : "3x";
  const liveSummary = cur.iniExists
    ? `NR ${cur.nrEnabled ? `${cur.workingScalePct ?? 75}%` : "OFF"} · FG ${cur.fgEnabled ? `F5Low ${fgMultText}` : "OFF"} · ${cur.passCount ?? 1}P`
    : "—";

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/60 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[500px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">
              {initialMode === "customize" ? t("gitc.details.customizeTitle") : t("gitc.details.title")}
            </h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">{t("gitc.details.subtitle")}</p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label={t("common.close")}
            className="grid size-8 place-items-center rounded-lg text-fg-muted transition-colors hover:bg-raised hover:text-fg"
          >
            <X size={16} />
          </button>
        </div>

        {/* Body */}
        <div className="scroll-area flex-1 space-y-4 px-6 py-5">
          {/* 1. Settings & Customization (works BOTH before and after install!) */}
          <section className="rounded-xl border border-line bg-raised/70 p-4">
            <div className="flex items-center justify-between gap-2">
              <h3 className="text-[12.5px] font-bold text-fg">{t("gitc.details.settingsSection")}</h3>
              {isInstalled && (
                <span
                  className={cn(
                    "rounded px-2 py-0.5 text-[10.5px] font-bold",
                    cur.userModified ? "bg-accent/15 text-accent" : "bg-ok/15 text-ok",
                  )}
                >
                  {cur.userModified ? t("gitc.details.modifiedInGame") : t("gitc.details.matchesPreset")}
                </span>
              )}
            </div>

            {isInstalled && (
              <div className="mt-3 grid grid-cols-2 gap-2 text-[12px]">
                <div className="rounded-lg bg-well/80 p-2.5">
                  <div className="text-[10.5px] font-semibold text-fg-muted">{t("gitc.details.initialPreset")}</div>
                  <div className="mt-0.5 font-bold text-fg">
                    {gitc.initialPreset
                      ? t(`gitc.presets.${gitc.initialPreset}.name`, { defaultValue: gitc.initialPreset })
                      : "—"}
                  </div>
                </div>
                <div className="rounded-lg bg-well/80 p-2.5">
                  <div className="text-[10.5px] font-semibold text-fg-muted">{t("gitc.details.liveState")}</div>
                  <div dir="ltr" className="mt-0.5 text-[11.5px] font-bold text-fg-soft">
                    {liveSummary}
                  </div>
                </div>
              </div>
            )}

            <p className="mt-2.5 text-[11px] font-medium text-fg-muted">{t("gitc.details.presetNeverReapplied")}</p>

            {!changingPreset ? (
              <div className="mt-3">
                <Button variant="ghost" disabled={isBusy} onClick={() => setChangingPreset(true)}>
                  {t("gitc.actions.changePreset")}
                </Button>
              </div>
            ) : (
              <div className="mt-3 space-y-3 rounded-lg border border-accent/30 bg-well/50 p-3">
                {isInstalled && cur.userModified && (
                  <div className="flex items-start gap-2 rounded-lg border border-warn/35 bg-warn/10 p-2.5 text-[11.5px] font-semibold text-warn">
                    <AlertTriangle size={14} className="mt-0.5 shrink-0" />
                    <span>{t("gitc.details.changePresetWarn")}</span>
                  </div>
                )}
                <div className="grid grid-cols-2 gap-1.5">
                  {GITC_PRESETS.map((pid) => (
                    <button
                      key={pid}
                      type="button"
                      onClick={() => setPendingPreset(pid)}
                      className={cn(
                        "flex items-center justify-between rounded-lg border px-2.5 py-2 text-start text-[12px] font-bold",
                        pid === "developer_default" && "col-span-2",
                        pendingPreset === pid
                          ? "border-accent bg-accent/15 text-fg"
                          : "border-line bg-well/80 text-fg-soft hover:text-fg",
                      )}
                    >
                      <span>{t(`gitc.presets.${pid}.name`)}</span>
                      {pendingPreset === pid && <Check size={13} className="text-accent" />}
                    </button>
                  ))}
                </div>
                {pendingPreset === "custom" && (
                  <GitcManualFields value={pendingManual} onChange={setPendingManual} disabled={isBusy} />
                )}
                <div className="flex justify-end gap-2">
                  <Button variant="ghost" onClick={() => setChangingPreset(false)}>
                    {t("common.cancel")}
                  </Button>
                  <Button variant="primary" disabled={isBusy} onClick={() => void handleApplyPresetChange()}>
                    {isInstalled ? t("gitc.actions.confirmPreset") : t("gitc.actions.savePrefs")}
                  </Button>
                </div>
              </div>
            )}
          </section>

          {/* 2. Version & Updates */}
          <section className="rounded-xl border border-line bg-raised/70 p-4">
            <div className="flex items-center justify-between gap-2">
              <h3 className="text-[12.5px] font-bold text-fg">{t("gitc.details.versionSection")}</h3>
              <button
                type="button"
                disabled={checking || isBusy || !hasBackend}
                onClick={() => void handleCheckUpdate()}
                className="inline-flex h-7 items-center gap-1.5 rounded-md bg-well px-2.5 text-[11.5px] font-semibold text-fg-soft transition-colors hover:text-fg disabled:opacity-40"
              >
                <RefreshCw size={12} className={checking ? "animate-spin" : undefined} />
                {t("gitc.actions.checkUpdate")}
              </button>
            </div>

            <div className="mt-2.5 flex flex-wrap items-center gap-x-4 gap-y-1 text-[12px] font-semibold text-fg-soft">
              {gitc.installedVersion && (
                <span dir="ltr">{t("gitc.installedVersion", { version: gitc.installedVersion })}</span>
              )}
              {(gitcUpdate?.latestVersion || gitc.latestVersion) && (
                <span dir="ltr" className="text-fg-muted">
                  {t("gitc.latestVersion", { version: gitcUpdate?.latestVersion ?? gitc.latestVersion })}
                </span>
              )}
              {gitc.backupCount > 0 && (
                <span className="text-ok">
                  {t("gitc.details.backupsProtected", { count: gitc.backupCount })}
                </span>
              )}
            </div>

            {gitc.hasUpdate && isInstalled && (
              <div className="mt-3 space-y-2.5 rounded-lg border border-accent/35 bg-accent/10 p-3">
                <div className="text-[12px] font-bold text-accent">
                  {t("gitc.details.updateAvailable", {
                    latest: gitcUpdate?.latestVersion ?? gitc.latestVersion ?? "",
                  })}
                </div>
                <p className="text-[11.5px] font-medium text-fg-soft">{t("gitc.details.updatePreservesNote")}</p>
                {gitcUpdate?.changelog && (
                  <pre
                    dir="ltr"
                    className="max-h-28 overflow-y-auto whitespace-pre-wrap rounded bg-well/80 p-2 font-sans text-[11px] text-fg-muted"
                  >
                    {gitcUpdate.changelog.slice(0, 600)}
                  </pre>
                )}
                <Button
                  variant="primary"
                  icon={<RefreshCw size={13} />}
                  disabled={isBusy}
                  onClick={() => void handleUpdate()}
                >
                  {t("gitc.actions.update")}
                </Button>
              </div>
            )}
          </section>

          {/* 3. Requirements & Environment */}
          <section className="space-y-2.5 rounded-xl border border-line bg-raised/70 p-4 text-[12px]">
            <h3 className="text-[12.5px] font-bold text-fg">{t("gitc.details.requirementsSection")}</h3>

            <div className="flex items-start justify-between gap-3 border-b border-line/60 pb-2">
              <span className="text-fg-muted">{t("gitc.details.gpu")}</span>
              <div className="text-end">
                <div dir="ltr" className={cn("font-bold", pf.isRtx ? "text-ok" : "text-warn")}>
                  {pf.gpuName ?? t("gitc.details.gpuUnknown")}
                </div>
                {pf.driverVersion && (
                  <div
                    dir="ltr"
                    className={cn(
                      "text-[11px] font-semibold",
                      pf.driverMeetsMin ? "text-fg-muted" : "text-warn",
                    )}
                  >
                    Driver {pf.driverVersion}
                    {!pf.driverMeetsMin ? " (616.56+ recommended)" : ""}
                  </div>
                )}
                {!pf.isRtx && <div className="text-[11px] text-warn">{t("gitc.details.gpuNonRtx")}</div>}
              </div>
            </div>

            <div className="space-y-2 border-b border-line/60 pb-2">
              <div className="flex items-start justify-between gap-3">
                <span className="text-fg-muted">{t("gitc.details.nrDll")}</span>
                <div className="flex flex-col items-end gap-1.5 text-end">
                  <span className={cn("font-bold", pf.nrDllStatus === "present" ? "text-ok" : "text-warn")}>
                    {pf.nrDllStatus === "present"
                      ? t("gitc.details.nrDllPresent")
                      : pf.nrDllStatus === "in_legacy_subfolder"
                        ? t("gitc.details.nrDllInLegacy")
                        : t("gitc.details.nrDllMissing")}
                  </span>
                  <div className="text-[11px] font-medium text-fg-muted">
                    {locale === "ar" ? pf.recommendedNrReasonAr : pf.recommendedNrReasonEn}
                  </div>
                  <div className="flex flex-wrap justify-end gap-1.5">
                    {(pf.nrDllStatus === "in_legacy_subfolder" || pf.rhiCachedNrDll) && (
                      <button
                        type="button"
                        disabled={!hasBackend || isBusy}
                        onClick={() => void handleCopyNr()}
                        className="inline-flex items-center gap-1 rounded-md bg-ok/15 px-2 py-1 text-[11px] font-bold text-ok hover:bg-ok/25 disabled:opacity-45"
                      >
                        <CheckCircle2 size={11} />
                        {t("gitc.actions.copyNrDll")}
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={!hasBackend || isBusy}
                      onClick={() => void handleInstallRecommendedNr()}
                      className="inline-flex items-center gap-1 rounded-md bg-accent/18 px-2.5 py-1 text-[11px] font-bold text-accent hover:bg-accent/28 disabled:opacity-45"
                    >
                      <Sparkles size={11} />
                      {t("gitc.actions.installRecommendedNr")}
                    </button>
                    <button
                      type="button"
                      disabled={!hasBackend || isBusy}
                      onClick={() => void handleToggleNrVersions()}
                      className="inline-flex items-center gap-1 rounded-md bg-well px-2.5 py-1 text-[11px] font-bold text-fg-soft hover:text-fg disabled:opacity-45"
                    >
                      <Download size={11} />
                      {t("gitc.actions.otherVersions")}
                    </button>
                    <button
                      type="button"
                      disabled={!hasBackend || isBusy}
                      onClick={() => void handlePickDll()}
                      className="inline-flex items-center gap-1 rounded-md bg-well px-2.5 py-1 text-[11px] font-bold text-fg-soft hover:text-fg disabled:opacity-45"
                    >
                      <FilePlus2 size={11} />
                      {t("gitc.actions.selectNrDll")}
                    </button>
                  </div>
                </div>
              </div>

              {nrVersionsOpen && (
                <div className="space-y-2 rounded-lg bg-well/80 p-2.5">
                  {loadingVersions ? (
                    <span className="text-[11px] text-fg-muted">{t("gitc.req.loadingVersions")}</span>
                  ) : (
                    nrDllVersions.map((opt) => {
                      const recommended =
                        opt.version.toLowerCase() === pf.recommendedNrVersion.toLowerCase();
                      const rtx50Build = opt.version.toLowerCase() === "310.9.16";
                      return (
                        <div
                          key={opt.version}
                          className={cn(
                            "flex items-center justify-between gap-3 rounded-md border p-2",
                            recommended
                              ? "border-accent/50 bg-accent/10"
                              : "border-line bg-raised/70",
                          )}
                        >
                          <div className="min-w-0 space-y-0.5">
                            <div dir="ltr" className="text-[11px] font-bold text-fg">
                              {t(rtx50Build ? "gitc.req.nrRtx50Title" : "gitc.req.nrCompatTitle")}
                            </div>
                          </div>
                          <button
                            type="button"
                            disabled={isBusy}
                            onClick={() => void handleInstallNrVersion(opt.version, opt.url)}
                            className={cn(
                              "inline-flex shrink-0 items-center gap-1 rounded-md px-2 py-1 text-[10px] font-bold disabled:opacity-45",
                              recommended
                                ? "bg-accent/20 text-accent hover:bg-accent/30"
                                : "bg-well text-fg-soft hover:text-fg",
                            )}
                          >
                            {recommended ? <Sparkles size={10} /> : <Download size={10} />}
                            {t("gitc.actions.installNrDll")}
                          </button>
                        </div>
                      );
                    })
                  )}
                </div>
              )}
            </div>

            <div className="flex items-start justify-between gap-3">
              <span className="text-fg-muted">{t("gitc.details.diskAndWrite")}</span>
              <span className={cn("font-bold", pf.writable && pf.hasEnoughSpace ? "text-ok" : "text-danger")}>
                {pf.writable
                  ? t("gitc.details.writableOk", {
                      space: pf.freeSpaceMb !== null ? formatDiskSpace(pf.freeSpaceMb, locale) : "—",
                    })
                  : t("gitc.details.notWritable")}
              </span>
            </div>
          </section>

          {/* 4. Conflicts & Warnings */}
          {pf.conflicts.length > 0 && (
            <section className="space-y-2 rounded-xl border border-line bg-raised/70 p-4 text-[12px]">
              <h3 className="text-[12.5px] font-bold text-fg">{t("gitc.details.conflictsSection")}</h3>
              {pf.conflicts.map((c, idx) => (
                <div
                  key={idx}
                  className={cn(
                    "rounded-lg border p-2.5 text-[11.5px]",
                    c.severity === "error"
                      ? "border-danger/35 bg-danger/10 text-danger"
                      : c.severity === "warn"
                        ? "border-warn/35 bg-warn/10 text-warn"
                        : "border-line bg-well/70 text-fg-soft",
                  )}
                >
                  <div className="font-bold">{locale === "ar" ? c.messageAr : c.messageEn}</div>
                  <div className="mt-1 text-fg-muted">{locale === "ar" ? c.suggestionAr : c.suggestionEn}</div>
                </div>
              ))}
            </section>
          )}

          {/* 5. Diagnostic Logs */}
          <section className="rounded-xl border border-line bg-raised/70">
            <button
              type="button"
              onClick={() => setLogsOpen((v) => !v)}
              className="flex w-full items-center justify-between px-4 py-3 text-[12.5px] font-bold text-fg"
            >
              <span>{t("gitc.details.logsSection", { count: gitc.logs.length })}</span>
              {logsOpen ? <ChevronUp size={15} /> : <ChevronDown size={15} />}
            </button>
            {logsOpen && (
              <div className="space-y-1.5 border-t border-line/70 px-4 py-3">
                {gitc.logs.length === 0 ? (
                  <div className="text-[11.5px] text-fg-muted">{t("gitc.details.logsEmpty")}</div>
                ) : (
                  [...gitc.logs].reverse().slice(0, 20).map((entry, idx) => (
                    <div key={idx} dir="ltr" className="rounded bg-well/80 px-2.5 py-1.5 text-[11px]">
                      <span
                        className={cn(
                          "me-2 font-bold uppercase",
                          entry.level === "ok"
                            ? "text-ok"
                            : entry.level === "error"
                              ? "text-danger"
                              : entry.level === "warn"
                                ? "text-warn"
                                : "text-fg-muted",
                        )}
                      >
                        [{entry.action}]
                      </span>
                      <span className="text-fg-soft">{entry.message}</span>
                    </div>
                  ))
                )}
              </div>
            )}
          </section>

          {isBusy && progress && progress.modId === "gitc-uplift" && (
            <div>
              <div className="mb-1.5 flex items-center justify-between text-[12px] font-semibold text-fg-soft">
                <span>{t("gitc.updatingProgress")}</span>
                <span dir="ltr">{progress.percent}%</span>
              </div>
              <div className="h-2 overflow-hidden rounded-full bg-well">
                <div
                  className="h-full rounded-full bg-accent transition-all duration-150"
                  style={{ width: `${progress.percent}%` }}
                />
              </div>
            </div>
          )}
        </div>

        {/* Footer actions */}
        {isInstalled && (
          <div className="flex items-center justify-between gap-2 border-t border-line px-6 py-3.5">
            <Button
              variant="ghost"
              icon={<ShieldCheck size={14} />}
              disabled={isBusy || !hasBackend}
              onClick={() => void handleVerify()}
            >
              {t("mods.actions.verify")}
            </Button>
            <Button
              variant="ghost"
              icon={<Trash2 size={14} />}
              disabled={isBusy || !hasBackend}
              onClick={() => void handleUninstall()}
              className="hover:text-danger"
            >
              {t("mods.actions.uninstall")}
            </Button>
          </div>
        )}
      </div>
    </div>
  );
}
