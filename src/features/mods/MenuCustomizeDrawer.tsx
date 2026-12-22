import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Download, Save, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { Segmented } from "@/components/ui/Segmented";
import { SettingRow } from "@/components/ui/Layout";
import { Toggle } from "@/components/ui/Toggle";
import { backend, hasBackend } from "@/core/backend";
import { MODS } from "@/core/catalog";
import { useLocalized } from "@/i18n/useLocalized";
import { useAppStore } from "@/store/app";
import type { MenuConfig } from "@/core/types";
import { cn } from "@/lib/cn";

const DEFAULT_CONFIG: MenuConfig = {
  language: "ar-SA",
  menuKey: "F4",
  menuX: 0.03,
  menuWidth: 0.25,
  showLogo: false,
  showHints: false,
  styledHeadings: true,
};

const HOTKEYS = ["F4", "F1", "F2", "F3", "F5", "F11", "F12", "Home", "End"];

type MenuLang = "ar-SA" | "en-US";
type Position = "left" | "right";

function normalizeLang(lang: string): MenuLang {
  return lang.toLowerCase().startsWith("en") ? "en-US" : "ar-SA";
}

function normalizeKey(key: string): string {
  if (!key || key.toLowerCase() === "auto") return "F4";
  const found = HOTKEYS.find((k) => k.toLowerCase() === key.toLowerCase());
  return found ?? "F4";
}

export function MenuCustomizeDrawer({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useTranslation();
  const l = useLocalized();
  const port = useAppStore((s) => s.port);
  const status = useAppStore((s) => s.statuses["wiiz-menu"]?.status ?? "not_installed");
  const busyModId = useAppStore((s) => s.busyModId);
  const installMod = useAppStore((s) => s.installMod);
  const showToast = useAppStore((s) => s.showToast);
  const [cfg, setCfg] = useState<MenuConfig>(DEFAULT_CONFIG);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);

  const isInstalled = status === "installed";
  const isBusy = saving || busyModId === "wiiz-menu";
  const menuMod = MODS.find((m) => m.id === "wiiz-menu");

  useEffect(() => {
    if (!open || !hasBackend) return;
    setLoading(true);
    void backend
      .getMenuConfig()
      .then((loaded) =>
        setCfg({
          ...loaded,
          language: normalizeLang(loaded.language),
          menuKey: normalizeKey(loaded.menuKey),
        }),
      )
      .catch((e) => showToast("danger", String(e)))
      .finally(() => setLoading(false));
  }, [open, showToast]);

  if (!open) return null;

  const activeLang: MenuLang = normalizeLang(cfg.language);
  const activeKey = normalizeKey(cfg.menuKey);
  const position: Position = cfg.menuX >= 0.5 ? "right" : "left";

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await backend.saveMenuConfig({ ...cfg, language: activeLang, menuKey: activeKey });
      showToast("ok", t("customize.saved"));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveAndInstall = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await backend.saveMenuConfig({ ...cfg, language: activeLang, menuKey: activeKey });
      await installMod("wiiz-menu");
      showToast("ok", t("mods.toasts.installed", { name: menuMod ? l(menuMod.name) : "Menu" }));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/55 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[460px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">{t("customize.title")}</h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">{t("customize.subtitle")}</p>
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

        {/* Body — strictly 4 focused options */}
        <div className="scroll-area flex-1 px-6 py-3">
          {loading ? (
            <p className="py-8 text-center text-[13px] font-semibold text-fg-muted">{t("common.loading")}</p>
          ) : (
            <>
              {/* 1. Language (Arabic / English, default Arabic) */}
              <SettingRow
                label={t("customize.menuLanguage")}
                description={t("customize.menuLanguageHint")}
                control={
                  <Segmented<MenuLang>
                    ariaLabel={t("customize.menuLanguage")}
                    value={activeLang}
                    onChange={(lang) => setCfg({ ...cfg, language: lang })}
                    options={[
                      { value: "ar-SA", label: t("customize.languages.ar-SA") },
                      { value: "en-US", label: t("customize.languages.en-US") },
                    ]}
                  />
                }
              />

              {/* 2. Open Key (default F4) */}
              <SettingRow
                label={t("customize.openKey")}
                description={t("customize.openKeyHint")}
                below={
                  <div dir="ltr" className="flex flex-wrap gap-1 rounded-lg bg-well p-1.5">
                    {HOTKEYS.map((key) => {
                      const active = activeKey.toLowerCase() === key.toLowerCase();
                      return (
                        <button
                          key={key}
                          type="button"
                          onClick={() => setCfg({ ...cfg, menuKey: key })}
                          className={cn(
                            "h-7 rounded-md px-2.5 text-[12px] font-semibold transition-colors",
                            active
                              ? "bg-accent text-accent-ink"
                              : "text-fg-soft hover:bg-raised hover:text-fg",
                          )}
                        >
                          {key}
                        </button>
                      );
                    })}
                  </div>
                }
              />

              {/* 3. Position (Left / Right, default Left) */}
              <SettingRow
                label={t("customize.position")}
                description={t("customize.positionHint")}
                control={
                  <Segmented<Position>
                    ariaLabel={t("customize.position")}
                    value={position}
                    onChange={(p) => setCfg({ ...cfg, menuX: p === "right" ? 0.72 : 0.03 })}
                    options={[
                      { value: "left", label: t("customize.positions.left") },
                      { value: "right", label: t("customize.positions.right") },
                    ]}
                  />
                }
              />

              {/* 4. Show bottom control hints (default OFF / hidden) */}
              <SettingRow
                label={t("customize.showHints")}
                description={t("customize.showHintsHint")}
                control={
                  <Toggle
                    checked={cfg.showHints}
                    onChange={(v) => setCfg({ ...cfg, showHints: v })}
                    label={t("customize.showHints")}
                  />
                }
              />
            </>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-end gap-2 border-t border-line px-6 py-3.5">
          <Button variant="ghost" onClick={onClose} disabled={isBusy}>
            {t("common.cancel")}
          </Button>
          {isInstalled ? (
            <Button
              variant="primary"
              icon={<Save size={14} strokeWidth={2.2} />}
              onClick={() => void handleSave()}
              disabled={isBusy || loading}
            >
              {saving ? t("customize.saving") : t("customize.save")}
            </Button>
          ) : (
            <>
              <Button
                variant="ghost"
                icon={<Save size={14} strokeWidth={2} />}
                onClick={() => void handleSave()}
                disabled={isBusy || loading}
              >
                {t("customize.save")}
              </Button>
              <Button
                variant="primary"
                icon={<Download size={14} strokeWidth={2.2} />}
                onClick={() => void handleSaveAndInstall()}
                disabled={isBusy || loading || !hasBackend || !port?.valid}
              >
                {isBusy ? t("mods.status.installing") : t("mods.actions.install")}
              </Button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
