import { create } from "zustand";
import { persist } from "zustand/middleware";
import { backend, hasBackend } from "@/core/backend";
import type { Locale } from "@/core/types";

interface SettingsState {
  locale: Locale;
  setLocale: (locale: Locale, syncBackend?: boolean) => void;
  toggleLocale: () => void;
}

export const useSettings = create<SettingsState>()(
  persist(
    (set, get) => ({
      locale: "ar",
      setLocale: (locale, syncBackend = true) => {
        set({ locale });
        if (syncBackend && hasBackend) {
          void backend.setLocale(locale);
        }
      },
      toggleLocale: () => {
        const next: Locale = get().locale === "en" ? "ar" : "en";
        get().setLocale(next);
      },
    }),
    { name: "wiiz.settings", version: 2 },
  ),
);
