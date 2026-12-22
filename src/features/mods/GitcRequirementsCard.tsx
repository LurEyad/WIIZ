import { useState } from "react";
import { useTranslation } from "react-i18next";
import { AlertTriangle, CheckCircle2, ChevronDown, Copy, Download, FilePlus2, Sparkles, XCircle } from "lucide-react";
import { StatusDot, type Tone } from "@/components/ui/Status";
import { hasBackend } from "@/core/backend";
import { useAppStore } from "@/store/app";
import { useSettings } from "@/store/settings";
import { cn } from "@/lib/cn";

/**
 * Clean, smart Requirements card for DLSS 5 + Frame Gen.
 * Auto-detects GPU model (RTX 50 vs RTX 20/30/40) and NVIDIA driver version,
 * and offers a 1-click "Install Recommended" button for nvngx_dlssnr.dll.
 */
export function GitcRequirementsCard() {
  const { t } = useTranslation();
  const locale = useSettings((s) => s.locale);

  const gitc = useAppStore((s) => s.gitcUplift);
  const nrDllVersions = useAppStore((s) => s.nrDllVersions);
  const busyModId = useAppStore((s) => s.busyModId);
  const loadNrDllVersions = useAppStore((s) => s.loadNrDllVersions);
  const installNrDllVersion = useAppStore((s) => s.installNrDllVersion);
  const installRecommendedNrDll = useAppStore((s) => s.installRecommendedNrDll);
  const copyExistingNrDllToUplift = useAppStore((s) => s.copyExistingNrDllToUplift);
  const pickNrDll = useAppStore((s) => s.pickNrDll);
  const showToast = useAppStore((s) => s.showToast);

  const [nrPickerOpen, setNrPickerOpen] = useState(false);
  const [loadingVersions, setLoadingVersions] = useState(false);
  const [actionBusy, setActionBusy] = useState(false);

  if (!gitc) return null;

  const pf = gitc.preflight;
  const disabled = !hasBackend || busyModId === "gitc-uplift" || actionBusy;

  const nrOk = pf.nrDllStatus === "present";
  const nrInLegacy = pf.nrDllStatus === "in_legacy_subfolder";
  const wrongGenConflict = pf.conflicts.find((c) => c.kind === "wrong_nr_dll_gen");

  const shortGpu = pf.gpuName
    ? pf.gpuName.replace(/^NVIDIA\s+GeForce\s+/i, "").trim()
    : null;

  const handleInstallRecommended = async () => {
    setActionBusy(true);
    try {
      await installRecommendedNrDll();
      setNrPickerOpen(false);
      showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setActionBusy(false);
    }
  };

  const handleOpenNrPicker = async () => {
    const next = !nrPickerOpen;
    setNrPickerOpen(next);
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
    setActionBusy(true);
    try {
      await installNrDllVersion(version, url);
      setNrPickerOpen(false);
      showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setActionBusy(false);
    }
  };

  const handleCopyExistingNr = async () => {
    setActionBusy(true);
    try {
      await copyExistingNrDllToUplift();
      setNrPickerOpen(false);
      showToast("ok", t("gitc.toasts.nrDllImported"));
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setActionBusy(false);
    }
  };

  const handlePickLocalNr = async () => {
    setActionBusy(true);
    try {
      const rep = await pickNrDll();
      if (rep) {
        setNrPickerOpen(false);
        showToast("ok", t("gitc.toasts.nrDllImported"));
      }
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setActionBusy(false);
    }
  };

  const gpuDisplay = pf.isRtx
    ? shortGpu
      ? pf.driverVersion
        ? `${shortGpu} · ${pf.driverVersion}`
        : shortGpu
      : t("gitc.req.compatible")
    : t("gitc.req.incompatible");

  const rows: Array<{
    key: string;
    label: string;
    value: string;
    ltrValue?: boolean;
    fullWidth?: boolean;
    tone: Tone;
    action?: React.ReactNode;
  }> = [
    {
      key: "gpu",
      label: t("gitc.req.gpu"),
      value: gpuDisplay,
      ltrValue: Boolean(pf.isRtx && shortGpu),
      tone: pf.isRtx ? (pf.driverMeetsMin ? "ok" : "accent") : "danger",
    },
    {
      key: "storage",
      label: t("gitc.req.storage"),
      value: pf.hasEnoughSpace && pf.writable ? t("gitc.req.sufficient") : t("gitc.req.insufficient"),
      tone: pf.hasEnoughSpace && pf.writable ? "ok" : "danger",
    },
    {
      key: "nr",
      label: t("gitc.req.nrFile"),
      value: wrongGenConflict
        ? t("gitc.req.needsFix")
        : nrOk
          ? t("gitc.req.present")
          : nrInLegacy
            ? t("gitc.req.readyToMove")
            : t("gitc.req.needsInstall"),
      fullWidth: true,
      tone: wrongGenConflict ? "danger" : nrOk ? "ok" : "accent",
      action:
        !nrOk || wrongGenConflict ? (
          <div className="flex shrink-0 items-center gap-1.5">
            {nrInLegacy && !wrongGenConflict ? (
              <button
                type="button"
                disabled={disabled}
                onClick={() => void handleCopyExistingNr()}
                className="inline-flex h-6 shrink-0 items-center gap-1 whitespace-nowrap rounded-md bg-accent/18 px-2.5 text-[11px] font-bold text-accent transition-colors hover:bg-accent/28 disabled:opacity-45"
              >
                <Copy size={11} />
                {actionBusy ? t("gitc.req.installingNr") : t("gitc.actions.copyNrDll")}
              </button>
            ) : (
              <>
                <button
                  type="button"
                  disabled={disabled}
                  onClick={() => void handleInstallRecommended()}
                  className="inline-flex h-6 shrink-0 items-center gap-1 whitespace-nowrap rounded-md bg-accent/20 px-2.5 text-[11px] font-bold text-accent transition-colors hover:bg-accent/30 disabled:opacity-45"
                >
                  <Sparkles size={11} />
                  {actionBusy ? t("gitc.req.installingNr") : t("gitc.actions.installRecommendedNr")}
                </button>
                <button
                  type="button"
                  disabled={disabled}
                  onClick={() => void handleOpenNrPicker()}
                  aria-label={t("gitc.actions.otherVersions")}
                  title={t("gitc.actions.otherVersions")}
                  className="inline-flex h-6 shrink-0 items-center rounded-md border border-line bg-raised px-1.5 text-[11px] font-bold text-fg-muted transition-colors hover:text-fg disabled:opacity-45"
                >
                  <ChevronDown size={12} />
                </button>
              </>
            )}
          </div>
        ) : undefined,
    },
  ];

  return (
    <div className="mt-2.5 rounded-xl border border-line/85 bg-[#0c0c12]/88 px-3.5 py-2 backdrop-blur-sm">
      <div className="grid grid-cols-1 gap-x-6 gap-y-1.5 sm:grid-cols-2">
        {rows.map((row) => (
          <div
            key={row.key}
            className={cn(
              "flex items-center justify-between gap-3 text-[11.5px]",
              row.fullWidth && "border-t border-line/60 pt-1.5 sm:col-span-2",
            )}
          >
            <span className="shrink-0 whitespace-nowrap font-semibold text-fg-muted">{row.label}</span>
            <div className="flex min-w-0 items-center gap-2.5">
              <span className="inline-flex shrink-0 items-center gap-1.5 whitespace-nowrap font-bold">
                <StatusDot tone={row.tone} />
                <span
                  dir={row.ltrValue ? "ltr" : undefined}
                  className={cn(
                    row.tone === "ok"
                      ? "text-ok"
                      : row.tone === "danger"
                        ? "text-danger"
                        : "text-warn",
                  )}
                >
                  {row.value}
                </span>
              </span>
              {row.action}
            </div>
          </div>
        ))}
      </div>

      {/* Outdated NVIDIA driver warning (< 616.56) */}
      {pf.isRtx && !pf.driverMeetsMin && pf.driverVersion && (
        <div className="mt-2 flex items-center gap-2 rounded-lg border border-warn/35 bg-warn/10 px-3 py-1.5 text-[11px] font-semibold text-warn">
          <AlertTriangle size={13} className="shrink-0" />
          <span>{t("gitc.req.driverOutdated", { version: pf.driverVersion })}</span>
        </div>
      )}

      {wrongGenConflict && (
        <div className="mt-2 flex items-center gap-2 rounded-lg border border-danger/35 bg-danger/10 px-3 py-1.5 text-[11px] font-semibold text-danger">
          <AlertTriangle size={13} className="shrink-0" />
          <span>{locale === "ar" ? wrongGenConflict.messageAr : wrongGenConflict.messageEn}</span>
        </div>
      )}

      {/* Optional manual version selector */}
      {nrPickerOpen && (!nrOk || Boolean(wrongGenConflict)) && (
        <div className="mt-2.5 space-y-2 border-t border-line/70 pt-2.5 text-[11.5px]">
          <div className="flex items-center justify-between gap-2">
            <span className="font-semibold text-fg-soft">
              {locale === "ar" ? pf.recommendedNrReasonAr : pf.recommendedNrReasonEn}
            </span>
            <button
              type="button"
              onClick={() => setNrPickerOpen(false)}
              className="inline-flex shrink-0 items-center gap-1 rounded-md px-2 py-0.5 text-[11px] font-semibold text-fg-muted hover:text-fg"
            >
              <XCircle size={12} />
              {t("common.close")}
            </button>
          </div>

          <div className="flex flex-wrap gap-1.5">
            {pf.rhiCachedNrDll && (
              <button
                type="button"
                disabled={disabled}
                onClick={() => void handleCopyExistingNr()}
                className="inline-flex items-center gap-1.5 rounded-md border border-ok/30 bg-ok/10 px-2.5 py-1 text-[11px] font-bold text-ok hover:bg-ok/20 disabled:opacity-45"
              >
                <CheckCircle2 size={12} />
                RHI Local Cache
              </button>
            )}

            {loadingVersions ? (
              <span className="text-fg-muted">{t("gitc.req.loadingVersions")}</span>
            ) : (
              nrDllVersions.map((opt) => {
                const recommended =
                  opt.version.toLowerCase() === pf.recommendedNrVersion.toLowerCase();
                const rtx50Build = opt.version.toLowerCase() === "310.9.16";
                return (
                  <div
                    key={opt.version}
                    className={cn(
                      "flex w-full items-center justify-between gap-3 rounded-md border p-2",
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
                      disabled={disabled}
                      onClick={() => void handleInstallNrVersion(opt.version, opt.url)}
                      className={cn(
                        "inline-flex shrink-0 items-center gap-1.5 rounded-md px-2.5 py-1 text-[10px] font-bold transition-colors disabled:opacity-45",
                        recommended
                          ? "bg-accent/20 text-accent hover:bg-accent/30"
                          : "bg-well text-fg-soft hover:text-fg",
                      )}
                    >
                      {recommended ? <Sparkles size={11} /> : <Download size={11} />}
                      {t("gitc.actions.installNrDll")}
                    </button>
                  </div>
                );
              })
            )}

            <button
              type="button"
              disabled={disabled}
              onClick={() => void handlePickLocalNr()}
              className="inline-flex items-center gap-1.5 rounded-md border border-line bg-raised px-2.5 py-1 text-[11px] font-bold text-fg-soft transition-colors hover:border-fg-faint hover:text-fg disabled:opacity-45"
            >
              <FilePlus2 size={11} />
              {t("gitc.actions.selectNrDll")}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
