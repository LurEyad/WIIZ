import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  CheckCircle2,
  FolderOpen,
  HardDrive,
  Info,
  Languages,
  RefreshCw,
  ShieldCheck,
} from "lucide-react";
import { Button } from "@/components/ui/Button";
import { Segmented } from "@/components/ui/Segmented";
import { StatusDot } from "@/components/ui/Status";
import { useSettings } from "@/store/settings";
import { useAppStore } from "@/store/app";
import { MODS } from "@/core/catalog";
import { hasBackend } from "@/core/backend";
import { APP_VERSION } from "@/core/app";
import type { Locale } from "@/core/types";
import { cn } from "@/lib/cn";

export function SettingsPage() {
  const { t } = useTranslation();
  const { locale, setLocale } = useSettings();

  const port = useAppStore((s) => s.port);
  const detectedPorts = useAppStore((s) => s.detectedPorts);
  const dataDir = useAppStore((s) => s.dataDir);
  const statuses = useAppStore((s) => s.statuses);
  const allModsVerify = useAppStore((s) => s.allModsVerify);
  const setAllModsVerify = useAppStore((s) => s.setAllModsVerify);
  const appUpdates = useAppStore((s) => s.appUpdates);
  const checkingUpdates = useAppStore((s) => s.checkingUpdates);
  const updatingLauncher = useAppStore((s) => s.updatingLauncher);
  const checkAppUpdates = useAppStore((s) => s.checkAppUpdates);
  const applyLauncherUpdate = useAppStore((s) => s.applyLauncherUpdate);
  const detectPorts = useAppStore((s) => s.detectPorts);
  const pickPortExe = useAppStore((s) => s.pickPortExe);
  const pickPortFolder = useAppStore((s) => s.pickPortFolder);
  const selectPort = useAppStore((s) => s.selectPort);
  const openFolder = useAppStore((s) => s.openFolder);
  const localization = useAppStore((s) => s.localization);
  const gitcUplift = useAppStore((s) => s.gitcUplift);
  const verifyLocalization = useAppStore((s) => s.verifyLocalization);
  const verifyGitcUplift = useAppStore((s) => s.verifyGitcUplift);
  const verifyMod = useAppStore((s) => s.verifyMod);
  const showToast = useAppStore((s) => s.showToast);

  const [scanning, setScanning] = useState(false);
  const [verifying, setVerifying] = useState(false);

  const handleAutoDetect = async () => {
    setScanning(true);
    try {
      const found = await detectPorts();
      const count = useAppStore.getState().detectedPorts.length;
      if (count > 0 && found) {
        showToast("ok", t("settings.toasts.portsFound", { count, label: found.label }));
      } else {
        showToast("danger", t("settings.toasts.noPortFound"));
      }
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setScanning(false);
    }
  };

  const handlePickExe = async () => {
    try {
      const found = await pickPortExe();
      if (found) showToast("ok", t("settings.toasts.portSelected", { label: found.label }));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handlePickFolder = async () => {
    try {
      const found = await pickPortFolder();
      if (found) showToast("ok", t("settings.toasts.portSelected", { label: found.label }));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  /**
   * Verifies EVERY installed mod (Menu, Localization, Frame Generation, Cars,
   * Character Editor, Haraj & IKEA, Rent, Black Market, Phantom, Police, Discord Status)
   * and reports the exact same mod count in both the Settings panel and the toast.
   */
  const handleVerifyAll = async () => {
    if (!port?.valid) return;

    const installedIds = MODS.filter((mod) => {
      if (!mod.bundled) return false;
      const st =
        mod.id === "wiiz-localization"
          ? localization?.status
          : mod.id === "gitc-uplift"
            ? gitcUplift?.status
            : statuses[mod.id]?.status;
      return st === "installed" || st === "update_available" || st === "broken";
    }).map((m) => m.id);

    if (installedIds.length === 0) {
      setAllModsVerify(null);
      showToast("accent", t("settings.toasts.nothingToVerify"));
      return;
    }

    setVerifying(true);
    try {
      let healthy = 0;
      let broken = 0;
      for (const id of installedIds) {
        let intact = false;
        if (id === "wiiz-localization") {
          const res = await verifyLocalization();
          intact = res.intact && res.missing === 0 && res.modified === 0;
        } else if (id === "gitc-uplift") {
          const res = await verifyGitcUplift();
          intact = res.intact && res.missing === 0 && res.modified === 0;
        } else {
          const res = await verifyMod(id);
          intact = res.intact && res.missing === 0 && res.modified === 0;
        }
        if (intact) healthy += 1;
        else broken += 1;
      }

      const summary = { checked: installedIds.length, healthy, broken };
      setAllModsVerify(summary);

      if (broken === 0) {
        showToast("ok", t("settings.verifyAllOk", { healthy, checked: summary.checked }));
      } else {
        showToast("danger", t("settings.verifyAllIssues", { broken, checked: summary.checked }));
      }
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setVerifying(false);
    }
  };

  return (
    <div className="mx-auto max-w-[880px] px-8 py-7">
      <header className="mb-6">
        <h1 className="text-[26px] font-extrabold tracking-[-0.02em] text-fg rtl:tracking-normal">
          {t("settings.title")}
        </h1>
        <p className="mt-1 text-[13px] font-medium text-fg-muted">{t("settings.subtitle")}</p>
      </header>

      <div className="flex flex-col gap-4">
        {/* 1. Port Folder Card */}
        <section className="overflow-hidden rounded-2xl border border-line/80 bg-raised/75 p-5 shadow-[0_8px_28px_rgba(0,0,0,0.22)]">
          <div className="mb-4 flex items-center gap-2.5">
            <div className="grid size-8 place-items-center rounded-xl bg-accent/12 text-accent">
              <HardDrive size={16} strokeWidth={2.2} />
            </div>
            <div>
              <h2 className="text-[14px] font-extrabold text-fg">{t("settings.sections.port")}</h2>
              <p className="text-[11.5px] font-medium text-fg-muted">{t("settings.noPortHint")}</p>
            </div>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line/70 bg-well/80 px-4 py-3">
            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-2">
                <StatusDot tone={port?.valid ? "ok" : "warn"} />
                <span className="text-[13.5px] font-extrabold text-fg">
                  {port ? port.label : t("titlebar.noPort")}
                </span>
              </div>
              {port && (
                <div dir="ltr" className="mt-0.5 truncate text-[12px] font-medium text-fg-muted rtl:text-right">
                  {port.rootPath}
                </div>
              )}
            </div>

            {port?.valid && (
              <Button
                variant="secondary"
                icon={<FolderOpen size={14} strokeWidth={2} />}
                disabled={!hasBackend}
                onClick={() => void openFolder(port.rootPath)}
              >
                {t("settings.openFolder")}
              </Button>
            )}
          </div>

          <div className="mt-3 flex flex-wrap items-center gap-2">
            <Button
              variant="primary"
              icon={<RefreshCw size={14} strokeWidth={2.2} className={cn(scanning && "animate-spin")} />}
              disabled={!hasBackend || scanning}
              onClick={() => void handleAutoDetect()}
            >
              {scanning ? t("settings.scanning") : t("settings.autoDetect")}
            </Button>
            <Button variant="secondary" disabled={!hasBackend} onClick={() => void handlePickExe()}>
              {t("settings.pickExe")}
            </Button>
            <Button variant="secondary" disabled={!hasBackend} onClick={() => void handlePickFolder()}>
              {t("settings.pickFolder")}
            </Button>
          </div>

          {detectedPorts.length > 1 && (
            <div className="mt-4 border-t border-line/70 pt-3.5">
              <div className="mb-2 text-[11.5px] font-bold text-fg-muted">
                {t("settings.detectedPorts", { count: detectedPorts.length })}
              </div>
              <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                {detectedPorts.map((dp) => {
                  const active = port?.modsDir.toLowerCase() === dp.modsDir.toLowerCase();
                  return (
                    <button
                      key={`${dp.kind}-${dp.modsDir}`}
                      type="button"
                      onClick={async () => {
                        await selectPort(dp.rootPath);
                        showToast("ok", t("settings.toasts.portSelected", { label: dp.label }));
                      }}
                      className={cn(
                        "flex items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-start transition-all",
                        active
                          ? "border-accent/55 bg-accent/10 text-fg"
                          : "border-line/70 bg-well/60 text-fg-soft hover:border-fg-faint/60 hover:bg-raised-hover",
                      )}
                    >
                      <div className="min-w-0 flex-1">
                        <div className="flex items-center gap-2">
                          <StatusDot tone={active ? "ok" : "idle"} />
                          <span className="truncate text-[13px] font-extrabold text-fg">{dp.label}</span>
                        </div>
                        <div dir="ltr" className="mt-0.5 truncate text-[11px] font-medium text-fg-muted rtl:text-right">
                          {dp.rootPath}
                        </div>
                      </div>
                      <span
                        className={cn(
                          "shrink-0 rounded-md px-2 py-0.5 text-[11px] font-bold",
                          active ? "bg-accent/20 text-accent" : "text-fg-muted",
                        )}
                      >
                        {active ? t("settings.selected") : t("settings.usePort")}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          )}
        </section>

        {/* 2. Mod Integrity & Language Grid */}
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          {/* Mod Integrity Check */}
          <section className="flex flex-col justify-between rounded-2xl border border-line/80 bg-raised/75 p-5 shadow-[0_8px_28px_rgba(0,0,0,0.22)]">
            <div>
              <div className="mb-3 flex items-center gap-2.5">
                <div className="grid size-8 place-items-center rounded-xl bg-ok/12 text-ok">
                  <ShieldCheck size={16} strokeWidth={2.2} />
                </div>
                <h2 className="text-[14px] font-extrabold text-fg">{t("settings.sections.integrity")}</h2>
              </div>

              <div className="text-[13px] font-bold text-fg">{t("settings.verifyFiles")}</div>
              <p className="mt-1 text-[12px] font-medium leading-relaxed text-fg-muted">
                {t("settings.verifyFilesHint")}
              </p>

              {allModsVerify && (
                <div
                  className={cn(
                    "mt-3 inline-flex items-center gap-2 rounded-xl border px-3 py-1.5 text-[12px] font-bold",
                    allModsVerify.broken === 0
                      ? "border-ok/30 bg-ok/10 text-ok"
                      : "border-danger/35 bg-danger/10 text-danger",
                  )}
                >
                  {allModsVerify.broken === 0 ? <CheckCircle2 size={14} /> : <AlertTriangle size={14} />}
                  <span>
                    {allModsVerify.broken === 0
                      ? t("settings.verifyAllOk", {
                          healthy: allModsVerify.healthy,
                          checked: allModsVerify.checked,
                        })
                      : t("settings.verifyAllIssues", {
                          broken: allModsVerify.broken,
                          checked: allModsVerify.checked,
                        })}
                  </span>
                </div>
              )}
            </div>

            <div className="mt-4">
              <Button
                variant="secondary"
                icon={<ShieldCheck size={14} strokeWidth={2.2} />}
                disabled={!hasBackend || !port?.valid || verifying}
                onClick={() => void handleVerifyAll()}
              >
                {verifying ? t("settings.verifying") : t("settings.verifyNow")}
              </Button>
            </div>
          </section>

          {/* Language & About */}
          <section className="flex flex-col justify-between rounded-2xl border border-line/80 bg-raised/75 p-5 shadow-[0_8px_28px_rgba(0,0,0,0.22)]">
            <div>
              <div className="mb-3 flex items-center gap-2.5">
                <div className="grid size-8 place-items-center rounded-xl bg-sky/12 text-sky">
                  <Languages size={16} strokeWidth={2.2} />
                </div>
                <h2 className="text-[14px] font-extrabold text-fg">{t("settings.language")}</h2>
              </div>

              <p className="mb-3 text-[12px] font-medium text-fg-muted">{t("settings.languageHint")}</p>
              <Segmented<Locale>
                ariaLabel={t("settings.language")}
                value={locale}
                onChange={(l) => setLocale(l)}
                options={[
                  { value: "ar", label: t("settings.languages.ar") },
                  { value: "en", label: t("settings.languages.en") },
                ]}
              />
            </div>

            <div className="mt-5 flex flex-wrap items-center justify-between gap-2 border-t border-line/70 pt-3.5">
              <div className="flex min-w-0 items-center gap-2">
                <Info size={14} className="shrink-0 text-fg-muted" />
                <span className="text-[12px] font-bold text-fg">Wiiz</span>
                <span dir="ltr" className="rounded bg-well px-1.5 py-0.5 text-[11px] font-bold text-fg-muted">
                  v{APP_VERSION}
                </span>
              </div>
              <div className="flex items-center gap-1.5">
                {appUpdates?.hasLauncherUpdate ? (
                  <Button
                    variant="primary"
                    icon={<RefreshCw size={13} strokeWidth={2.2} className={cn(updatingLauncher && "animate-spin")} />}
                    disabled={!hasBackend || updatingLauncher}
                    onClick={() => void applyLauncherUpdate().catch((e) => showToast("danger", String(e)))}
                    className="h-[32px] min-w-0 px-3 text-[12px]"
                  >
                    {locale === "ar" ? "تحديث الآن" : "Update now"}
                  </Button>
                ) : (
                  <Button
                    variant="ghost"
                    icon={<RefreshCw size={13} strokeWidth={2} className={cn(checkingUpdates && "animate-spin")} />}
                    disabled={!hasBackend || checkingUpdates}
                    onClick={() => void checkAppUpdates(false)}
                    className="h-[32px] px-2.5 text-[12px]"
                  >
                    {locale === "ar" ? "فحص التحديثات" : "Check updates"}
                  </Button>
                )}
                <Button
                  variant="ghost"
                  icon={<FolderOpen size={13} strokeWidth={2} />}
                  disabled={!hasBackend}
                  onClick={() => void openFolder(dataDir)}
                  className="h-[32px] px-2.5 text-[12px]"
                >
                  {t("settings.dataFolder")}
                </Button>
              </div>
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}
