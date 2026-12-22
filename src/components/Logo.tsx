import { cn } from "@/lib/cn";

/**
 * Wiiz standalone wordmark (no glow, no slant):
 * Crisp wide white "W" & "Z" framing two upright GTA VI Vice City gradient "II" pillars.
 * Always rendered LTR so the lockup reads consistently in both Arabic and English.
 */
export function Logo({ className }: { className?: string }) {
  return (
    <div
      dir="ltr"
      aria-label="WIIZ"
      className={cn("inline-flex w-fit select-none items-center gap-[3px]", className)}
    >
      <span className="font-brand-wide text-[25px] leading-none tracking-[-0.03em] text-fg">
        W
      </span>

      {/* Upright Vice City double "II" pillars */}
      <svg
        width="13"
        height="19"
        viewBox="0 0 13 19"
        fill="none"
        aria-hidden="true"
        className="shrink-0"
      >
        <defs>
          <linearGradient id="wiiz-vice-i1" x1="0" y1="0" x2="0" y2="19" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor="#FF3D8B" />
            <stop offset="52%" stopColor="#FF7A3D" />
            <stop offset="100%" stopColor="#FFD166" />
          </linearGradient>
          <linearGradient id="wiiz-vice-i2" x1="0" y1="0" x2="0" y2="19" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor="#FF4F9A" />
            <stop offset="52%" stopColor="#9B5DE5" />
            <stop offset="100%" stopColor="#38D9E8" />
          </linearGradient>
        </defs>
        <rect x="0.5" y="0.5" width="4.6" height="18" rx="0.9" fill="url(#wiiz-vice-i1)" />
        <rect x="7.9" y="0.5" width="4.6" height="18" rx="0.9" fill="url(#wiiz-vice-i2)" />
      </svg>

      <span className="font-brand-wide text-[25px] leading-none tracking-[-0.03em] text-fg">
        Z
      </span>
    </div>
  );
}
