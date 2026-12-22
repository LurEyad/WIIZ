import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Download, Gamepad2, Radio, Save, ShieldAlert, Volume2, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import {
  PsDpadIcon,
  PsFaceIcon,
  PsShoulderIcon,
  PsStickIcon,
} from "@/components/ui/GamepadIcons";
import { Segmented } from "@/components/ui/Segmented";
import { SettingRow } from "@/components/ui/Layout";
import { Toggle } from "@/components/ui/Toggle";
import { hasBackend } from "@/core/backend";
import { MODS } from "@/core/catalog";
import { useLocalized } from "@/i18n/useLocalized";
import { useSettings } from "@/store/settings";
import { useAppStore } from "@/store/app";
import type { PoliceConfig } from "@/core/types";
import { cn } from "@/lib/cn";

const RADIO_KEYS = ["T", "Y", "F6", "F7", "F10"];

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

export function PoliceDrawer({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useTranslation();
  const l = useLocalized();
  const locale = useSettings((s) => s.locale);
  const isAr = locale === "ar";

  const port = useAppStore((s) => s.port);
  const statuses = useAppStore((s) => s.statuses);
  const busyModId = useAppStore((s) => s.busyModId);
  const policeStore = useAppStore((s) => s.policeConfig);
  const menuKeyInUse = useAppStore((s) => s.hustling?.menuKeyInUse ?? port?.openKey ?? "F4");

  const installMod = useAppStore((s) => s.installMod);
  const savePoliceSettings = useAppStore((s) => s.savePoliceSettings);
  const showToast = useAppStore((s) => s.showToast);

  const [cfg, setCfg] = useState<PoliceConfig>(policeStore);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    setCfg(policeStore);
  }, [open, policeStore]);

  if (!open) return null;

  const modDef = MODS.find((m) => m.id === "wiiz-police");
  const status = statuses["wiiz-police"]?.status ?? "not_installed";
  const isInstalled = status === "installed" || status === "update_available";
  const isBusy = saving || busyModId === "wiiz-police";

  const activeLang: "ar" | "en" = cfg.language.toLowerCase() === "en" ? "en" : "ar";
  const reservedKeys = new Set([menuKeyInUse.toUpperCase(), "F2", "INSERT"]);

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await savePoliceSettings({ ...cfg, language: activeLang });
      showToast(
        "ok",
        isAr ? "تم حفظ إعدادات الشرطة بنجاح." : "Police settings saved and applied.",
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
      await savePoliceSettings({ ...cfg, language: activeLang });
      await installMod("wiiz-police");
      showToast("ok", t("mods.toasts.installed", { name: modDef ? l(modDef.name) : "Police" }));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/55 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[520px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">
              {modDef ? l(modDef.name) : isAr ? "الشرطة" : "Police"}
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
          {/* 1. Language */}
          <SettingRow
            label={isAr ? "لغة المود داخل اللعبة" : "In-game mod language"}
            description={
              isAr
                ? "يعرّب جهاز اللاسلكي وكمبيوتر الدورية MDT والرخصة والإشعارات بالكامل، مع إمكانية التبديل للإنجليزية."
                : "Switches radio, MDT computer, license card, prompts, and notifications between Arabic and English."
            }
            control={
              <Segmented<"ar" | "en">
                ariaLabel="police language"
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
              <Gamepad2 size={15} className="text-sky-400" />
              <span>{isAr ? "دليل التحكم بيد السوني" : "PlayStation Controller Guide"}</span>
            </div>
            <div className="space-y-2.5 text-[12px]">
              <GuideRow label={isAr ? "فتح وإغلاق جهاز اللاسلكي" : "Open / Close Radio"}>
                {cfg.controllerChord === "l1_dpad_right" ? (
                  <>
                    <PsShoulderIcon label="L1" />
                    <span className="text-[11px] font-bold text-fg-muted">+</span>
                    <PsDpadIcon highlight="right" />
                  </>
                ) : cfg.controllerChord === "r1_dpad_down" ? (
                  <>
                    <PsShoulderIcon label="R1" />
                    <span className="text-[11px] font-bold text-fg-muted">+</span>
                    <PsDpadIcon highlight="down" />
                  </>
                ) : (
                  <>
                    <PsStickIcon label="L3" />
                    <span className="text-[11px] font-bold text-fg-muted">+</span>
                    <PsStickIcon label="R3" />
                  </>
                )}
              </GuideRow>
              <GuideRow label={isAr ? "التصفح داخل اللاسلكي وكمبيوتر MDT" : "Browse Radio & MDT"}>
                <PsDpadIcon highlight="all" />
              </GuideRow>
              <GuideRow label={isAr ? "تحديد / تأكيد · رجوع" : "Select / Confirm · Back"}>
                <PsFaceIcon symbol="cross" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <PsFaceIcon symbol="circle" />
              </GuideRow>
              <GuideRow label={isAr ? "التنقل بين أقسام كمبيوتر MDT" : "Switch MDT desks"}>
                <PsShoulderIcon label="L1" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <PsShoulderIcon label="R1" />
              </GuideRow>
              <GuideRow label={isAr ? "تحميل الدورية (عند الموقف) / الإصلاح (عند المحطة)" : "Motor pool vehicles / Gas repair"}>
                <PsDpadIcon highlight="right" />
              </GuideRow>
              <GuideRow label={isAr ? "إيقاف مركبة أمامك (أثناء القيادة)" : "Pull over vehicle ahead"}>
                <PsShoulderIcon label="L1" />
                <span className="text-[11px] font-bold text-fg-muted">+</span>
                <PsDpadIcon highlight="up" />
              </GuideRow>
              <GuideRow label={isAr ? "تفعيل/إيقاف رادار اللوحات ALPR" : "Toggle ALPR radar"}>
                <PsShoulderIcon label="R1" />
                <span className="text-[11px] font-bold text-fg-muted">+</span>
                <PsDpadIcon highlight="up" />
              </GuideRow>
              <GuideRow label={isAr ? "تحديد مركبة للسحب (ونش)" : "Mark vehicle for tow"}>
                <PsShoulderIcon label="R1" />
                <span className="text-[11px] font-bold text-fg-muted">+</span>
                <PsStickIcon label="R3" />
              </GuideRow>
              <GuideRow label={isAr ? "توقيف / تقييد عند التصويب على شخص" : "Freeze / Cuff while aiming"}>
                <PsDpadIcon highlight="left" />
                <span className="text-[11px] font-bold text-fg-faint">/</span>
                <PsDpadIcon highlight="right" />
              </GuideRow>
            </div>
          </div>

          {/* 3. Open Controls */}
          <div className="space-y-3 border-t border-line/70 pt-4">
            <div className="flex items-center gap-2 text-[12.5px] font-bold text-fg">
              <Radio size={14} className="text-sky-400" />
              <span>{isAr ? "أزرار فتح اللاسلكي" : "Radio Open Controls"}</span>
            </div>

            <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3">
              <div className="text-[12px] font-semibold text-fg">
                {isAr ? "زر الكيبورد لفتح اللاسلكي" : "Keyboard toggle key"}
              </div>
              <div className="flex flex-wrap gap-1.5" dir="ltr">
                {RADIO_KEYS.map((k) => {
                  const selected = cfg.radioKey.toUpperCase() === k;
                  const clashes = reservedKeys.has(k);
                  return (
                    <button
                      key={k}
                      type="button"
                      onClick={() => setCfg((c) => ({ ...c, radioKey: k }))}
                      className={cn(
                        "min-w-[40px] rounded-md border px-2.5 py-1 font-mono text-[11.5px] font-bold transition-colors",
                        selected
                          ? clashes
                            ? "border-danger bg-danger/20 text-danger"
                            : "border-sky-400 bg-sky-400/20 text-sky-300"
                          : "border-line bg-elevated/80 text-fg-muted hover:border-fg-faint hover:text-fg",
                      )}
                    >
                      {k}
                    </button>
                  );
                })}
              </div>
            </div>

            <SettingRow
              label={isAr ? "اختصار يد التحكم لفتح اللاسلكي" : "Controller radio chord"}
              description={
                isAr
                  ? "إذا كنت تستخدم مود فانتوم، يمكنك تغييره إلى L1 + يمين لتجنب أي تداخل مع L3 + R3."
                  : "If you also use Phantom, switch to L1 + Right to avoid any overlap with L3 + R3."
              }
              control={
                <Segmented<string>
                  ariaLabel="controller chord"
                  value={cfg.controllerChord}
                  onChange={(controllerChord) => setCfg((c) => ({ ...c, controllerChord }))}
                  options={[
                    { value: "l3_r3", label: "L3 + R3" },
                    { value: "l1_dpad_right", label: "L1 + →" },
                    { value: "r1_dpad_down", label: "R1 + ↓" },
                  ]}
                />
              }
            />
          </div>

          {/* 4. Dispatch & Callouts */}
          <div className="space-y-4 border-t border-line/70 pt-4">
            <div className="flex items-center gap-2 text-[12.5px] font-bold text-fg">
              <ShieldAlert size={14} className="text-sky-400" />
              <span>{isAr ? "غرفة العمليات والبلاغات" : "Dispatch & Callouts"}</span>
            </div>

            <SettingRow
              label={isAr ? "تكرار البلاغات التلقائية" : "Automatic callout interval"}
              description={
                isAr
                  ? "المدة بالثواني بين البلاغات أثناء المناوبة، أو يدوي فقط من اللاسلكي."
                  : "Seconds between automatic calls while available, or manual-only."
              }
              control={
                <Segmented<string>
                  ariaLabel="offer interval"
                  value={String(cfg.offerInterval)}
                  onChange={(v) => setCfg((c) => ({ ...c, offerInterval: Number(v) }))}
                  options={[
                    { value: "0", label: isAr ? "يدوي" : "Manual" },
                    { value: "60", label: "60s" },
                    { value: "90", label: "90s" },
                    { value: "180", label: "180s" },
                  ]}
                />
              }
            />

            <SettingRow
              label={isAr ? "أحاديث اللاسلكي في الخلفية" : "Background radio chatter"}
              description={
                isAr
                  ? "بلاغات صوتية لدوريات أخرى أثناء التجول الحر."
                  : "Ambient traffic from other patrol units during free patrol."
              }
              control={
                <Segmented<string>
                  ariaLabel="radio chatter"
                  value={String(cfg.radioChatter)}
                  onChange={(v) => setCfg((c) => ({ ...c, radioChatter: Number(v) }))}
                  options={[
                    { value: "0", label: isAr ? "إيقاف" : "Off" },
                    { value: "1", label: isAr ? "منخفض" : "Low" },
                    { value: "2", label: isAr ? "متوسط" : "Med" },
                    { value: "3", label: isAr ? "مرتفع" : "High" },
                  ]}
                />
              }
            />

            <SettingRow
              label={isAr ? "إضاءة الطوارئ المحيطة" : "Emergency lightbar spill"}
              description={
                isAr
                  ? "قوة انعكاس أضواء السفتي الحمراء والزرقاء على الطريق والمباني."
                  : "Intensity of red/blue emergency lightbar spill on surroundings."
              }
              control={
                <Segmented<string>
                  ariaLabel="emergency spill"
                  value={String(cfg.emergencySpill)}
                  onChange={(v) => setCfg((c) => ({ ...c, emergencySpill: Number(v) }))}
                  options={[
                    { value: "0", label: isAr ? "إيقاف" : "Off" },
                    { value: "1", label: isAr ? "منخفض" : "Low" },
                    { value: "2", label: isAr ? "متوسط" : "Med" },
                    { value: "3", label: isAr ? "مرتفع" : "High" },
                  ]}
                />
              }
            />

            <SettingRow
              label={isAr ? "نسبة مقاومة المشتبه بهم للاعتقال" : "Suspect arrest resistance"}
              description={
                isAr
                  ? "احتمالية هروب أو مقاومة المشتبه به أثناء التوقيف والتقييد."
                  : "Chance that a stopped suspect resists or flees during arrest."
              }
              control={
                <Segmented<string>
                  ariaLabel="resistance"
                  value={String(cfg.resistancePercent)}
                  onChange={(v) => setCfg((c) => ({ ...c, resistancePercent: Number(v) }))}
                  options={[
                    { value: "0", label: "0%" },
                    { value: "20", label: "20%" },
                    { value: "40", label: "40%" },
                    { value: "60", label: "60%" },
                  ]}
                />
              }
            />

            <div className="space-y-2.5 rounded-lg border border-line/70 bg-well/45 p-3.5">
              <div className="text-[12px] font-bold text-fg">
                {isAr ? "أنواع البلاغات المفعّلة" : "Enabled Callout Types"}
              </div>
              <div className="grid grid-cols-1 gap-2.5">
                <div className="flex items-center justify-between text-[12px] text-fg-soft">
                  <span>{isAr ? "إطلاق نار (Shots Fired)" : "Shots Fired"}</span>
                  <Toggle
                    checked={cfg.calloutShooting}
                    onChange={(calloutShooting) => setCfg((c) => ({ ...c, calloutShooting }))}
                    label="Shooting"
                  />
                </div>
                <div className="flex items-center justify-between text-[12px] text-fg-soft">
                  <span>{isAr ? "سيارة مسروقة ومطاردة (Stolen Car)" : "Stolen Car Pursuit"}</span>
                  <Toggle
                    checked={cfg.calloutPursuit}
                    onChange={(calloutPursuit) => setCfg((c) => ({ ...c, calloutPursuit }))}
                    label="Pursuit"
                  />
                </div>
                <div className="flex items-center justify-between text-[12px] text-fg-soft">
                  <span>{isAr ? "إنذار سرقة متجر (Store Alarm)" : "Store Alarm"}</span>
                  <Toggle
                    checked={cfg.calloutStoreAlarm}
                    onChange={(calloutStoreAlarm) => setCfg((c) => ({ ...c, calloutStoreAlarm }))}
                    label="Store Alarm"
                  />
                </div>
                <div className="flex items-center justify-between text-[12px] text-fg-soft">
                  <span>{isAr ? "مساعدة طبية (Medical Assist)" : "Medical Assist"}</span>
                  <Toggle
                    checked={cfg.calloutMedical}
                    onChange={(calloutMedical) => setCfg((c) => ({ ...c, calloutMedical }))}
                    label="Medical"
                  />
                </div>
                <div className="flex items-center justify-between text-[12px] text-fg-soft">
                  <span>{isAr ? "حادثة طعن (Stabbing)" : "Stabbing"}</span>
                  <Toggle
                    checked={cfg.calloutStabbing}
                    onChange={(calloutStabbing) => setCfg((c) => ({ ...c, calloutStabbing }))}
                    label="Stabbing"
                  />
                </div>
              </div>
            </div>
          </div>

          {/* 5. Audio */}
          <div className="space-y-4 border-t border-line/70 pt-4">
            <div className="flex items-center gap-2 text-[12.5px] font-bold text-fg">
              <Volume2 size={14} className="text-sky-400" />
              <span>{isAr ? "الصوت وغرفة العمليات" : "Audio & Voice"}</span>
            </div>

            <SettingRow
              label={isAr ? "مستوى صوت اللاسلكي" : "Radio & dispatch volume"}
              description={isAr ? "يتحكم بصوت غرفة العمليات ونغمة اللاسلكي والكلبشات." : "Controls dispatch voice, radio chimes, and cuff audio."}
              control={
                <Segmented<string>
                  ariaLabel="police volume"
                  value={String(cfg.volume <= 25 ? 25 : cfg.volume <= 50 ? 50 : cfg.volume <= 75 ? 70 : 100)}
                  onChange={(v) => setCfg((c) => ({ ...c, volume: Number(v) }))}
                  options={[
                    { value: "25", label: "25%" },
                    { value: "50", label: "50%" },
                    { value: "70", label: "70%" },
                    { value: "100", label: "100%" },
                  ]}
                />
              }
            />

            <SettingRow
              label={isAr ? "صوت غرفة العمليات المدمج" : "Dispatch voice"}
              description={isAr ? "تشغيل النداءات الصوتية الحقيقية للبلاغات والدوريات." : "Spoken dispatcher callouts and unit acknowledgments."}
              control={
                <Toggle
                  checked={cfg.dispatchVoice}
                  onChange={(dispatchVoice) => setCfg((c) => ({ ...c, dispatchVoice }))}
                  label="Dispatch voice"
                />
              }
            />

            <SettingRow
              label={isAr ? "نغمة استلام البلاغ" : "Radio chime tones"}
              description={isAr ? "نغمة اللاسلكي القصيرة قبل وصول البلاغ." : "Short radio chime tone before incoming dispatches."}
              control={
                <Toggle
                  checked={cfg.dispatchChime}
                  onChange={(dispatchChime) => setCfg((c) => ({ ...c, dispatchChime }))}
                  label="Dispatch chime"
                />
              }
            />

            <SettingRow
              label={isAr ? "أصوات الحوارات مع المواطنين" : "Civilian dialogue speech"}
              description={isAr ? "قراءة ردود المشتبه بهم والشهود أثناء الاستجواب." : "Spoken replies during traffic stops and interviews."}
              control={
                <Toggle
                  checked={cfg.dialogueVoice}
                  onChange={(dialogueVoice) => setCfg((c) => ({ ...c, dialogueVoice }))}
                  label="Dialogue voice"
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

