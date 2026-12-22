import { NAV_ITEMS, type PageId } from "./navigation";
import { useNavigation } from "@/store/navigation";
import { useSettings } from "@/store/settings";

/**
 * Browser-preview helper: `?page=mods&lang=ar` opens a given page/language.
 * Used for design review and screenshot checks; ignored inside the Tauri window.
 */
export function applyPreviewParams() {
  if ("__TAURI_INTERNALS__" in window) return;
  const params = new URLSearchParams(window.location.search);
  const page = params.get("page");
  const lang = params.get("lang");
  if (page && NAV_ITEMS.some((n) => n.id === page)) useNavigation.getState().go(page as PageId);
  if (lang === "en" || lang === "ar") useSettings.getState().setLocale(lang);
}
