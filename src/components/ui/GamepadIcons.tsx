import { useTranslation } from "react-i18next";

/**
 * Crisp keyboard keycap + PlayStation R1 & D-Pad Left icons with clear
 * "Keyboard" / "Controller" labels underneath each control.
 */
export function OpenMenuShortcut({ openKey = "F4" }: { openKey?: string }) {
  const { t } = useTranslation();

  return (
    <div dir="ltr" className="inline-flex items-start gap-3">
      {/* Keyboard keycap + label */}
      <div className="flex flex-col items-center">
        <span className="inline-flex h-[24px] min-w-[34px] items-center justify-center rounded-[5px] border border-fg-faint/80 bg-well px-2 text-[12px] font-extrabold tracking-wide text-fg shadow-[inset_0_-2px_0_rgba(255,255,255,0.06)]">
          {openKey}
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {t("mods.shortcutKeyboard")}
        </span>
      </div>

      <span className="mt-0.5 text-[12px] font-bold text-fg-faint">/</span>

      {/* PlayStation R1 shoulder button + D-Pad Left + label */}
      <div className="flex flex-col items-center">
        <span className="inline-flex h-[24px] items-center gap-1.5">
          <PsShoulderIcon label="R1" />
          <span className="text-[11px] font-bold text-fg-muted">+</span>
          <PsDpadIcon highlight="left" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {t("mods.shortcutController")}
        </span>
      </div>
    </div>
  );
}

/**
 * Hero control strip for Black Market using crisp PlayStation icons
 * (matching OpenMenuShortcut style).
 */
export function HustlingHeroControls() {
  const { t, i18n } = useTranslation();
  const isAr = i18n.language === "ar";

  return (
    <div className="flex flex-wrap items-start gap-5">
      {/* Open Phone -> Black Market */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsDpadIcon highlight="up" />
          <span className="text-[11px] font-bold text-fg-muted">→</span>
          <span className="inline-flex h-[22px] items-center rounded-[5px] border border-emerald-400/40 bg-emerald-400/12 px-2 text-[11px] font-extrabold tracking-wide text-emerald-300">
            {isAr ? "بلاك ماركت" : "Black Market"}
          </span>
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {t("hustling.heroControls.openApp")}
        </span>
      </div>

      {/* Accept / Hand Over: L1 + Cross */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsShoulderIcon label="L1" />
          <span className="text-[11px] font-bold text-fg-muted">+</span>
          <PsFaceIcon symbol="cross" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {t("hustling.heroControls.accept")}
        </span>
      </div>

      {/* Plug / Sell / Crew: L2 + Triangle */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsTriggerIcon label="L2" />
          <span className="text-[11px] font-bold text-fg-muted">+</span>
          <PsFaceIcon symbol="triangle" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {t("hustling.heroControls.interact")}
        </span>
      </div>
    </div>
  );
}

/** Hero control strip for Rent Mod */
export function RentHeroControls({ locale }: { locale: "ar" | "en" }) {
  const isAr = locale === "ar";
  return (
    <div className="flex flex-wrap items-start gap-5">
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsDpadIcon highlight="up" />
          <span className="text-[11px] font-bold text-fg-muted">→</span>
          <span className="inline-flex h-[22px] items-center rounded-[5px] border border-amber-400/40 bg-amber-400/12 px-2 text-[11px] font-extrabold text-amber-300">
            {isAr ? "العقارات" : "Rent"}
          </span>
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "تطبيق الجوال" : "Phone app"}
        </span>
      </div>
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="square" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "شراء / اختيار" : "Buy / Select"}
        </span>
      </div>
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="circle" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "رجوع / إغلاق" : "Back / Close"}
        </span>
      </div>
    </div>
  );
}

/** Hero control strip for The Contractor */
export function ContractorHeroControls({ locale }: { locale: "ar" | "en" }) {
  const isAr = locale === "ar";
  return (
    <div className="flex flex-wrap items-start gap-5">
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsDpadIcon highlight="up" />
          <span className="text-[11px] font-bold text-fg-muted">→</span>
          <span className="inline-flex h-[22px] items-center rounded-[5px] border border-violet-400/40 bg-violet-400/12 px-2 text-[11px] font-extrabold text-violet-300">
            {isAr ? "فانتوم" : "Phantom"}
          </span>
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "تطبيق العقود" : "Contracts app"}
        </span>
      </div>
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="triangle" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "اغتيال / تنكّر" : "Kill / Disguise"}
        </span>
      </div>
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsStickIcon label="L3" />
          <span className="text-[11px] font-bold text-fg-muted">+</span>
          <PsStickIcon label="R3" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "تبديل التنكّر" : "Toggle disguise"}
        </span>
      </div>
    </div>
  );
}

/** Hero control strip for PandaMart */
export function PandaMartHeroControls({ locale }: { locale: "ar" | "en" }) {
  const isAr = locale === "ar";
  return (
    <div className="flex flex-wrap items-start gap-5">
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsDpadIcon highlight="up" />
          <span className="text-[11px] font-bold text-fg-muted">→</span>
          <span className="inline-flex h-[22px] items-center rounded-[5px] border border-sky-400/45 bg-sky-500/15 px-2 text-[11px] font-extrabold text-sky-300">
            {isAr ? "حراج" : "Haraj"}
          </span>
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "تطبيق المتجر" : "Shop app"}
        </span>
      </div>
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="cross" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "شراء / تحديد" : "Buy / Select"}
        </span>
      </div>
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="triangle" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "دخول / تفاعل" : "Enter / Interact"}
        </span>
      </div>
    </div>
  );
}

/** Hero control strip for Wiiz Police */
export function PoliceHeroControls({
  locale,
  radioKey = "T",
  controllerChord = "l3_r3",
}: {
  locale: "ar" | "en";
  radioKey?: string;
  controllerChord?: string;
}) {
  const isAr = locale === "ar";
  return (
    <div className="flex flex-wrap items-start gap-5">
      {/* Keyboard radio toggle */}
      <div className="flex flex-col items-center">
        <span
          dir="ltr"
          className="inline-flex h-[24px] min-w-[34px] items-center justify-center rounded-[5px] border border-sky-400/45 bg-sky-400/12 px-2 text-[12px] font-extrabold tracking-wide text-sky-300"
        >
          {radioKey}
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "فتح اللاسلكي (كيبورد)" : "Radio (Keyboard)"}
        </span>
      </div>

      {/* PlayStation DualSense radio toggle */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          {controllerChord === "l1_dpad_right" ? (
            <>
              <PsShoulderIcon label="L1" />
              <span className="text-[11px] font-bold text-fg-muted">+</span>
              <PsDpadIcon highlight="right" />
            </>
          ) : controllerChord === "r1_dpad_down" ? (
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
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "اللاسلكي (يد السوني)" : "Radio (Controller)"}
        </span>
      </div>

      {/* Browse & Select */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsDpadIcon highlight="all" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "تنقّل وتحديد" : "Browse & Select"}
        </span>
      </div>
    </div>
  );
}

/** Hero control strip for Wiiz Wardrobe & Characters */
export function CharacterEditorHeroControls({
  locale,
  editorKey = "F6",
  padOpen = "R1+Right",
}: {
  locale: "ar" | "en";
  editorKey?: string;
  padOpen?: string;
}) {
  const isAr = locale === "ar";
  const padUpper = padOpen.trim().toUpperCase();
  const padDisabled = padUpper === "OFF" || padUpper.length === 0;
  return (
    <div className="flex flex-wrap items-start gap-5">
      {/* Keyboard open key */}
      <div className="flex flex-col items-center">
        <span
          dir="ltr"
          className="inline-flex h-[24px] min-w-[34px] items-center justify-center rounded-[5px] border border-orange-400/45 bg-orange-400/12 px-2 text-[12px] font-extrabold tracking-wide text-orange-300"
        >
          {editorKey}
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "فتح (كيبورد)" : "Open (Keyboard)"}
        </span>
      </div>

      {/* PlayStation DualSense open chord */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          {padDisabled ? (
            <span className="inline-flex h-[22px] items-center rounded-[5px] border border-line bg-well px-2 text-[10.5px] font-bold text-fg-muted">
              {isAr ? "معطّل" : "Off"}
            </span>
          ) : padUpper === "R1+RIGHT" || padUpper === "RB+RIGHT" ? (
            <>
              <PsShoulderIcon label="R1" />
              <span className="text-[11px] font-bold text-fg-muted">+</span>
              <PsDpadIcon highlight="right" />
            </>
          ) : padUpper === "L1+RIGHT" || padUpper === "LB+RIGHT" ? (
            <>
              <PsShoulderIcon label="L1" />
              <span className="text-[11px] font-bold text-fg-muted">+</span>
              <PsDpadIcon highlight="right" />
            </>
          ) : padUpper === "R1+DOWN" || padUpper === "RB+DOWN" ? (
            <>
              <PsShoulderIcon label="R1" />
              <span className="text-[11px] font-bold text-fg-muted">+</span>
              <PsDpadIcon highlight="down" />
            </>
          ) : (
            <>
              <span className="inline-flex h-[22px] items-center rounded-[5px] border border-line bg-well px-1.5 text-[10px] font-extrabold text-fg-soft">
                Share
              </span>
              <span className="text-[11px] font-bold text-fg-muted">+</span>
              <PsDpadIcon highlight="down" />
            </>
          )}
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "فتح (يد السوني)" : "Open (Controller)"}
        </span>
      </div>

      {/* Camera Views */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="triangle" />
          <span className="text-[11px] font-bold text-fg-faint">/</span>
          <PsFaceIcon symbol="square" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "زوايا الكاميرا" : "Camera Views"}
        </span>
      </div>
    </div>
  );
}

/** Hero control strip for Wiiz Interactive Map */
export function MapHeroControls({
  locale,
}: {
  locale: "ar" | "en";
  keyOpen?: string;
  keyGps?: string;
  padOpen?: boolean;
}) {
  const isAr = locale === "ar";
  return (
    <div className="flex flex-wrap items-start gap-5">
      {/* Open Phone -> Map app */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsDpadIcon highlight="up" />
          <span className="text-[11px] font-bold text-fg-muted">→</span>
          <span className="inline-flex h-[22px] items-center rounded-[5px] border border-orange-400/45 bg-orange-400/12 px-2 text-[11px] font-extrabold text-orange-300">
            {isAr ? "الخريطة" : "Map"}
          </span>
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "تطبيق الجوال" : "Phone app"}
        </span>
      </div>

      {/* Toggle icons ON/OFF */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="cross" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "إظهار / إخفاء" : "Toggle ON/OFF"}
        </span>
      </div>

      {/* Nearest GPS */}
      <div className="flex flex-col items-center">
        <span dir="ltr" className="inline-flex h-[24px] items-center gap-1.5">
          <PsFaceIcon symbol="triangle" />
        </span>
        <span className="mt-1 text-[10.5px] font-semibold text-fg-muted">
          {isAr ? "أقرب موقع GPS" : "Nearest GPS"}
        </span>
      </div>
    </div>
  );
}

/** PlayStation L3 / R3 analog stick press button */
export function PsStickIcon({ label }: { label: "L3" | "R3" }) {
  return (
    <svg width="24" height="22" viewBox="0 0 24 22" fill="none" aria-label={label}>
      <circle cx="12" cy="11" r="9.5" fill="#0B0B0B" stroke="#736C6B" strokeWidth="1.4" />
      <text
        x="12"
        y="14.3"
        textAnchor="middle"
        fill="#FBF7EB"
        fontSize="8.8"
        fontWeight="800"
        fontFamily="Manrope Variable, Segoe UI, sans-serif"
      >
        {label}
      </text>
    </svg>
  );
}

/** PlayStation L1 / R1 shoulder button silhouette */
export function PsShoulderIcon({ label }: { label: "L1" | "R1" }) {
  const isLeft = label === "L1";
  return (
    <svg width="30" height="22" viewBox="0 0 30 22" fill="none" aria-label={label}>
      <path
        d={
          isLeft
            ? "M27 9.5C27 5.36 23.64 2 19.5 2H6.5C4 2 2 4 2 6.5V16.5C2 18.43 3.57 20 5.5 20H24.5C25.88 20 27 18.88 27 17.5V9.5Z"
            : "M3 9.5C3 5.36 6.36 2 10.5 2H23.5C26 2 28 4 28 6.5V16.5C28 18.43 26.43 20 24.5 20H5.5C4.12 20 3 18.88 3 17.5V9.5Z"
        }
        fill="#0B0B0B"
        stroke="#736C6B"
        strokeWidth="1.4"
      />
      <text
        x="15"
        y="14.5"
        textAnchor="middle"
        fill="#FBF7EB"
        fontSize="9.5"
        fontWeight="800"
        fontFamily="Manrope Variable, Segoe UI, sans-serif"
      >
        {label}
      </text>
    </svg>
  );
}

/** PlayStation L2 / R2 trigger silhouette */
export function PsTriggerIcon({ label }: { label: "L2" | "R2" }) {
  return (
    <svg width="30" height="22" viewBox="0 0 30 22" fill="none" aria-label={label}>
      <path
        d="M5 4C5 2.9 5.9 2 7 2H23C24.1 2 25 2.9 25 4L27 15.5C27.3 17.9 25.4 20 23 20H7C4.6 20 2.7 17.9 3 15.5L5 4Z"
        fill="#0B0B0B"
        stroke="#736C6B"
        strokeWidth="1.4"
      />
      <text
        x="15"
        y="14.5"
        textAnchor="middle"
        fill="#FBF7EB"
        fontSize="9.5"
        fontWeight="800"
        fontFamily="Manrope Variable, Segoe UI, sans-serif"
      >
        {label}
      </text>
    </svg>
  );
}

/** PlayStation DualSense face button icon (Cross, Circle, Square, Triangle) */
export function PsFaceIcon({ symbol }: { symbol: "cross" | "circle" | "square" | "triangle" }) {
  return (
    <svg width="22" height="22" viewBox="0 0 22 22" fill="none" aria-label={symbol}>
      <circle cx="11" cy="11" r="9.5" fill="#111014" stroke="#6E6866" strokeWidth="1.35" />
      {symbol === "cross" && (
        <path d="M7.5 7.5L14.5 14.5M14.5 7.5L7.5 14.5" stroke="#60A5FA" strokeWidth="1.9" strokeLinecap="round" />
      )}
      {symbol === "circle" && (
        <circle cx="11" cy="11" r="4.3" stroke="#FB7185" strokeWidth="1.85" />
      )}
      {symbol === "square" && (
        <rect x="7.2" y="7.2" width="7.6" height="7.6" rx="1" stroke="#E879F9" strokeWidth="1.8" />
      )}
      {symbol === "triangle" && (
        <path d="M11 6.6L15.4 14.4H6.6L11 6.6Z" stroke="#34D399" strokeWidth="1.8" strokeLinejoin="round" />
      )}
    </svg>
  );
}

/** PlayStation 4-way D-Pad with an optional highlighted direction */
export function PsDpadIcon({ highlight }: { highlight?: "up" | "down" | "left" | "right" | "all" }) {
  const is = (d: "up" | "down" | "left" | "right") => highlight === d || highlight === "all";
  return (
    <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-label={`D-Pad ${highlight ?? ""}`}>
      {/* Up */}
      <path
        d="M9.6 2.5H14.4V7.2L12 9.4L9.6 7.2V2.5Z"
        fill={is("up") ? "#E87B26" : "#2A2825"}
        stroke={is("up") ? "#F08A38" : "#5A5550"}
        strokeWidth="1"
      />
      {highlight === "up" && <path d="M10.6 5.9L12 4.3L13.4 5.9H10.6Z" fill="#1A0E05" />}
      {/* Down */}
      <path
        d="M9.6 21.5H14.4V16.8L12 14.6L9.6 16.8V21.5Z"
        fill={is("down") ? "#E87B26" : "#2A2825"}
        stroke={is("down") ? "#F08A38" : "#5A5550"}
        strokeWidth="1"
      />
      {highlight === "down" && <path d="M10.6 18.1L12 19.7L13.4 18.1H10.6Z" fill="#1A0E05" />}
      {/* Right */}
      <path
        d="M21.5 9.6V14.4H16.8L14.6 12L16.8 9.6H21.5Z"
        fill={is("right") ? "#E87B26" : "#2A2825"}
        stroke={is("right") ? "#F08A38" : "#5A5550"}
        strokeWidth="1"
      />
      {highlight === "right" && <path d="M18.1 10.6L19.7 12L18.1 13.4V10.6Z" fill="#1A0E05" />}
      {/* Left */}
      <path
        d="M2.5 9.6V14.4H7.2L9.4 12L7.2 9.6H2.5Z"
        fill={is("left") ? "#E87B26" : "#2A2825"}
        stroke={is("left") ? "#F08A38" : "#5A5550"}
        strokeWidth="1"
      />
      {highlight === "left" && <path d="M5.9 10.6L4.3 12L5.9 13.4V10.6Z" fill="#1A0E05" />}
    </svg>
  );
}
