import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { AlertTriangle, Download, Gamepad2, Save, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import {
  PsDpadIcon,
  PsFaceIcon,
  PsShoulderIcon,
} from "@/components/ui/GamepadIcons";
import { Segmented } from "@/components/ui/Segmented";
import { SettingRow } from "@/components/ui/Layout";
import { Toggle } from "@/components/ui/Toggle";
import { hasBackend } from "@/core/backend";
import { MODS } from "@/core/catalog";
import { useLocalized } from "@/i18n/useLocalized";
import { useSettings } from "@/store/settings";
import { useAppStore } from "@/store/app";
import type { CharacterEditorConfig } from "@/core/types";
import { cn } from "@/lib/cn";

const EDITOR_KEYS = ["F5", "F6", "F7", "F9", "F10", "HOME", "END"];

const PAD_CHORDS: { value: string; labelAr: string; labelEn: string }[] = [
  { value: "RB+RIGHT", labelAr: "R1 + سهم يمين", labelEn: "R1 + D-Pad Right" },
  { value: "LB+RIGHT", labelAr: "L1 + سهم يمين", labelEn: "L1 + D-Pad Right" },
  { value: "RB+DOWN", labelAr: "R1 + سهم أسفل", labelEn: "R1 + D-Pad Down" },
  { value: "off", labelAr: "تعطيل باليد", labelEn: "Disable on Pad" },
];

function GuideRow({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-2">
      <span className="font-medium text-fg-soft">{label}</span>
      <span dir="ltr" className="inline-flex items-center gap-1.5">
        {children}
      </span>
    </div>
  );
}

export function CharacterEditorDrawer({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const l = useLocalized();
  const locale = useSettings((s) => s.locale);
  const isAr = locale === "ar";

  const port = useAppStore((s) => s.port);
  const statuses = useAppStore((s) => s.statuses);
  const busyModId = useAppStore((s) => s.busyModId);
  const storedCfg = useAppStore((s) => s.characterEditorConfig);
  const policeKey = useAppStore((s) => s.policeConfig.radioKey);
  const menuKeyInUse = useAppStore((s) => s.hustling?.menuKeyInUse ?? port?.openKey ?? "F4");

  const installMod = useAppStore((s) => s.installMod);
  const saveCharacterEditorSettings = useAppStore((s) => s.saveCharacterEditorSettings);
  const showToast = useAppStore((s) => s.showToast);

  const [cfg, setCfg] = useState<CharacterEditorConfig>(storedCfg);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    setCfg(storedCfg);
  }, [open, storedCfg]);

  if (!open) return null;

  const modDef = MODS.find((m) => m.id === "wiiz-character-editor");
  const status = statuses["wiiz-character-editor"]?.status ?? "not_installed";
  const isInstalled = status === "installed" || status === "update_available";
  const isBusy = saving || busyModId === "wiiz-character-editor";
  const activeLang: "ar" | "en" = cfg.language.toLowerCase() === "en" ? "en" : "ar";

  const reserved = new Set(
    [menuKeyInUse, "INSERT", policeKey].filter(Boolean).map((k) => k.toUpperCase()),
  );
  const keyClashes = reserved.has(cfg.editorKey.toUpperCase());

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await saveCharacterEditorSettings({ ...cfg, language: activeLang });
      showToast(
        "ok",
        isAr ? "تم حفظ إعدادات محرر الشخصيات بنجاح." : "Character Editor settings saved.",
      );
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
      await saveCharacterEditorSettings({ ...cfg, language: activeLang });
      await installMod("wiiz-character-editor");
      showToast("ok", t("mods.toasts.installed", { name: modDef ? l(modDef.name) : "Character Editor" }));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/55 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[490px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">
              {modDef ? l(modDef.name) : isAr ? "محرر الشخصيات" : "Character Editor"}
            </h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">
              {modDef ? l(modDef.tagline) : ""}
            </p>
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
          {/* Coexistence tip */}
          <div className="flex items-start gap-2.5 rounded-xl border border-amber-400/30 bg-amber-400/8 px-3.5 py-3 text-[11.5px] leading-relaxed text-amber-200/90">
            <AlertTriangle size={15} className="mt-0.5 shrink-0 text-amber-400" />
            <span>
              {isAr
                ? "تنبيه توافق: يعمل محرر الشخصيات بسلاسة مع المنيو وباقي مودات ويز، لكن تجنّب تعديل «بنية الجسم / Body Shape» من المنيو ومحرر الشخصيات في نفس الوقت."
                : "Coexistence tip: works smoothly alongside Wiiz Menu and all other mods — just avoid editing Body Shape in both Menu and Character Editor at the same time."}
            </span>
          </div>

          {/* 1. Language switcher (AR / EN) */}
          <SettingRow
            label={isAr ? "لغة المحرر داخل اللعبة" : "In-game editor language"}
            description={
              isAr
                ? "العربية والإنجليزية فقط — يمكنك التبديل أيضاً من داخل إعدادات المحرر."
                : "Arabic & English only — can also be switched inside F5 Settings."
            }
            control={
              <Segmented<"ar" | "en">
                ariaLabel="language"
                value={activeLang}
                onChange={(language) => setCfg((c) => ({ ...c, language }))}
                options={[
                  { value: "ar", label: isAr ? "العربية" : "Arabic" },
                  { value: "en", label: isAr ? "الإنجليزية" : "English" },
                ]}
              />
            }
          />

          {/* 2. PlayStation DualSense Controller Guide */}
          <div className="rounded-xl border border-line/85 bg-well/55 p-4">
            <div className="mb-3 flex items-center gap-2 text-[12.5px] font-bold text-fg">
              <Gamepad2 size={15} className="text-accent" />
              <span>{isAr ? "دليل التحكم بيد السوني والكيبورد" : "Controller & Keyboard Guide"}</span>
            </div>
            <div className="space-y-2.5 text-[12px]">
              <GuideRow label={isAr ? "فتح / إغلاق المحرر" : "Open / Close Editor"}>
                <span className="rounded border border-orange-400/40 bg-orange-400/12 px-1.5 py-0.5 font-mono text-[11px] font-bold text-orange-300">
                  {cfg.editorKey}
                </span>
                {cfg.padOpen.toLowerCase() !== "off" && (
                  <>
                    <span className="text-[11px] font-bold text-fg-faint">/</span>
                    <PsShoulderIcon label={cfg.padOpen.toUpperCase().startsWith("LB") ? "L1" : "R1"} />
                    <span className="text-[11px] font-bold text-fg-muted">+</span>
                    <PsDpadIcon highlight={cfg.padOpen.toUpperCase().endsWith("DOWN") ? "down" : "right"} />
                  </>
                )}
              </GuideRow>
              <GuideRow label={isAr ? "تبديل الأقسام" : "Switch sections"}>
                <PsShoulderIcon label="L1" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <PsShoulderIcon label="R1" />
              </GuideRow>
              <GuideRow label={isAr ? "التنقل وتعديل الشرائط" : "Navigate & adjust sliders"}>
                <PsDpadIcon highlight="all" />
              </GuideRow>
              <GuideRow label={isAr ? "اختيار / رجوع" : "Select / Back"}>
                <PsFaceIcon symbol="cross" />
                <PsFaceIcon symbol="circle" />
              </GuideRow>
              <GuideRow label={isAr ? "تراجع / بحث سريع بالكيبورد" : "Undo / Quick Find"}>
                <PsFaceIcon symbol="triangle" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <span className="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10.5px] font-bold text-fg-soft">
                  Ctrl+K
                </span>
              </GuideRow>
            </div>
          </div>

          {/* 3. Keyboard open key */}
          <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3">
            <div className="text-[12.5px] font-semibold text-fg">
              {isAr ? "زر الفتح بالكيبورد" : "Keyboard open key"}
            </div>
            <p className="text-[11px] text-fg-muted">
              {isAr
                ? "الافتراضي F5 (بدون تعارض مع المنيو F4 أو فريم جنريشن Insert)."
                : "Default is F5 (no conflict with Menu F4 or Frame Generation Insert)."}
            </p>
            <div className="flex flex-wrap gap-1.5" dir="ltr">
              {EDITOR_KEYS.map((k) => {
                const selected = cfg.editorKey.toUpperCase() === k;
                const clashes = reserved.has(k);
                return (
                  <button
                    key={k}
                    type="button"
                    onClick={() => setCfg((c) => ({ ...c, editorKey: k }))}
                    className={cn(
                      "min-w-[42px] rounded-md border px-2.5 py-1 font-mono text-[11.5px] font-bold transition-colors",
                      selected
                        ? clashes
                          ? "border-danger bg-danger/20 text-danger"
                          : "border-accent bg-accent/20 text-accent"
                        : clashes
                          ? "border-line/70 bg-elevated/35 text-fg-faint hover:border-danger/60"
                          : "border-line bg-elevated/80 text-fg-muted hover:border-fg-faint hover:text-fg",
                    )}
                  >
                    {k}
                  </button>
                );
              })}
            </div>
            {keyClashes && (
              <p className="text-[11px] font-semibold text-danger">
                {isAr
                  ? "هذا الزر مستخدم في مود آخر، يُنصح باختيار F5 أو F7."
                  : "This key is used by another mod; F5 or F7 is recommended."}
              </p>
            )}
          </div>

          {/* 4. Controller shortcut */}
          <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3">
            <div className="text-[12.5px] font-semibold text-fg">
              {isAr ? "اختصار الفتح بيد السوني" : "Controller shortcut"}
            </div>
            <div className="grid grid-cols-2 gap-1.5">
              {PAD_CHORDS.map((opt) => {
                const selected = cfg.padOpen.toUpperCase() === opt.value.toUpperCase();
                return (
                  <button
                    key={opt.value}
                    type="button"
                    onClick={() => setCfg((c) => ({ ...c, padOpen: opt.value }))}
                    className={cn(
                      "rounded-md border px-2.5 py-1.5 text-[11.5px] font-bold transition-colors",
                      selected
                        ? "border-accent bg-accent/18 text-accent"
                        : "border-line bg-elevated/75 text-fg-muted hover:border-fg-faint hover:text-fg",
                    )}
                  >
                    {isAr ? opt.labelAr : opt.labelEn}
                  </button>
                );
              })}
            </div>
          </div>

          {/* 5. Protection & UI toggles */}
          <div className="space-y-4 border-t border-line/70 pt-4">
            <SettingRow
              label={isAr ? "حماية ملابس القصة والمهمات" : "Story outfit body fix"}
              description={
                isAr
                  ? "يمنع اختفاء الرأس أو الوجه أو الجسم في بعض ملابس القصة والمهمات (موصى بتفعيله)."
                  : "Prevents missing head/face/body in story and mission outfits (recommended)."
              }
              control={
                <Toggle
                  checked={cfg.hollowFix}
                  onChange={(hollowFix) => setCfg((c) => ({ ...c, hollowFix }))}
                  label="Story outfit body fix"
                />
              }
            />

            <SettingRow
              label={isAr ? "الواجهة الحديثة للمحرر" : "Modern editor layout"}
              description={
                isAr
                  ? "الشريط العلوي المختصر وسلسلة الرجوع الموحدة (التصميم الأحدث)."
                  : "Compact top bar and unified Esc/Circle back navigation."
              }
              control={
                <Toggle
                  checked={cfg.ui3}
                  onChange={(ui3) => setCfg((c) => ({ ...c, ui3 }))}
                  label="Modern editor layout"
                />
              }
            />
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

