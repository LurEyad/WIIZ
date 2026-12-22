import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "./locales/en.json";
import ar from "./locales/ar.json";
import { useSettings } from "@/store/settings";
import type { Locale } from "@/core/types";

/**
 * Static, file-based translations (no runtime machine translation).
 * To add a language: add `locales/<code>.json`, register it here and extend `Locale`.
 */
export const LOCALE_DIR: Record<Locale, "ltr" | "rtl"> = { en: "ltr", ar: "rtl" };

function applyDocumentLocale(locale: Locale) {
  const root = document.documentElement;
  root.lang = locale;
  root.dir = LOCALE_DIR[locale];
}

const initial = useSettings.getState().locale;

void i18n.use(initReactI18next).init({
  resources: { en: { translation: en }, ar: { translation: ar } },
  lng: initial,
  fallbackLng: "en",
  interpolation: { escapeValue: false },
  returnNull: false,
});

applyDocumentLocale(initial);

// Keep i18next and <html dir/lang> in sync with the persisted preference.
useSettings.subscribe((state, prev) => {
  if (state.locale !== prev.locale) {
    void i18n.changeLanguage(state.locale);
    applyDocumentLocale(state.locale);
  }
});

export default i18n;

