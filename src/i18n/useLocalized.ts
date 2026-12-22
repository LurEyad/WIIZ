import { useCallback } from "react";
import { useSettings } from "@/store/settings";
import type { LocalizedText } from "@/core/types";

/** Picks the active-locale string from package data. */
export function useLocalized() {
  const locale = useSettings((s) => s.locale);
  return useCallback((text: LocalizedText) => text[locale], [locale]);
}

