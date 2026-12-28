import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Download, Gamepad2, Save, X } from "lucide-react";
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
import type { ContractorConfig, MapConfig, PandaMartConfig, RentConfig } from "@/core/types";
import { cn } from "@/lib/cn";

export type GameplayDrawerModId =
  | "wiiz-rent"
  | "wiiz-contractor"
  | "wiiz-pandamart"
  | "wiiz-map";

const CONTRACTOR_KEYS = ["F2", "F3", "F5", "F7", "F9"];
const MAP_MARK_KEYS = ["J", "H", "K", "L"];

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

function KeyPickerPills({
  value,
  options,
  reservedKeys,
  onChange,
}: {
  value: string;
  options: string[];
  reservedKeys: string[];
  onChange: (k: string) => void;
}) {
  const reserved = new Set(reservedKeys.map((k) => k.toUpperCase()));
  return (
    <div className="flex flex-wrap gap-1.5" dir="ltr">
      {options.map((k) => {
        const selected = value.toUpperCase() === k.toUpperCase();
        const clashes = reserved.has(k.toUpperCase());
        return (
          <button
            key={k}
            type="button"
            onClick={() => onChange(k)}
            className={cn(
              "min-w-[38px] rounded-md border px-2.5 py-1 font-mono text-[11.5px] font-bold transition-colors",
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
  );
}

export function GameplayModDrawer({
  modId,
  onClose,
}: {
  modId: GameplayDrawerModId | null;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const l = useLocalized();
  const locale = useSettings((s) => s.locale);
  const isAr = locale === "ar";

  const port = useAppStore((s) => s.port);
  const statuses = useAppStore((s) => s.statuses);
  const busyModId = useAppStore((s) => s.busyModId);
  const rentStore = useAppStore((s) => s.rentConfig);
  const contractorStore = useAppStore((s) => s.contractorConfig);
  const pandamartStore = useAppStore((s) => s.pandamartConfig);
  const mapStore = useAppStore((s) => s.mapConfig);
  const menuKeyInUse = useAppStore((s) => s.hustling?.menuKeyInUse ?? port?.openKey ?? "F4");

  const installMod = useAppStore((s) => s.installMod);
  const saveRentSettings = useAppStore((s) => s.saveRentSettings);
  const saveContractorSettings = useAppStore((s) => s.saveContractorSettings);
  const savePandaMartSettings = useAppStore((s) => s.savePandaMartSettings);
  const saveMapSettings = useAppStore((s) => s.saveMapSettings);
  const showToast = useAppStore((s) => s.showToast);

  const [rentCfg, setRentCfg] = useState<RentConfig>(rentStore);
  const [contractorCfg, setContractorCfg] = useState<ContractorConfig>(contractorStore);
  const [pandamartCfg, setPandamartCfg] = useState<PandaMartConfig>(pandamartStore);
  const [mapCfg, setMapCfg] = useState<MapConfig>(mapStore);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!modId) return;
    setRentCfg(rentStore);
    setContractorCfg(contractorStore);
    setPandamartCfg(pandamartStore);
    setMapCfg(mapStore);
  }, [modId, rentStore, contractorStore, pandamartStore, mapStore]);

  if (!modId) return null;

  const modDef = MODS.find((m) => m.id === modId);
  const status = statuses[modId]?.status ?? "not_installed";
  const isInstalled = status === "installed" || status === "update_available";
  const isBusy = saving || busyModId === modId;

  const activeLang: "ar" | "en" =
    modId === "wiiz-rent"
      ? rentCfg.language.toLowerCase() === "en"
        ? "en"
        : "ar"
      : modId === "wiiz-contractor"
        ? contractorCfg.language.toLowerCase() === "en"
          ? "en"
          : "ar"
        : modId === "wiiz-map"
          ? mapCfg.language.toLowerCase() === "en"
            ? "en"
            : "ar"
          : pandamartCfg.language.toLowerCase() === "en"
            ? "en"
            : "ar";

  const setActiveLang = (language: "ar" | "en") => {
    if (modId === "wiiz-rent") setRentCfg((c) => ({ ...c, language }));
    else if (modId === "wiiz-contractor") setContractorCfg((c) => ({ ...c, language }));
    else if (modId === "wiiz-map") setMapCfg((c) => ({ ...c, language }));
    else setPandamartCfg((c) => ({ ...c, language }));
  };

  const persistCurrentConfig = async () => {
    if (modId === "wiiz-rent") {
      await saveRentSettings({ ...rentCfg, language: activeLang });
    } else if (modId === "wiiz-contractor") {
      await saveContractorSettings({ ...contractorCfg, language: activeLang });
    } else if (modId === "wiiz-map") {
      await saveMapSettings({ ...mapCfg, language: activeLang });
    } else {
      await savePandaMartSettings({ ...pandamartCfg, language: activeLang });
    }
  };

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await persistCurrentConfig();
      showToast(
        "ok",
        isAr ? "تم حفظ الإعدادات وتطبيقها بنجاح." : "Settings saved and applied.",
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
      await persistCurrentConfig();
      await installMod(modId);
      showToast("ok", t("mods.toasts.installed", { name: modDef ? l(modDef.name) : modId }));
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
              {modDef ? l(modDef.name) : modId}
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
          {/* 1. Language switcher (AR / EN) */}
          <SettingRow
            label={isAr ? "لغة المود داخل اللعبة" : "In-game mod language"}
            description={
              isAr
                ? "بدّل بين التعريب الكامل أو الإنجليزية الأصلية في أي وقت."
                : "Switch between full Arabic and original English at any time."
            }
            control={
              <Segmented<"ar" | "en">
                ariaLabel="language"
                value={activeLang}
                onChange={setActiveLang}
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
              <span>{isAr ? "دليل التحكم بيد السوني" : "PlayStation Controller Guide"}</span>
            </div>

            {modId === "wiiz-rent" && (
              <div className="space-y-2.5 text-[12px]">
                <GuideRow label={isAr ? "فتح تطبيق العقارات" : "Open Rent App"}>
                  <PsDpadIcon highlight="up" />
                  <span className="text-[11px] font-bold text-fg-faint">→</span>
                  <span className="rounded border border-amber-400/35 bg-amber-400/12 px-1.5 py-0.5 text-[10.5px] font-extrabold text-amber-300">
                    {activeLang === "ar" ? "العقارات" : "Rent"}
                  </span>
                </GuideRow>
                <GuideRow label={isAr ? "التنقل في القوائم والتبويبات" : "Navigate lists & tabs"}>
                  <PsDpadIcon highlight="all" />
                </GuideRow>
                <GuideRow label={isAr ? "فتح / شراء / بيع / تحديد مسار" : "Open / Buy / Sell / GPS"}>
                  <PsFaceIcon symbol="square" />
                </GuideRow>
                <GuideRow label={isAr ? "رجوع أو إغلاق التطبيق" : "Back or close app"}>
                  <PsFaceIcon symbol="circle" />
                </GuideRow>
              </div>
            )}

            {modId === "wiiz-contractor" && (
              <div className="space-y-2.5 text-[12px]">
                <GuideRow label={isAr ? "فتح تطبيق فانتوم" : "Open Phantom App"}>
                  <PsDpadIcon highlight="up" />
                  <span className="text-[11px] font-bold text-fg-faint">→</span>
                  <span className="rounded border border-violet-400/35 bg-violet-400/12 px-1.5 py-0.5 text-[10.5px] font-extrabold text-violet-300">
                    {activeLang === "ar" ? "فانتوم" : "Phantom"}
                  </span>
                </GuideRow>
                <GuideRow label={isAr ? "تنقل وتأكيد داخل التطبيق" : "Navigate & confirm"}>
                  <PsDpadIcon highlight="all" />
                  <span className="text-[11px] font-bold text-fg-faint">/</span>
                  <PsFaceIcon symbol="cross" />
                  <PsFaceIcon symbol="circle" />
                </GuideRow>
                <GuideRow label={isAr ? "اغتيال صامت / أخذ تنكّر" : "Assassinate / Take disguise"}>
                  <PsFaceIcon symbol="triangle" />
                </GuideRow>
                <GuideRow label={isAr ? "تبديل / خلع التنكّر (ضغط مطوّل)" : "Toggle disguise (Hold)"}>
                  <PsStickIcon label="L3" />
                  <span className="text-[11px] font-bold text-fg-muted">+</span>
                  <PsStickIcon label="R3" />
                </GuideRow>
              </div>
            )}

            {modId === "wiiz-pandamart" && (
              <div className="space-y-2.5 text-[12px]">
                <GuideRow label={isAr ? "فتح تطبيق حراج / ايكيا" : "Open Haraj / IKEA"}>
                  <PsDpadIcon highlight="up" />
                  <span className="text-[11px] font-bold text-fg-faint">→</span>
                  <span className="rounded border border-sky-400/40 bg-sky-500/15 px-1.5 py-0.5 text-[10.5px] font-extrabold text-sky-300">
                    {activeLang === "ar" ? "حراج / ايكيا" : "Haraj / IKEA"}
                  </span>
                </GuideRow>
                <GuideRow label={isAr ? "التصفح بين التبويبات" : "Switch store tabs"}>
                  <PsShoulderIcon label="L1" />
                  <span className="text-[11px] font-bold text-fg-faint">/</span>
                  <PsShoulderIcon label="R1" />
                </GuideRow>
                <GuideRow label={isAr ? "شراء / تأكيد" : "Buy / Confirm"}>
                  <PsFaceIcon symbol="cross" />
                </GuideRow>
                <GuideRow label={isAr ? "رجوع / إغلاق" : "Back / Close"}>
                  <PsFaceIcon symbol="circle" />
                </GuideRow>
                <GuideRow label={isAr ? "دخول المنازل والتفاعل مع الأثاث (مطوّل)" : "Enter homes & furniture (Hold)"}>
                  <PsFaceIcon symbol="triangle" />
                </GuideRow>
              </div>
            )}

            {modId === "wiiz-map" && (
              <div className="space-y-2.5 text-[12px]">
                <GuideRow label={isAr ? "فتح تطبيق الخريطة التفاعلية من الجوال" : "Open Interactive Map phone app"}>
                  <PsDpadIcon highlight="up" />
                  <span className="text-[11px] font-bold text-fg-faint">→</span>
                  <span className="rounded border border-orange-400/45 bg-orange-400/12 px-2 py-0.5 text-[10.5px] font-extrabold text-orange-300">
                    {activeLang === "ar" ? "الخريطة" : "Map"}
                  </span>
                </GuideRow>
                <GuideRow label={isAr ? "إظهار / إخفاء أي فئة بأيقونتها الحقيقية" : "Toggle any category with its real icon"}>
                  <PsFaceIcon symbol="cross" />
                </GuideRow>
                <GuideRow label={isAr ? "تحديد GPS لأقرب عنصر متبقٍ" : "Set GPS to nearest uncollected"}>
                  <PsFaceIcon symbol="triangle" />
                </GuideRow>
                <GuideRow label={isAr ? "تغيير نطاق المسافة" : "Cycle distance range"}>
                  <PsFaceIcon symbol="square" />
                </GuideRow>
                <GuideRow label={isAr ? "رجوع أو إغلاق القائمة" : "Back or close panel"}>
                  <PsFaceIcon symbol="circle" />
                </GuideRow>
              </div>
            )}
          </div>

          {/* 3. Mod-specific Options */}
          {modId === "wiiz-rent" && (
            <div className="space-y-4 border-t border-line/70 pt-4">
              <SettingRow
                label={isAr ? "استيلاء العصابات على المحلات" : "Gang takeovers"}
                description={
                  isAr
                    ? "تسمح للعصابات بالاستيلاء على محلاتك لتستعيدها وتغنم منها."
                    : "Allow rival gangs to raid businesses so you can reclaim & loot them."
                }
                control={
                  <Toggle
                    checked={rentCfg.gangTakeovers}
                    onChange={(gangTakeovers) => setRentCfg((c) => ({ ...c, gangTakeovers }))}
                    label="Gang takeovers"
                  />
                }
              />

              <SettingRow
                label={isAr ? "مضاعف الإيجار اليومي" : "Daily rent multiplier"}
                description={
                  isAr
                    ? "تحكّم في سرعة جمع الأرباح اليومية من عقاراتك."
                    : "Scale daily passive income collected from your owned properties."
                }
                control={
                  <Segmented<string>
                    ariaLabel="rent multiplier"
                    value={String(rentCfg.rentMultiplier)}
                    onChange={(v) => setRentCfg((c) => ({ ...c, rentMultiplier: Number(v) }))}
                    options={[
                      { value: "1", label: "1x" },
                      { value: "1.5", label: "1.5x" },
                      { value: "2", label: "2x" },
                      { value: "3", label: "3x" },
                    ]}
                  />
                }
              />

              <SettingRow
                label={isAr ? "محرر العقارات (Shift+F8)" : "Property editor (Shift+F8)"}
                description={
                  isAr
                    ? "مُغلق افتراضياً لحماية زر F8 الخاص بمود السيارات."
                    : "Disabled by default to prevent any overlap with Wiiz Cars."
                }
                control={
                  <Toggle
                    checked={rentCfg.editorEnabled}
                    onChange={(editorEnabled) => setRentCfg((c) => ({ ...c, editorEnabled }))}
                    label="Property editor"
                  />
                }
              />
            </div>
          )}

          {modId === "wiiz-contractor" && (
            <div className="space-y-4 border-t border-line/70 pt-4">
              <SettingRow
                label={isAr ? "شريط متابعة العقد على الشاشة" : "Active contract HUD tracker"}
                description={
                  isAr
                    ? "يعرض الهدف وتحدي المكافأة والوقت مباشرة أثناء المهمة."
                    : "Shows your active target, stealth bonus, and status on screen."
                }
                control={
                  <Toggle
                    checked={contractorCfg.hudEnabled}
                    onChange={(hudEnabled) => setContractorCfg((c) => ({ ...c, hudEnabled }))}
                    label="HUD tracker"
                  />
                }
              />

              <SettingRow
                label={isAr ? "تحويل المكافآت لحساب BuckMe" : "Send payouts to BuckMe"}
                description={
                  isAr
                    ? "إيداع أرباح العقود تلقائياً في حسابك البنكي بدلاً من الكاش."
                    : "Deposit contract payouts straight into your BuckMe balance."
                }
                control={
                  <Toggle
                    checked={contractorCfg.payToBuckme}
                    onChange={(payToBuckme) => setContractorCfg((c) => ({ ...c, payToBuckme }))}
                    label="Pay to BuckMe"
                  />
                }
              />

              <SettingRow
                label={isAr ? "مسار GPS تلقائي للهدف" : "Auto GPS route to target"}
                description={
                  isAr
                    ? "يرسم مساراً على الخريطة تلقائياً عند قبول العقد."
                    : "Automatically sets a GPS route when accepting a contract."
                }
                control={
                  <Toggle
                    checked={contractorCfg.gpsRoute}
                    onChange={(gpsRoute) => setContractorCfg((c) => ({ ...c, gpsRoute }))}
                    label="GPS route"
                  />
                }
              />

              <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3">
                <div className="text-[12.5px] font-semibold text-fg">
                  {isAr ? "زر الفتح السريع بالكيبورد" : "Keyboard quick-open key"}
                </div>
                <p className="text-[11px] text-fg-muted">
                  {isAr
                    ? "لفتح تطبيق فانتوم مباشرة بالكيبورد بدون تعارض مع F4."
                    : "Opens the Phantom app directly without clashing with F4."}
                </p>
                <KeyPickerPills
                  value={contractorCfg.keyAnywhere}
                  options={CONTRACTOR_KEYS}
                  reservedKeys={[menuKeyInUse, "INSERT", "F8"]}
                  onChange={(keyAnywhere) => setContractorCfg((c) => ({ ...c, keyAnywhere }))}
                />
              </div>
            </div>
          )}

          {modId === "wiiz-pandamart" && (
            <div className="rounded-lg border border-line/70 bg-well/45 px-3.5 py-3 text-[12px] leading-relaxed text-fg-muted">
              {isAr
                ? "يدعم حراج وايكيا التبديل الفوري بين العربية والإنجليزية عبر الكتالوج المدمج، ويعمل بالكامل مع جميع مودات Wiiz بدون أي تعارض في الأزرار أو الملفات."
                : "Haraj & IKEA support instant Arabic & English catalog switching and run alongside all other Wiiz mods with zero hotkey or file conflicts."}
            </div>
          )}

          {modId === "wiiz-map" && (
            <div className="space-y-4 border-t border-line/70 pt-4">
              <SettingRow
                label={isAr ? "نطاق إظهار المواقع حول اللاعب" : "Display range around player"}
                description={
                  isAr
                    ? "عرض أقرب المواقع في كل الخريطة أو حصرها بمسافة محددة حولك."
                    : "Show closest spots across the map or limit to a radius around you."
                }
                control={
                  <Segmented<string>
                    ariaLabel="map range"
                    value={String(mapCfg.rangeM)}
                    onChange={(v) => setMapCfg((c) => ({ ...c, rangeM: Number(v) }))}
                    options={[
                      { value: "0", label: isAr ? "الكل" : "All" },
                      { value: "3000", label: isAr ? "3 كم" : "3km" },
                      { value: "1500", label: isAr ? "1.5 كم" : "1.5km" },
                      { value: "500", label: isAr ? "500 م" : "500m" },
                    ]}
                  />
                }
              />

              <SettingRow
                label={isAr ? "إخفاء العناصر التي جمعتها تلقائياً" : "Auto-hide collected items"}
                description={
                  isAr
                    ? "تختفي الأيقونة تلقائياً من الخريطة بمجرد جمعها ويتم حفظ التقدم."
                    : "Automatically hides pins once collected and saves progress across restarts."
                }
                control={
                  <Toggle
                    checked={mapCfg.hideFound}
                    onChange={(hideFound) => setMapCfg((c) => ({ ...c, hideFound }))}
                    label="Hide found"
                  />
                }
              />

              <div className="space-y-2 rounded-lg border border-line/70 bg-well/45 p-3">
                <div className="text-[12.5px] font-semibold text-fg">
                  {isAr ? "زر التسجيل اليدوي عند الاقتراب" : "Manual mark key when nearby"}
                </div>
                <p className="text-[11px] text-fg-muted">
                  {isAr
                    ? "المقتنيات تُسجَّل تلقائياً عند الوقوف عندها، وهذا الزر لتسجيل الأسرار والقفزات يدوياً."
                    : "Collectibles auto-track on pickup; use this key to manually mark secrets or jumps."}
                </p>
                <KeyPickerPills
                  value={mapCfg.keyMark}
                  options={MAP_MARK_KEYS}
                  reservedKeys={[menuKeyInUse, "INSERT", "F6"]}
                  onChange={(keyMark) => setMapCfg((c) => ({ ...c, keyMark }))}
                />
              </div>
            </div>
          )}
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

