import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Download, Eye, FilePlus2, Save, Trash2, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { hasBackend } from "@/core/backend";
import { useAppStore } from "@/store/app";
import { useSettings } from "@/store/settings";
import type { LocalizationConfig, LocalizationSections } from "@/core/types";
import { FontPreviewModal } from "./FontPreviewModal";
import { cn } from "@/lib/cn";

const ALL_SECTIONS_ON: LocalizationSections = {
  dialogues: true,
  street: true,
  missions: true,
  ui: true,
  vehicles: true,
  weapons: true,
  clothing: true,
  phone: true,
};

const STORY_MISSIONS_PHONE_SECTIONS: LocalizationSections = {
  dialogues: true,
  street: true,
  missions: true,
  ui: false,
  vehicles: false,
  weapons: false,
  clothing: false,
  phone: true,
};

const DIALOGUES_ONLY_SECTIONS: LocalizationSections = {
  dialogues: true,
  street: true,
  missions: false,
  ui: false,
  vehicles: false,
  weapons: false,
  clothing: false,
  phone: false,
};

const DEFAULT_CFG: LocalizationConfig = {
  scope: "full",
  fontId: "almarai",
  mode: "hook",
  includeXx: false,
  rebuildSource: false,
  sections: { ...ALL_SECTIONS_ON },
};

const SECTION_ITEMS: Array<{
  key: keyof LocalizationSections;
  titleAr: string;
  descAr: string;
  titleEn: string;
  descEn: string;
}> = [
  {
    key: "dialogues",
    titleAr: "الحوارات",
    descAr: "القصة والمكالمات والترجمة تحت الشاشة",
    titleEn: "Dialogues",
    descEn: "Story, calls & on-screen subtitles",
  },
  {
    key: "street",
    titleAr: "كلام الشارع",
    descAr: "المارة والشرطة والعصابات",
    titleEn: "Street Talk",
    descEn: "Pedestrians, police & gangs",
  },
  {
    key: "missions",
    titleAr: "المهمات والتعليمات",
    descAr: "الأهداف والشروحات وأزرار التنفيذ",
    titleEn: "Missions & Prompts",
    descEn: "Objectives, tips & action prompts",
  },
  {
    key: "ui",
    titleAr: "الواجهة والقوائم",
    descAr: "الإعدادات والخريطة والإحصائيات",
    titleEn: "UI & Menus",
    descEn: "Settings, map, menus & stats",
  },
  {
    key: "vehicles",
    titleAr: "السيارات",
    descAr: "الأسماء والأوصاف والتعديلات",
    titleEn: "Vehicles",
    descEn: "Names, descriptions & tuning",
  },
  {
    key: "weapons",
    titleAr: "الأسلحة",
    descAr: "الأسماء والأوصاف والملحقات",
    titleEn: "Weapons",
    descEn: "Names, descriptions & attachments",
  },
  {
    key: "clothing",
    titleAr: "الملابس والأغراض",
    descAr: "الملابس والأكل والمقتنيات",
    titleEn: "Clothes & Items",
    descEn: "Wardrobe, food & collectibles",
  },
  {
    key: "phone",
    titleAr: "الجوال والسوشل",
    descAr: "الرسائل والتطبيقات والمنشورات",
    titleEn: "Phone & Social",
    descEn: "Texts, apps & social posts",
  },
];

export function LocalizationDrawer({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useTranslation();
  const locale = useSettings((s) => s.locale);
  const isAr = locale === "ar";

  const port = useAppStore((s) => s.port);
  const loc = useAppStore((s) => s.localization);
  const fonts = useAppStore((s) => s.fonts);
  const busyModId = useAppStore((s) => s.busyModId);
  const progress = useAppStore((s) => s.progress);
  const installLocalization = useAppStore((s) => s.installLocalization);
  const customizeLocalization = useAppStore((s) => s.customizeLocalization);
  const uninstallLocalization = useAppStore((s) => s.uninstallLocalization);
  const importCustomArabicFont = useAppStore((s) => s.importCustomArabicFont);
  const showToast = useAppStore((s) => s.showToast);

  const [cfg, setCfg] = useState<LocalizationConfig>(DEFAULT_CFG);
  const [previewOpen, setPreviewOpen] = useState(false);

  useEffect(() => {
    if (open && loc?.config) {
      const validFont = fonts.some((f) => f.id === loc.config.fontId) ? loc.config.fontId : "almarai";
      const legacyDlg = loc.config.scope === "dialogue";
      const sections: LocalizationSections = legacyDlg
        ? { ...DIALOGUES_ONLY_SECTIONS }
        : { ...ALL_SECTIONS_ON, ...(loc.config.sections ?? {}) };
      setCfg({
        ...DEFAULT_CFG,
        ...loc.config,
        scope: legacyDlg ? "custom" : loc.config.scope,
        fontId: validFont,
        mode: "hook",
        sections,
      });
    }
  }, [open, loc?.config, fonts]);

  if (!open) return null;

  const isInstalled = loc?.status === "installed" || loc?.status === "update_available";
  const isBusy = busyModId === "wiiz-localization";
  const selectedFont = fonts.find((f) => f.id === cfg.fontId) ?? fonts[0];
  const previewFamily = `"${selectedFont.previewFamily}", "IBM Plex Sans Arabic", Tahoma, sans-serif`;
  const sections = cfg.sections ?? ALL_SECTIONS_ON;
  const enabledCount = Object.values(sections).filter(Boolean).length;
  const isCustomMode = cfg.scope === "custom";

  const updateSection = (key: keyof LocalizationSections, arabic: boolean) => {
    const next = { ...sections, [key]: arabic };
    setCfg({ ...cfg, scope: "custom", sections: next });
  };

  const handleSave = async () => {
    try {
      const allOn = Object.values(sections).every(Boolean);
      const finalCfg: LocalizationConfig = {
        ...cfg,
        scope: cfg.scope === "custom" && !allOn ? "custom" : "full",
        sections: cfg.scope === "custom" ? sections : { ...ALL_SECTIONS_ON },
      };
      if (isInstalled) {
        await customizeLocalization(finalCfg);
        showToast("ok", t("localization.toasts.customized"));
      } else {
        await installLocalization(finalCfg);
        showToast("ok", t("localization.toasts.installed"));
      }
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleUninstall = async () => {
    try {
      await uninstallLocalization();
      showToast("ok", t("localization.toasts.uninstalled"));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const handleImportFont = async () => {
    try {
      const updated = await importCustomArabicFont();
      if (updated && updated.length > 0) {
        const newest = updated[updated.length - 1];
        setCfg((c) => ({ ...c, fontId: newest.id }));
        showToast("ok", t("localization.toasts.fontImported", { name: newest.nameEn }));
      }
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/60 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[540px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">{t("localization.drawer.title")}</h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">
              {t("localization.drawer.subtitle")}
            </p>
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
        <div className="scroll-area flex-1 space-y-5 px-6 py-5">
          {/* 1. Scope Switch: Full Game vs Custom 8 Sections */}
          <div>
            <div className="mb-2 flex items-center justify-between gap-2">
              <span className="text-[12.5px] font-bold text-fg">{t("localization.scope.label")}</span>
              {isCustomMode && (
                <span className="rounded-full border border-accent/30 bg-accent/12 px-2 py-0.5 text-[10.5px] font-bold text-accent">
                  {isAr ? `${enabledCount} من 8 أقسام بالعربي` : `${enabledCount} of 8 sections in Arabic`}
                </span>
              )}
            </div>

            <div className="grid grid-cols-2 gap-2.5">
              <button
                type="button"
                onClick={() => setCfg({ ...cfg, scope: "full", sections: { ...ALL_SECTIONS_ON } })}
                className={cn(
                  "flex flex-col rounded-xl border p-3 text-start transition-all",
                  !isCustomMode
                    ? "border-accent bg-accent/12 shadow-[0_0_0_1px_rgba(232,123,38,0.2)]"
                    : "border-line bg-raised/70 hover:border-fg-faint hover:bg-raised",
                )}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[13px] font-bold text-fg">{t("localization.scope.full")}</span>
                  {!isCustomMode && <Check size={14} strokeWidth={2.6} className="shrink-0 text-accent" />}
                </div>
                <span className="mt-1 text-[11px] font-medium leading-snug text-fg-muted">
                  {t("localization.scope.fullDesc")}
                </span>
              </button>

              <button
                type="button"
                onClick={() => setCfg({ ...cfg, scope: "custom", sections })}
                className={cn(
                  "flex flex-col rounded-xl border p-3 text-start transition-all",
                  isCustomMode
                    ? "border-accent bg-accent/12 shadow-[0_0_0_1px_rgba(232,123,38,0.2)]"
                    : "border-line bg-raised/70 hover:border-fg-faint hover:bg-raised",
                )}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[13px] font-bold text-fg">{t("localization.scope.custom")}</span>
                  {isCustomMode && <Check size={14} strokeWidth={2.6} className="shrink-0 text-accent" />}
                </div>
                <span className="mt-1 text-[11px] font-medium leading-snug text-fg-muted">
                  {t("localization.scope.customDesc")}
                </span>
              </button>
            </div>

            {/* 8 Per-Section Arabic/English Controls */}
            {isCustomMode && (
              <div className="mt-3 rounded-xl border border-line/85 bg-well/55 p-3.5">
                <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                  <span className="text-[11px] font-medium text-fg-muted">
                    {isAr
                      ? "اختر لكل قسم، واللي تخليه «إنجليزي» يبقى مثل اللعبة الأصلية:"
                      : "Pick Arabic or English per section (English keeps original text):"}
                  </span>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => setCfg({ ...cfg, scope: "custom", sections: { ...STORY_MISSIONS_PHONE_SECTIONS } })}
                      className="rounded-md border border-line bg-raised px-2 py-0.5 text-[10.5px] font-bold text-fg-soft transition-colors hover:border-accent/60 hover:text-fg"
                    >
                      {isAr ? "الحوارات والمهمات والجوال" : "Story + Missions + Phone"}
                    </button>
                    <button
                      type="button"
                      onClick={() => setCfg({ ...cfg, scope: "custom", sections: { ...DIALOGUES_ONLY_SECTIONS } })}
                      className="rounded-md border border-line bg-raised px-2 py-0.5 text-[10.5px] font-bold text-fg-soft transition-colors hover:border-accent/60 hover:text-fg"
                    >
                      {isAr ? "الحوارات فقط" : "Dialogues only"}
                    </button>
                  </div>
                </div>

                <div className="divide-y divide-line/55">
                  {SECTION_ITEMS.map((item) => {
                    const isSecAr = sections[item.key];
                    return (
                      <div key={item.key} className="flex items-center justify-between gap-3 py-2 first:pt-0.5 last:pb-0.5">
                        <div className="min-w-0">
                          <div className="text-[12.5px] font-bold text-fg">
                            {isAr ? item.titleAr : item.titleEn}
                          </div>
                          <div className="text-[11px] font-medium text-fg-muted">
                            {isAr ? item.descAr : item.descEn}
                          </div>
                        </div>

                        <div className="inline-flex shrink-0 items-center rounded-lg border border-line bg-raised p-0.5">
                          <button
                            type="button"
                            onClick={() => updateSection(item.key, true)}
                            className={cn(
                              "rounded-md px-2.5 py-1 text-[11px] font-bold transition-colors",
                              isSecAr
                                ? "bg-accent text-accent-ink shadow-sm"
                                : "text-fg-muted hover:text-fg",
                            )}
                          >
                            {isAr ? "عربي" : "Arabic"}
                          </button>
                          <button
                            type="button"
                            onClick={() => updateSection(item.key, false)}
                            className={cn(
                              "rounded-md px-2.5 py-1 text-[11px] font-bold transition-colors",
                              !isSecAr
                                ? "bg-fg text-shell shadow-sm"
                                : "text-fg-muted hover:text-fg",
                            )}
                          >
                            {isAr ? "إنجليزي" : "English"}
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </div>

                {enabledCount === 0 && (
                  <p className="mt-2 text-[11px] font-semibold text-warn">
                    {isAr
                      ? "اختر قسماً واحداً على الأقل بالعربي ليظهر التعريب داخل اللعبة."
                      : "Enable at least one Arabic section so localization is active in-game."}
                  </p>
                )}
              </div>
            )}
          </div>

          {/* 2. Arabic Font Picker */}
          <div>
            <div className="mb-2 flex items-center justify-between">
              <span className="text-[12.5px] font-bold text-fg">{t("localization.fonts.label")}</span>
              <div className="flex items-center gap-1">
                <button
                  type="button"
                  onClick={() => setPreviewOpen(true)}
                  className="inline-flex h-7 items-center gap-1.5 rounded-md px-2 text-[12px] font-semibold text-fg-soft transition-colors hover:bg-raised hover:text-fg"
                >
                  <Eye size={13} />
                  {t("localization.fonts.preview")}
                </button>
                <button
                  type="button"
                  disabled={!hasBackend || isBusy}
                  onClick={() => void handleImportFont()}
                  className="inline-flex h-7 items-center gap-1.5 rounded-md px-2 text-[12px] font-semibold text-fg-soft transition-colors hover:bg-raised hover:text-fg disabled:opacity-40"
                >
                  <FilePlus2 size={13} />
                  {t("localization.fonts.import")}
                </button>
              </div>
            </div>

            <div className="grid grid-cols-2 gap-2">
              {fonts.map((f) => {
                const active = cfg.fontId === f.id;
                return (
                  <button
                    key={f.id}
                    type="button"
                    onClick={() => setCfg({ ...cfg, fontId: f.id })}
                    className={cn(
                      "flex items-center justify-between gap-2 rounded-xl border px-3 py-2 text-start transition-all",
                      active
                        ? "border-accent bg-accent/12 shadow-[0_0_0_1px_rgba(232,123,38,0.2)]"
                        : "border-line bg-raised/70 hover:border-fg-faint hover:bg-raised",
                    )}
                  >
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-[12.5px] font-bold text-fg">
                        {isAr ? f.nameAr : f.nameEn}
                      </span>
                      <span className="mt-0.5 block truncate text-[10.5px] font-medium text-fg-muted">
                        {isAr ? f.styleAr : f.styleEn}
                      </span>
                    </span>
                    {active && <Check size={14} strokeWidth={2.6} className="shrink-0 text-accent" />}
                  </button>
                );
              })}
            </div>

            {/* Instant real preview of the selected font */}
            {selectedFont.builtIn ? (
              <div className="mt-2.5 overflow-hidden rounded-xl border border-line bg-[#12151f] px-3 py-2">
                <img
                  src={`/font-previews/${selectedFont.id}.png`}
                  alt={isAr ? selectedFont.nameAr : selectedFont.nameEn}
                  className="ms-auto block h-auto max-h-[76px] w-full object-contain object-right"
                  draggable={false}
                />
              </div>
            ) : (
              <div
                dir="rtl"
                style={{ fontFamily: previewFamily }}
                className="mt-2.5 rounded-xl border border-line bg-well p-3.5"
              >
                <div className="text-[14px] font-bold text-fg">
                  القائمة الرئيسية &nbsp;•&nbsp; الخريطة &nbsp;•&nbsp; الإعدادات
                </div>
                <div className="mt-1.5 text-[13.5px] font-semibold text-[#f4c44e]">
                  جيسون: لنخرج من هنا قبل أن يصلوا إلى الشاطئ!
                </div>
              </div>
            )}
          </div>

          {/* Live progress bar */}
          {isBusy && progress && progress.modId === "wiiz-localization" && (
            <div>
              <div className="mb-1 flex items-center justify-between text-[12px] font-semibold text-fg-soft">
                <span>{t("localization.installingProgress")}</span>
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

        {/* Footer */}
        <div className="flex items-center justify-between gap-2 border-t border-line px-6 py-3.5">
          <div>
            {isInstalled && (
              <Button
                variant="ghost"
                icon={<Trash2 size={14} />}
                disabled={isBusy || !hasBackend}
                onClick={() => void handleUninstall()}
                className="hover:text-danger"
              >
                {t("localization.actions.remove")}
              </Button>
            )}
          </div>

          <div className="flex items-center gap-2">
            <Button variant="ghost" onClick={onClose} disabled={isBusy}>
              {t("common.cancel")}
            </Button>
            <Button
              variant="primary"
              icon={isInstalled ? <Save size={14} strokeWidth={2.2} /> : <Download size={14} strokeWidth={2.2} />}
              disabled={isBusy || !hasBackend || !port?.valid || (isCustomMode && enabledCount === 0)}
              onClick={() => void handleSave()}
            >
              {isBusy
                ? t("mods.status.installing")
                : loc?.status === "update_available"
                  ? t("mods.actions.update")
                  : isInstalled
                    ? t("localization.actions.applyChanges")
                    : t("mods.actions.install")}
            </Button>
          </div>
        </div>
      </div>

      <FontPreviewModal
        open={previewOpen}
        fonts={fonts}
        initialFontId={cfg.fontId}
        onSelect={(fontId) => setCfg((c) => ({ ...c, fontId }))}
        onClose={() => setPreviewOpen(false)}
      />
    </div>
  );
}
