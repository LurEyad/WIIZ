import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Download, Gamepad2, Save, Sparkles, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import {
  PsDpadIcon,
  PsFaceIcon,
  PsShoulderIcon,
  PsTriggerIcon,
} from "@/components/ui/GamepadIcons";
import { hasBackend } from "@/core/backend";
import { MODS } from "@/core/catalog";
import { useLocalized } from "@/i18n/useLocalized";
import { useSettings } from "@/store/settings";
import { useAppStore } from "@/store/app";
import type { CharacterEditorConfig } from "@/core/types";
import { cn } from "@/lib/cn";

const WARDROBE_KEYS = ["F5", "F6", "F7", "F8", "F9", "F11", "Home", "End"];

const PAD_CHORDS: { value: string; labelAr: string; labelEn: string }[] = [
  { value: "R1+Right", labelAr: "R1 + سهم يمين", labelEn: "R1 + D-Pad Right" },
  { value: "L1+Right", labelAr: "L1 + سهم يمين", labelEn: "L1 + D-Pad Right" },
  { value: "R1+Down", labelAr: "R1 + سهم أسفل", labelEn: "R1 + D-Pad Down" },
  { value: "View+DPadDown", labelAr: "Share + سهم أسفل", labelEn: "Share + D-Pad Down" },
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

  const reserved = new Set(
    [menuKeyInUse, "F3", "INSERT", policeKey].filter(Boolean).map((k) => k.toUpperCase()),
  );
  const keyClashes = reserved.has(cfg.editorKey.toUpperCase());

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await saveCharacterEditorSettings({ ...cfg, language: "ar" });
      showToast(
        "ok",
        isAr ? "تم حفظ إعدادات محرر الأزياء بنجاح." : "Outfit Editor settings saved.",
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
      await saveCharacterEditorSettings({ ...cfg, language: "ar" });
      await installMod("wiiz-character-editor");
      showToast("ok", t("mods.toasts.installed", { name: modDef ? l(modDef.name) : "Wardrobe" }));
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
              {modDef ? l(modDef.name) : isAr ? "محرر الأزياء" : "Outfit Editor"}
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
          {/* Arabic-ready banner */}
          <div className="flex items-start gap-2.5 rounded-xl border border-emerald-400/30 bg-emerald-400/8 px-3.5 py-3 text-[11.5px] leading-relaxed text-emerald-200/90">
            <Sparkles size={15} className="mt-0.5 shrink-0 text-emerald-400" />
            <span>
              {isAr
                ? "معرّبة بالكامل (القوائم والأزياء والألوان والوشوم والشخصيات) مع معاينة فورية وحفظ تلقائي للمظهر. يمكنك ضبط إعدادات التراكب والكاميرا والحفظ مباشرة من تبويب «الإعدادات» داخل اللعبة."
                : "Fully localized in Arabic (menus, outfits, colors, tattoos & characters) with live preview and persistent look saving. Layering, camera, and save options are available in the in-game Settings tab."}
            </span>
          </div>

          {/* 1. Keyboard open key */}
          <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3.5">
            <div className="text-[12.5px] font-semibold text-fg">
              {isAr ? "زر فتح محرر الأزياء بالكيبورد" : "Keyboard open key"}
            </div>
            <p className="text-[11px] text-fg-muted">
              {isAr
                ? "الافتراضي F6 لتجنّب التعارض مع F3 (إحصائيات درانر) وF4 (المنيو) وInsert (فريم جنريشن)."
                : "Default is F6 to avoid clashing with F3 (Darner stats), F4 (Menu), and Insert (Frame Gen)."}
            </p>
            <div className="flex flex-wrap gap-1.5" dir="ltr">
              {WARDROBE_KEYS.map((k) => {
                const selected = cfg.editorKey.toUpperCase() === k.toUpperCase();
                const clashes = reserved.has(k.toUpperCase());
                return (
                  <button
                    key={k}
                    type="button"
                    onClick={() => setCfg((c) => ({ ...c, editorKey: k }))}
                    className={cn(
                      "min-w-[44px] rounded-md border px-2.5 py-1 font-mono text-[11.5px] font-bold transition-colors",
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
                  ? "هذا الزر مستخدم في مود آخر، يُنصح باختيار F6 أو F7."
                  : "This key is used by another mod; F6 or F7 is recommended."}
              </p>
            )}
          </div>

          {/* 2. Controller open shortcut */}
          <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3.5">
            <div className="text-[12.5px] font-semibold text-fg">
              {isAr ? "اختصار الفتح بيد السوني (فتح فوري)" : "Controller open shortcut (instant)"}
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

          {/* 3. PlayStation DualSense & Keyboard Guide */}
          <div className="rounded-xl border border-line/85 bg-well/55 p-4">
            <div className="mb-3 flex items-center gap-2 text-[12.5px] font-bold text-fg">
              <Gamepad2 size={15} className="text-accent" />
              <span>{isAr ? "دليل التحكم بيد السوني والكيبورد" : "Controller & Keyboard Guide"}</span>
            </div>
            <div className="space-y-2.5 text-[12px]">
              <GuideRow label={isAr ? "فتح / إغلاق محرر الأزياء" : "Open / Close Outfit Editor"}>
                <span className="rounded border border-orange-400/40 bg-orange-400/12 px-1.5 py-0.5 font-mono text-[11px] font-bold text-orange-300">
                  {cfg.editorKey}
                </span>
                {cfg.padOpen.toLowerCase() !== "off" && (
                  <>
                    <span className="text-[11px] font-bold text-fg-faint">/</span>
                    {cfg.padOpen.toUpperCase().startsWith("R1") || cfg.padOpen.toUpperCase().startsWith("RB") ? (
                      <PsShoulderIcon label="R1" />
                    ) : cfg.padOpen.toUpperCase().startsWith("L1") || cfg.padOpen.toUpperCase().startsWith("LB") ? (
                      <PsShoulderIcon label="L1" />
                    ) : (
                      <span className="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10.5px] font-bold text-fg-soft">
                        Share
                      </span>
                    )}
                    <span className="text-[11px] font-bold text-fg-muted">+</span>
                    <PsDpadIcon highlight={cfg.padOpen.toUpperCase().endsWith("RIGHT") ? "right" : "down"} />
                  </>
                )}
              </GuideRow>
              <GuideRow label={isAr ? "تصفح الصفحات بسرعة" : "Page Up / Down"}>
                <PsShoulderIcon label="L1" />
                <PsShoulderIcon label="R1" />
              </GuideRow>
              <GuideRow label={isAr ? "التصفح وتغيير الألوان والأقسام" : "Browse, colors & tabs"}>
                <PsDpadIcon highlight="all" />
              </GuideRow>
              <GuideRow label={isAr ? "ارتداء / خلع / رجوع" : "Wear / Remove / Back"}>
                <PsFaceIcon symbol="cross" />
                <PsFaceIcon symbol="circle" />
              </GuideRow>
              <GuideRow label={isAr ? "الجزء التالي / عكس الكاميرا" : "Next body part / Flip view"}>
                <PsFaceIcon symbol="triangle" />
                <PsFaceIcon symbol="square" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <span className="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10.5px] font-bold text-fg-soft">
                  Tab / Ins
                </span>
              </GuideRow>
              <GuideRow label={isAr ? "تقريب وإبعاد الكاميرا" : "Zoom camera in / out"}>
                <PsTriggerIcon label="L2" />
                <PsTriggerIcon label="R2" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <span className="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10.5px] font-bold text-fg-soft">
                  Home / End
                </span>
              </GuideRow>
              <GuideRow label={isAr ? "تدوير الشخصية" : "Rotate character"}>
                <span className="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10.5px] font-bold text-fg-soft">
                  R-Stick / Num 7·9
                </span>
              </GuideRow>
              <GuideRow label={isAr ? "خلع القطعة المحددة" : "Take off highlighted"}>
                <span className="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10.5px] font-bold text-fg-soft">
                  Delete
                </span>
              </GuideRow>
            </div>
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
