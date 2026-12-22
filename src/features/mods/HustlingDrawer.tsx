import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { AlertTriangle, ChevronDown, Download, Gamepad2, Info, Keyboard, Save, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import {
  PsDpadIcon,
  PsFaceIcon,
  PsShoulderIcon,
  PsTriggerIcon,
} from "@/components/ui/GamepadIcons";
import { Segmented } from "@/components/ui/Segmented";
import { SettingRow } from "@/components/ui/Layout";
import { Toggle } from "@/components/ui/Toggle";
import { hasBackend } from "@/core/backend";
import { MODS } from "@/core/catalog";
import { useLocalized } from "@/i18n/useLocalized";
import { useSettings } from "@/store/settings";
import { useAppStore } from "@/store/app";
import type { HustlingConfig } from "@/core/types";
import { cn } from "@/lib/cn";

const DEFAULT_CFG: HustlingConfig = {
  language: "ar",
  keyMenu: "O",
  keyUse: "U",
  keyYes: "Y",
  keyNo: "N",
  keyLater: "H",
  keyAdmin: "F3",
  adminEnabled: false,
  wallpaperEnabled: true,
  showBag: true,
};

const LETTER_KEYS = ["O", "P", "U", "Y", "N", "H", "B", "G", "J", "K", "L", "M", "T", "V", "X", "Z"];
const ADMIN_KEYS = ["F3", "F5", "F6", "F7", "F8", "F11", "F12", "Home", "End"];

type KeyField = "keyMenu" | "keyUse" | "keyYes" | "keyNo" | "keyAdmin";

function ClickToPickKeyRow({
  label,
  value,
  options,
  reservedKey,
  expanded,
  onToggle,
  onChange,
}: {
  label: string;
  value: string;
  options: string[];
  reservedKey?: string;
  expanded: boolean;
  onToggle: () => void;
  onChange: (k: string) => void;
}) {
  const clashes =
    (reservedKey && reservedKey.toUpperCase() === value.toUpperCase()) ||
    value.toUpperCase() === "INSERT";

  return (
    <div className="rounded-lg border border-line/70 bg-well/45 px-3 py-2">
      <div className="flex items-center justify-between gap-3">
        <span className="text-[12.5px] font-semibold text-fg">{label}</span>
        <button
          type="button"
          onClick={onToggle}
          dir="ltr"
          className={cn(
            "inline-flex h-7 min-w-[44px] items-center justify-center gap-1 rounded-md border px-2.5 font-mono text-[12px] font-extrabold transition-colors",
            clashes
              ? "border-danger bg-danger/15 text-danger"
              : expanded
                ? "border-accent bg-accent/20 text-accent"
                : "border-fg-faint/60 bg-elevated text-fg hover:border-accent/80 hover:text-accent",
          )}
        >
          <span>{value}</span>
          <ChevronDown
            size={12}
            className={cn("transition-transform duration-150", expanded && "rotate-180")}
          />
        </button>
      </div>

      {expanded && (
        <div className="mt-2.5 flex flex-wrap gap-1.5 border-t border-line/60 pt-2.5" dir="ltr">
          {options.map((k) => {
            const selected = value.toUpperCase() === k.toUpperCase();
            const optClashes =
              (reservedKey && reservedKey.toUpperCase() === k.toUpperCase()) ||
              k.toUpperCase() === "INSERT";
            return (
              <button
                key={k}
                type="button"
                onClick={() => {
                  onChange(k);
                  onToggle();
                }}
                className={cn(
                  "min-w-[34px] rounded-md border px-2 py-1 font-mono text-[11.5px] font-bold transition-colors",
                  selected
                    ? optClashes
                      ? "border-danger bg-danger/20 text-danger"
                      : "border-accent bg-accent/20 text-accent"
                    : optClashes
                      ? "border-line/70 bg-elevated/35 text-fg-faint hover:border-danger/60"
                      : "border-line bg-elevated/80 text-fg-muted hover:border-fg-faint hover:text-fg",
                )}
              >
                {k}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

export function HustlingDrawer({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useTranslation();
  const l = useLocalized();
  const locale = useSettings((s) => s.locale);
  const port = useAppStore((s) => s.port);
  const hustling = useAppStore((s) => s.hustling);
  const status = useAppStore((s) => s.statuses["wiiz-hustling"]?.status ?? "not_installed");
  const busyModId = useAppStore((s) => s.busyModId);
  const installMod = useAppStore((s) => s.installMod);
  const saveHustlingSettings = useAppStore((s) => s.saveHustlingSettings);
  const showToast = useAppStore((s) => s.showToast);

  const [cfg, setCfg] = useState<HustlingConfig>(hustling?.config ?? DEFAULT_CFG);
  const [saving, setSaving] = useState(false);
  const [showKeyboard, setShowKeyboard] = useState(false);
  const [editingKey, setEditingKey] = useState<KeyField | null>(null);

  const isInstalled = status === "installed" || status === "update_available";
  const isBusy = saving || busyModId === "wiiz-hustling";
  const modDef = MODS.find((m) => m.id === "wiiz-hustling");
  const menuKeyInUse = hustling?.menuKeyInUse ?? "F4";

  useEffect(() => {
    if (!open) return;
    setCfg(hustling?.config ?? DEFAULT_CFG);
    setEditingKey(null);
  }, [open, hustling]);

  if (!open) return null;

  const activeLang: "ar" | "en" = cfg.language.toLowerCase() === "en" ? "en" : "ar";

  const activeKeys = [
    cfg.keyMenu,
    cfg.keyUse,
    cfg.keyYes,
    cfg.keyNo,
    ...(cfg.adminEnabled ? [cfg.keyAdmin] : []),
  ].map((k) => k.toUpperCase());
  const clashesMenu = activeKeys.includes(menuKeyInUse.toUpperCase());
  const clashesDlss = activeKeys.includes("INSERT");
  const duplicateInternal = new Set(activeKeys).size !== activeKeys.length;

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await saveHustlingSettings({ ...cfg, language: activeLang });
      showToast("ok", t("hustling.saved"));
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
      await saveHustlingSettings({ ...cfg, language: activeLang });
      await installMod("wiiz-hustling");
      showToast("ok", t("mods.toasts.installed", { name: modDef ? l(modDef.name) : "VICEHUSTLING" }));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  const toggleKeyEditor = (field: KeyField) =>
    setEditingKey((cur) => (cur === field ? null : field));

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/55 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[490px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">{t("hustling.title")}</h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">{t("hustling.subtitle")}</p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label={t("common.close")}
            className="flex h-8 w-8 items-center justify-center rounded-md text-fg-muted transition-colors hover:bg-hover hover:text-fg"
          >
            <X size={16} />
          </button>
        </div>

        {/* Body */}
        <div className="flex-1 space-y-5 overflow-y-auto px-6 py-5">
          {/* Live conflict / compatibility alerts */}
          {(clashesMenu || clashesDlss || duplicateInternal || (hustling?.conflicts.length ?? 0) > 0) && (
            <div className="space-y-2">
              {clashesMenu && (
                <div className="flex items-start gap-2.5 rounded-lg border border-amber-500/35 bg-amber-500/10 px-3.5 py-2.5 text-[12px] text-amber-200">
                  <AlertTriangle size={15} className="mt-0.5 shrink-0 text-amber-400" />
                  <span>{t("hustling.conflicts.menuKey", { key: menuKeyInUse })}</span>
                </div>
              )}
              {clashesDlss && (
                <div className="flex items-start gap-2.5 rounded-lg border border-amber-500/35 bg-amber-500/10 px-3.5 py-2.5 text-[12px] text-amber-200">
                  <AlertTriangle size={15} className="mt-0.5 shrink-0 text-amber-400" />
                  <span>{t("hustling.conflicts.dlssKey")}</span>
                </div>
              )}
              {duplicateInternal && (
                <div className="flex items-start gap-2.5 rounded-lg border border-amber-500/35 bg-amber-500/10 px-3.5 py-2.5 text-[12px] text-amber-200">
                  <AlertTriangle size={15} className="mt-0.5 shrink-0 text-amber-400" />
                  <span>{t("hustling.conflicts.duplicateKey")}</span>
                </div>
              )}
              {hustling?.conflicts
                .filter((c) => c.code !== "menu_key_conflict" && c.code !== "dlss5_key_conflict")
                .map((c) => (
                  <div
                    key={c.code}
                    className={cn(
                      "flex items-start gap-2.5 rounded-lg border px-3.5 py-2.5 text-[12px]",
                      c.severity === "error"
                        ? "border-danger/40 bg-danger/10 text-danger"
                        : "border-sky-400/30 bg-sky-400/10 text-sky-200",
                    )}
                  >
                    <Info size={15} className="mt-0.5 shrink-0" />
                    <span>{locale === "ar" ? c.messageAr : c.messageEn}</span>
                  </div>
                ))}
            </div>
          )}

          {/* 1. Language */}
          <SettingRow
            label={t("hustling.language")}
            description={t("hustling.languageHint")}
            control={
              <Segmented<"ar" | "en">
                ariaLabel={t("hustling.language")}
                value={activeLang}
                onChange={(language) => setCfg((c) => ({ ...c, language }))}
                options={[
                  { value: "ar", label: t("hustling.languages.ar") },
                  { value: "en", label: t("hustling.languages.en") },
                ]}
              />
            }
          />

          {/* 2. PlayStation Controller Guide (Primary way to play!) */}
          <div className="rounded-xl border border-line/85 bg-well/55 p-4">
            <div className="mb-3 flex items-center gap-2 text-[12.5px] font-bold text-fg">
              <Gamepad2 size={15} className="text-accent" />
              <span>{t("hustling.psGuide.title")}</span>
            </div>

            <div className="space-y-2.5 text-[12px]">
              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.openPhone")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsDpadIcon highlight="up" />
                  <span className="text-[11px] font-bold text-fg-faint">→</span>
                  <span className="rounded border border-emerald-400/35 bg-emerald-400/12 px-1.5 py-0.5 text-[10.5px] font-extrabold text-emerald-300">
                    {cfg.language === "en" ? "Black Market" : "بلاك ماركت"}
                  </span>
                </span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.accept")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsShoulderIcon label="L1" />
                  <span className="text-[11px] font-bold text-fg-muted">+</span>
                  <PsFaceIcon symbol="cross" />
                </span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.decline")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsShoulderIcon label="L1" />
                  <span className="text-[11px] font-bold text-fg-muted">+</span>
                  <PsFaceIcon symbol="circle" />
                </span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.later")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsShoulderIcon label="L1" />
                  <span className="text-[11px] font-bold text-fg-muted">+</span>
                  <PsFaceIcon symbol="square" />
                </span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.plugSell")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsTriggerIcon label="L2" />
                  <span className="text-[11px] font-bold text-fg-muted">+</span>
                  <PsFaceIcon symbol="triangle" />
                </span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.labDoor")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsFaceIcon symbol="triangle" />
                </span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-fg-soft">{t("hustling.psGuide.navigate")}</span>
                <span dir="ltr" className="inline-flex items-center gap-1.5">
                  <PsDpadIcon highlight="all" />
                  <span className="text-[11px] font-bold text-fg-faint">/</span>
                  <PsFaceIcon symbol="cross" />
                  <PsFaceIcon symbol="circle" />
                </span>
              </div>
            </div>
          </div>

          {/* 3. Options */}
          <div className="space-y-3 border-t border-line/70 pt-4">
            <SettingRow
              label={t("hustling.showBag")}
              description={t("hustling.showBagHint")}
              control={
                <Toggle
                  checked={cfg.showBag ?? true}
                  onChange={(showBag) => setCfg((c) => ({ ...c, showBag }))}
                  label={t("hustling.showBag")}
                />
              }
            />

            <SettingRow
              label={t("hustling.wallpaper")}
              description={t("hustling.wallpaperHint")}
              control={
                <Toggle
                  checked={cfg.wallpaperEnabled}
                  onChange={(wallpaperEnabled) => setCfg((c) => ({ ...c, wallpaperEnabled }))}
                  label={t("hustling.wallpaper")}
                />
              }
            />

            <SettingRow
              label={t("hustling.adminMenu")}
              description={t("hustling.adminMenuHint")}
              control={
                <Toggle
                  checked={cfg.adminEnabled}
                  onChange={(adminEnabled) => setCfg((c) => ({ ...c, adminEnabled }))}
                  label={t("hustling.adminMenu")}
                />
              }
            />

            {cfg.adminEnabled && (
              <ClickToPickKeyRow
                label={t("hustling.keyAdmin")}
                value={cfg.keyAdmin}
                options={ADMIN_KEYS}
                reservedKey={menuKeyInUse}
                expanded={editingKey === "keyAdmin"}
                onToggle={() => toggleKeyEditor("keyAdmin")}
                onChange={(keyAdmin) => setCfg((c) => ({ ...c, keyAdmin }))}
              />
            )}
          </div>

          {/* 4. Optional Collapsible Keyboard Shortcuts (click any key to change) */}
          <div className="border-t border-line/70 pt-3">
            <button
              type="button"
              onClick={() => {
                setShowKeyboard((v) => !v);
                setEditingKey(null);
              }}
              className="flex w-full items-center justify-between rounded-lg px-1 py-1.5 text-[12.5px] font-bold text-fg-muted transition-colors hover:text-fg"
            >
              <span className="inline-flex items-center gap-2">
                <Keyboard size={14} />
                <span>{t("hustling.keysSection")}</span>
              </span>
              <ChevronDown
                size={15}
                className={cn("transition-transform duration-150", showKeyboard && "rotate-180")}
              />
            </button>

            {showKeyboard && (
              <div className="mt-2.5 space-y-2">
                <p className="text-[11px] text-fg-faint">{t("hustling.keysClickHint")}</p>
                <ClickToPickKeyRow
                  label={t("hustling.keyMenu")}
                  value={cfg.keyMenu}
                  options={LETTER_KEYS}
                  reservedKey={menuKeyInUse}
                  expanded={editingKey === "keyMenu"}
                  onToggle={() => toggleKeyEditor("keyMenu")}
                  onChange={(keyMenu) => setCfg((c) => ({ ...c, keyMenu }))}
                />
                <ClickToPickKeyRow
                  label={t("hustling.keyUse")}
                  value={cfg.keyUse}
                  options={LETTER_KEYS}
                  reservedKey={menuKeyInUse}
                  expanded={editingKey === "keyUse"}
                  onToggle={() => toggleKeyEditor("keyUse")}
                  onChange={(keyUse) => setCfg((c) => ({ ...c, keyUse }))}
                />
                <ClickToPickKeyRow
                  label={t("hustling.keyYes")}
                  value={cfg.keyYes}
                  options={["Y", "E", "G", "T", "R", "V"]}
                  reservedKey={menuKeyInUse}
                  expanded={editingKey === "keyYes"}
                  onToggle={() => toggleKeyEditor("keyYes")}
                  onChange={(keyYes) => setCfg((c) => ({ ...c, keyYes }))}
                />
                <ClickToPickKeyRow
                  label={t("hustling.keyNo")}
                  value={cfg.keyNo}
                  options={["N", "X", "B", "Q", "Z", "C"]}
                  reservedKey={menuKeyInUse}
                  expanded={editingKey === "keyNo"}
                  onToggle={() => toggleKeyEditor("keyNo")}
                  onChange={(keyNo) => setCfg((c) => ({ ...c, keyNo }))}
                />
              </div>
            )}
          </div>
        </div>

        {/* Footer */}
        <div className="flex items-center justify-end gap-2.5 border-t border-line px-6 py-4">
          <Button variant="ghost" onClick={onClose} disabled={isBusy}>
            {t("common.cancel")}
          </Button>
          {isInstalled ? (
            <Button
              variant="primary"
              icon={<Save size={14} />}
              disabled={isBusy}
              onClick={handleSave}
            >
              {saving ? t("customize.saving") : t("customize.save")}
            </Button>
          ) : (
            <>
              <Button variant="ghost" icon={<Save size={14} />} disabled={isBusy} onClick={handleSave}>
                {t("customize.save")}
              </Button>
              <Button
                variant="primary"
                icon={<Download size={14} />}
                disabled={isBusy || !port?.valid}
                onClick={handleSaveAndInstall}
              >
                {t("mods.actions.install")}
              </Button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
