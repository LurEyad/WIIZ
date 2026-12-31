import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowUpCircle, Check, ChevronDown, Copy, Languages, Minus, SlidersHorizontal, Square, X } from "lucide-react";
import { Logo } from "@/components/Logo";
import { StatusDot } from "@/components/ui/Status";
import { NAV_ITEMS } from "@/app/navigation";
import { useAppStore } from "@/store/app";
import { useNavigation } from "@/store/navigation";
import { useSettings } from "@/store/settings";
import { cn } from "@/lib/cn";

const inTauri = isTauri();

/**
 * Unified sleek 52px studio header bar:
 * - Left (LTR) / Start: Wiiz brand logo + compact Mods / Settings segmented tabs
 * - Center: Interactive port switcher pill
 * - Right: Language toggle + crisp frameless window controls
 */
export function TitleBar() {
  const { t } = useTranslation();
  const [maximized, setMaximized] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  const port = useAppStore((s) => s.port);
  const detectedPorts = useAppStore((s) => s.detectedPorts);
  const appUpdates = useAppStore((s) => s.appUpdates);
  const updatingLauncher = useAppStore((s) => s.updatingLauncher);
  const selectPort = useAppStore((s) => s.selectPort);
  const applyLauncherUpdate = useAppStore((s) => s.applyLauncherUpdate);
  const showToast = useAppStore((s) => s.showToast);
  const { page, go } = useNavigation();
  const { locale, toggleLocale } = useSettings();

  useEffect(() => {
    if (!inTauri) return;
    const win = getCurrentWindow();
    void win.isMaximized().then(setMaximized);
    const unlisten = win.onResized(() => void win.isMaximized().then(setMaximized));
    return () => void unlisten.then((fn) => fn());
  }, []);

  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuOpen(false);
      }
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [menuOpen]);

  const run = (action: "minimize" | "toggleMaximize" | "close") => {
    if (inTauri) void getCurrentWindow()[action]();
  };

  const handleSelectPort = async (rootPath: string, label: string) => {
    setMenuOpen(false);
    try {
      await selectPort(rootPath);
      showToast("ok", t("settings.toasts.portSelected", { label }));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  return (
    <header
      data-tauri-drag-region
      dir="ltr"
      className="relative z-40 flex h-[56px] shrink-0 items-center justify-between overflow-visible bg-[#0a0c12] ps-5"
    >
      {/* Signature GTA VI obsidian artwork banner (no baked text — existing Logo icon sits cleanly on top) */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 overflow-hidden"
      >
        <img
          src="/launcher-header.webp"
          alt=""
          draggable={false}
          className="h-full w-full select-none object-cover object-center opacity-95"
        />
        <div className="absolute inset-x-0 bottom-0 h-px bg-gradient-to-r from-white/10 via-white/20 to-white/10" />
      </div>

      {/* Left: Brand Lockup + Clean Pill Navigation */}
      <div className="relative z-10 flex items-center gap-5">
        <Logo className="scale-[0.94] origin-left drop-shadow-[0_2px_10px_rgba(0,0,0,0.85)]" />

        <nav
          dir={locale === "ar" ? "rtl" : "ltr"}
          aria-label={t("nav.label")}
          className="flex items-center gap-1 rounded-xl border border-white/10 bg-[#0b0d14]/80 p-1 backdrop-blur-md"
        >
          {NAV_ITEMS.map(({ id, icon: Icon, label }) => {
            const active = page === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => go(id)}
                aria-current={active ? "page" : undefined}
                className={cn(
                  "flex h-[30px] items-center gap-2 rounded-lg px-3.5 text-[12.5px] transition-all duration-150",
                  active
                    ? "bg-raised font-extrabold text-fg shadow-[inset_0_1px_0_rgba(255,255,255,0.08)]"
                    : "font-semibold text-fg-muted hover:text-fg",
                )}
              >
                <Icon
                  size={14}
                  strokeWidth={active ? 2.3 : 2}
                  className={cn(active ? "text-accent" : "text-fg-muted")}
                />
                <span>{t(label)}</span>
              </button>
            );
          })}
        </nav>
      </div>

      {/* Center: Interactive Port Switcher Pill */}
      <div ref={menuRef} className="absolute left-1/2 top-1/2 z-20 -translate-x-1/2 -translate-y-1/2">
        <button
          type="button"
          onClick={() => (detectedPorts.length > 0 ? setMenuOpen((o) => !o) : go("settings"))}
          title={t("titlebar.changePort")}
          className="flex h-[32px] max-w-[380px] items-center gap-2.5 rounded-full border border-white/12 bg-[#0d1018]/85 px-3.5 text-[12px] font-semibold text-fg-soft shadow-[0_2px_12px_rgba(0,0,0,0.45)] backdrop-blur-md transition-all hover:border-white/20 hover:bg-raised-hover hover:text-fg"
        >
          <StatusDot tone={port?.valid ? "ok" : "warn"} />
          {port ? (
            <>
              <span className="font-extrabold text-fg">{port.label}</span>
              <span className="truncate text-[11.5px] text-fg-muted">{port.rootPath}</span>
            </>
          ) : (
            <span className="truncate text-fg-soft">{t("titlebar.noPort")}</span>
          )}
          <ChevronDown
            size={13}
            strokeWidth={2.2}
            className={cn("shrink-0 text-fg-muted transition-transform", menuOpen && "rotate-180")}
          />
        </button>

        {menuOpen && (
          <div className="absolute left-1/2 top-[40px] w-[360px] -translate-x-1/2 overflow-hidden rounded-2xl border border-line bg-raised p-1.5 shadow-[0_18px_42px_rgba(0,0,0,0.65)]">
            <div className="px-3 pb-1.5 pt-1.5 text-[10.5px] font-bold uppercase tracking-[0.12em] text-fg-muted">
              {t("titlebar.detectedPorts")}
            </div>
            <div className="flex max-h-[220px] flex-col gap-0.5 overflow-y-auto">
              {detectedPorts.map((dp) => {
                const isSelected = port?.modsDir.toLowerCase() === dp.modsDir.toLowerCase();
                return (
                  <button
                    key={`${dp.kind}-${dp.modsDir}`}
                    type="button"
                    onClick={() => void handleSelectPort(dp.rootPath, dp.label)}
                    className={cn(
                      "flex items-center gap-2.5 rounded-xl px-3 py-2 text-left transition-colors",
                      isSelected ? "bg-well text-fg" : "text-fg-soft hover:bg-raised-hover hover:text-fg",
                    )}
                  >
                    <StatusDot tone={isSelected ? "ok" : "idle"} />
                    <div className="min-w-0 flex-1">
                      <div className="text-[12.5px] font-bold text-fg">{dp.label}</div>
                      <div className="truncate text-[11px] font-medium text-fg-muted">{dp.rootPath}</div>
                    </div>
                    {isSelected && <Check size={14} strokeWidth={2.5} className="shrink-0 text-accent" />}
                  </button>
                );
              })}
            </div>
            <div className="mt-1 border-t border-line/80 pt-1">
              <button
                type="button"
                onClick={() => {
                  setMenuOpen(false);
                  go("settings");
                }}
                className="flex w-full items-center gap-2 rounded-xl px-3 py-2 text-[12px] font-semibold text-fg-soft transition-colors hover:bg-raised-hover hover:text-fg"
              >
                <SlidersHorizontal size={13} />
                {t("titlebar.manageInSettings")}
              </button>
            </div>
          </div>
        )}
      </div>

      {/* Right: Launcher Auto-Update Pill + Language Switch + Window Controls */}
      <div className="relative z-10 flex h-full items-center">
        {appUpdates?.hasLauncherUpdate && appUpdates.launcherLatestVersion && (
          <button
            type="button"
            disabled={updatingLauncher}
            onClick={() =>
              void applyLauncherUpdate().catch((e) => showToast("danger", String(e)))
            }
            className="me-2.5 flex h-[30px] items-center gap-1.5 rounded-full bg-gradient-to-r from-[#ff5e7a] via-[#f4723c] to-[#f79642] px-3 text-[11.5px] font-extrabold text-accent-ink shadow-[0_4px_14px_rgba(244,114,60,0.35)] transition-all hover:brightness-110 active:scale-95 disabled:opacity-60"
          >
            <ArrowUpCircle size={14} strokeWidth={2.4} />
            <span>
              {updatingLauncher
                ? locale === "ar"
                  ? "جارٍ التحديث…"
                  : "Updating…"
                : locale === "ar"
                  ? `تحديث اللانشر v${appUpdates.launcherLatestVersion}`
                  : `Update Wiiz v${appUpdates.launcherLatestVersion}`}
            </span>
          </button>
        )}

        <button
          type="button"
          onClick={toggleLocale}
          title={`${t("sidebar.language.title")} — ${t("sidebar.language.subtitle")}`}
          aria-label={t("sidebar.language.subtitle")}
          className="me-3 flex h-[30px] items-center gap-1.5 rounded-lg border border-white/12 bg-[#0d1018]/80 px-2.5 text-[11.5px] font-bold text-fg-soft backdrop-blur-md transition-all hover:border-accent/45 hover:bg-raised-hover hover:text-fg active:scale-95"
        >
          <Languages size={14} strokeWidth={2} className="text-accent" />
          <span>{locale === "ar" ? "EN" : "AR"}</span>
        </button>

        <div className="flex h-full items-stretch">
          <CaptionButton label={t("window.minimize")} onClick={() => run("minimize")}>
            <Minus size={15} strokeWidth={1.6} />
          </CaptionButton>
          <CaptionButton
            label={t(maximized ? "window.restore" : "window.maximize")}
            onClick={() => run("toggleMaximize")}
          >
            {maximized ? (
              <Copy size={12} strokeWidth={1.6} className="-scale-x-100" />
            ) : (
              <Square size={11.5} strokeWidth={1.6} />
            )}
          </CaptionButton>
          <CaptionButton label={t("window.close")} onClick={() => run("close")} danger>
            <X size={16} strokeWidth={1.6} />
          </CaptionButton>
        </div>
      </div>
    </header>
  );
}

function CaptionButton({
  label,
  danger,
  onClick,
  children,
}: {
  label: string;
  danger?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={cn(
        "grid w-[46px] place-items-center text-caption transition-colors duration-100",
        danger ? "hover:bg-[#c42b1c] hover:text-white" : "hover:bg-white/[0.06] hover:text-fg",
      )}
    >
      {children}
    </button>
  );
}
