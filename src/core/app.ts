import pkg from "../../package.json";
import type { LocalizedText } from "./types";

export const APP_VERSION: string = pkg.version;

export interface ChangelogEntry {
  version: string;
  date: string; // ISO date
  notes: LocalizedText[];
}

/** Wiiz's own release history (real entries only). Newest first. */
export const CHANGELOG: ChangelogEntry[] = [
  {
    version: "0.1.0",
    date: "2026-12-12",
    notes: [
      { en: "New Wiiz interface and visual identity.", ar: "واجهة Wiiz الجديدة وهويتها البصرية." },
      { en: "Full Arabic and English support with RTL layout.", ar: "دعم كامل للعربية والإنجليزية مع اتجاه RTL." },
      {
        en: "Game detection and package installation are not enabled in this build yet.",
        ar: "اكتشاف اللعبة وتثبيت الحزم غير مفعّلين في هذا الإصدار بعد.",
      },
    ],
  },
];

