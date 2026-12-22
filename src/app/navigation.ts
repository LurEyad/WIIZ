import type { ComponentType } from "react";
import { Puzzle, SlidersHorizontal, type LucideIcon } from "lucide-react";
import { ModsPage } from "@/features/mods/ModsPage";
import { SettingsPage } from "@/features/settings/SettingsPage";

export type PageId = "mods" | "settings";

export interface NavItem {
  id: PageId;
  icon: LucideIcon;
  label: `nav.${PageId}`;
  component: ComponentType;
}

/** Sidebar navigation — strictly Mods and Settings as requested. */
export const NAV_ITEMS: NavItem[] = [
  { id: "mods", icon: Puzzle, label: "nav.mods", component: ModsPage },
  { id: "settings", icon: SlidersHorizontal, label: "nav.settings", component: SettingsPage },
];
