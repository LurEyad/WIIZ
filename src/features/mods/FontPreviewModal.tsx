import { useTranslation } from "react-i18next";
import { Check, X } from "lucide-react";
import { useSettings } from "@/store/settings";
import type { ArabicFontOption } from "@/core/types";
import { cn } from "@/lib/cn";

/**
 * Simple, clean font comparison modal — click any font card to select it immediately.
 */
export function FontPreviewModal({
  open,
  fonts,
  initialFontId,
  onSelect,
  onClose,
}: {
  open: boolean;
  fonts: ArabicFontOption[];
  initialFontId: string;
  onSelect: (fontId: string) => void;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const locale = useSettings((s) => s.locale);

  if (!open) return null;

  return (
    <div
      onClick={onClose}
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-6 backdrop-blur-sm"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="flex max-h-[600px] w-full max-w-[680px] flex-col overflow-hidden rounded-2xl border border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]"
      >
        <div className="flex items-center justify-between border-b border-line px-6 py-4">
          <h2 className="text-[17px] font-bold text-fg">{t("localization.preview.title")}</h2>
          <button
            type="button"
            onClick={onClose}
            aria-label={t("common.close")}
            className="grid size-8 place-items-center rounded-lg text-fg-muted transition-colors hover:bg-raised hover:text-fg"
          >
            <X size={16} />
          </button>
        </div>

        <div className="scroll-area flex flex-col gap-2.5 p-5">
          {fonts.map((f) => {
            const active = f.id === initialFontId;
            const fam = `"${f.previewFamily}", "IBM Plex Sans Arabic", Tahoma, sans-serif`;
            return (
              <button
                key={f.id}
                type="button"
                onClick={() => {
                  onSelect(f.id);
                  onClose();
                }}
                className={cn(
                  "flex flex-col gap-2 rounded-xl border p-4 text-start transition-all",
                  active
                    ? "border-accent bg-accent/10 shadow-[0_0_0_1px_rgba(232,123,38,0.2)]"
                    : "border-line bg-raised/70 hover:border-fg-faint hover:bg-raised",
                )}
              >
                <div className="flex items-center justify-between gap-3">
                  <span className="text-[13.5px] font-bold text-fg">
                    {locale === "ar" ? f.nameAr : f.nameEn}
                  </span>
                  {active && (
                    <span className="inline-flex items-center gap-1 rounded-full bg-accent px-2.5 py-0.5 text-[11px] font-bold text-accent-ink">
                      <Check size={12} strokeWidth={2.6} />
                      {t("settings.selected")}
                    </span>
                  )}
                </div>

                {f.builtIn ? (
                  <div className="w-full overflow-hidden rounded-lg border border-line/60 bg-[#12151f] px-3 py-2">
                    <img
                      src={`/font-previews/${f.id}.png`}
                      alt={locale === "ar" ? f.nameAr : f.nameEn}
                      className="ms-auto block h-auto max-h-[82px] w-full object-contain object-right"
                      draggable={false}
                    />
                  </div>
                ) : (
                  <div dir="rtl" style={{ fontFamily: fam }} className="rounded-lg bg-well px-4 py-2.5">
                    <div className="text-[15.5px] font-bold text-fg">
                      القائمة الرئيسية &nbsp;•&nbsp; بدء المهمة &nbsp;•&nbsp; الخريطة &nbsp;•&nbsp; الإعدادات
                    </div>
                    <div className="mt-1.5 text-[15px] font-semibold text-[#f4c44e]">
                      لوسيا: علينا التحرك بسرعة قبل وصول الشرطة إلى شواطئ ليونيدا! (100%)
                    </div>
                  </div>
                )}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}
