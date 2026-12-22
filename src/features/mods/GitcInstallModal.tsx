import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, CheckCircle2, Download, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { Toggle } from "@/components/ui/Toggle";
import { hasBackend } from "@/core/backend";
import { useAppStore } from "@/store/app";
import { useSettings } from "@/store/settings";
import type { GitcManualOptions, GitcPresetId } from "@/core/types";
import { cn } from "@/lib/cn";

export const GITC_PRESETS: GitcPresetId[] = [
  "max_quality",
  "balanced",
  "light",
  "custom",
  "developer_default",
];

export const DEFAULT_MANUAL_OPTIONS: GitcManualOptions = {
  nrEnabled: false,
  workingScalePct: 75,
  style: 0,
  skinProtection: true,
  passCount: 1,
  fgEnabled: true,
  fgMultiplier: 2, // 3x F5Low
  showFps: true,
};

const SCALE_OPTIONS = [
  { value: 100, labelKey: "gitc.details.scales.100" },
  { value: 75, labelKey: "gitc.details.scales.75" },
  { value: 50, labelKey: "gitc.details.scales.50" },
];

const STYLE_OPTIONS = [
  { value: 0, labelKey: "gitc.details.styles.0" },
  { value: 1, labelKey: "gitc.details.styles.1" },
  { value: 2, labelKey: "gitc.details.styles.2" },
];

const FG_MULT_OPTIONS = [
  { value: 1, label: "2x" },
  { value: 2, label: "3x" },
  { value: 3, label: "4x" },
];

export function GitcManualFields({
  value,
  onChange,
  disabled,
}: {
  value: GitcManualOptions;
  onChange: (next: GitcManualOptions) => void;
  disabled?: boolean;
}) {
  const { t } = useTranslation();

  return (
    <div className="space-y-4 rounded-xl border border-accent/30 bg-well/80 p-4">
      {/* Group 1: DLSS 5 Neural Rendering */}
      <div className="space-y-3">
        <div className="text-[11.5px] font-bold uppercase tracking-wider text-accent rtl:tracking-normal">
          {t("gitc.presets.manual.nrGroup")}
        </div>

        <div className="flex items-center justify-between gap-3">
          <div>
            <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.nrEnabledLabel")}</div>
            <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
              {t("gitc.presets.manual.nrEnabledHint")}
            </div>
          </div>
          <Toggle
            checked={value.nrEnabled}
            disabled={disabled}
            onChange={(nrEnabled) => onChange({ ...value, nrEnabled })}
            label={t("gitc.presets.manual.nrEnabledLabel")}
          />
        </div>

        {/* WorkingScale (100% / 75% / 50%) */}
        <div className="border-t border-line/60 pt-3">
              <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.resolutionLabel")}</div>
              <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
                {t("gitc.presets.manual.resolutionHint")}
              </div>
              <div className="mt-2 flex flex-wrap gap-1.5">
                {SCALE_OPTIONS.map((opt) => (
                  <button
                    key={opt.value}
                    type="button"
                    disabled={disabled}
                    onClick={() => onChange({ ...value, workingScalePct: opt.value })}
                    className={cn(
                      "rounded-lg border px-2.5 py-1.5 text-[11.5px] font-bold transition-colors",
                      value.workingScalePct === opt.value
                        ? "border-accent bg-accent text-accent-ink"
                        : "border-line bg-raised text-fg-soft hover:border-fg-faint hover:text-fg",
                    )}
                  >
                    {t(opt.labelKey)}
                  </button>
                ))}
              </div>
            </div>

            {/* Style (Standard / Natural / Cinematic) */}
            <div className="border-t border-line/60 pt-3">
              <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.styleLabel")}</div>
              <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
                {t("gitc.presets.manual.styleHint")}
              </div>
              <div className="mt-2 flex flex-wrap gap-1.5">
                {STYLE_OPTIONS.map((opt) => (
                  <button
                    key={opt.value}
                    type="button"
                    disabled={disabled}
                    onClick={() => onChange({ ...value, style: opt.value })}
                    className={cn(
                      "rounded-lg border px-2.5 py-1.5 text-[11.5px] font-bold transition-colors",
                      value.style === opt.value
                        ? "border-accent bg-accent text-accent-ink"
                        : "border-line bg-raised text-fg-soft hover:border-fg-faint hover:text-fg",
                    )}
                  >
                    {t(opt.labelKey)}
                  </button>
                ))}
              </div>
            </div>

            {/* SkinProtection */}
            <div className="flex items-center justify-between gap-3 border-t border-line/60 pt-3">
              <div>
                <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.keepFacesLabel")}</div>
                <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
                  {t("gitc.presets.manual.keepFacesHint")}
                </div>
              </div>
              <Toggle
                checked={value.skinProtection}
                disabled={disabled}
                onChange={(skinProtection) => onChange({ ...value, skinProtection })}
                label={t("gitc.presets.manual.keepFacesLabel")}
              />
            </div>

            {/* Passes (1 / 2 / 3) */}
            <div className="flex items-center justify-between gap-3 border-t border-line/60 pt-3">
              <div>
                <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.passCountLabel")}</div>
                <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
                  {t("gitc.presets.manual.passCountHint")}
                </div>
              </div>
              <div dir="ltr" className="flex items-center gap-1 rounded-lg bg-raised p-1">
                {[1, 2, 3].map((n) => (
                  <button
                    key={n}
                    type="button"
                    disabled={disabled}
                    onClick={() => onChange({ ...value, passCount: n })}
                    className={cn(
                      "grid h-7 w-8 place-items-center rounded-md text-[12px] font-extrabold transition-colors",
                      value.passCount === n
                        ? "bg-accent text-accent-ink"
                        : "text-fg-soft hover:text-fg",
                    )}
                  >
                    {n}
                  </button>
                ))}
              </div>
            </div>
      </div>

      {/* Group 2: F5Low Frame Generation & FPS Counter */}
      <div className="space-y-3 border-t border-line pt-3.5">
        <div className="text-[11.5px] font-bold uppercase tracking-wider text-emerald-300 rtl:tracking-normal">
          {t("gitc.presets.manual.fgGroup")}
        </div>

        <div className="flex items-center justify-between gap-3">
          <div>
            <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.fgEnabledLabel")}</div>
            <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
              {t("gitc.presets.manual.fgEnabledHint")}
            </div>
          </div>
          <Toggle
            checked={value.fgEnabled}
            disabled={disabled}
            onChange={(fgEnabled) => onChange({ ...value, fgEnabled })}
            label={t("gitc.presets.manual.fgEnabledLabel")}
          />
        </div>

        {value.fgEnabled && (
          <div className="flex items-center justify-between gap-3 border-t border-line/60 pt-3">
            <div>
              <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.fgMultLabel")}</div>
              <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
                {t("gitc.presets.manual.fgMultHint")}
              </div>
            </div>
            <div dir="ltr" className="flex items-center gap-1 rounded-lg bg-raised p-1">
              {FG_MULT_OPTIONS.map((m) => (
                <button
                  key={m.value}
                  type="button"
                  disabled={disabled}
                  onClick={() => onChange({ ...value, fgMultiplier: m.value })}
                  className={cn(
                    "grid h-7 w-9 place-items-center rounded-md text-[12px] font-extrabold transition-colors",
                    value.fgMultiplier === m.value
                      ? "bg-accent text-accent-ink"
                      : "text-fg-soft hover:text-fg",
                  )}
                >
                  {m.label}
                </button>
              ))}
            </div>
          </div>
        )}

        <div className="flex items-center justify-between gap-3 border-t border-line/60 pt-3">
          <div>
            <div className="text-[12px] font-bold text-fg">{t("gitc.presets.manual.showFpsLabel")}</div>
            <div className="mt-0.5 text-[11px] font-medium text-fg-muted">
              {t("gitc.presets.manual.showFpsHint")}
            </div>
          </div>
          <Toggle
            checked={value.showFps}
            disabled={disabled}
            onChange={(showFps) => onChange({ ...value, showFps })}
            label={t("gitc.presets.manual.showFpsLabel")}
          />
        </div>
      </div>
    </div>
  );
}

export function GitcInstallModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const locale = useSettings((s) => s.locale);

  const gitc = useAppStore((s) => s.gitcUplift);
  const busyModId = useAppStore((s) => s.busyModId);
  const progress = useAppStore((s) => s.progress);
  const installGitcUplift = useAppStore((s) => s.installGitcUplift);
  const showToast = useAppStore((s) => s.showToast);

  const [preset, setPreset] = useState<GitcPresetId>("balanced");
  const [manual, setManual] = useState<GitcManualOptions>(DEFAULT_MANUAL_OPTIONS);
  const [completed, setCompleted] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (open) {
      const saved = gitc?.savedPrefs;
      const savedPreset = saved?.preset as GitcPresetId | undefined;
      setPreset(savedPreset && GITC_PRESETS.includes(savedPreset) ? savedPreset : "balanced");
      setManual(saved?.manual ?? DEFAULT_MANUAL_OPTIONS);
      setCompleted(false);
      setErrorMsg(null);
    }
  }, [open, gitc?.savedPrefs]);

  if (!open) return null;

  const isBusy = busyModId === "gitc-uplift";
  const pf = gitc?.preflight;

  const handleConfirmInstall = async () => {
    setErrorMsg(null);
    try {
      await installGitcUplift(preset, preset === "custom" ? manual : null, false);
      setCompleted(true);
      showToast("ok", t("gitc.toasts.installed"));
    } catch (e) {
      const msg = String(e);
      setErrorMsg(msg);
      showToast("danger", msg);
    }
  };

  return (
    <div className="absolute inset-0 z-30 flex items-center justify-center bg-black/70 p-6 backdrop-blur-[2px]">
      <div className="flex max-h-[90%] w-full max-w-[640px] flex-col overflow-hidden rounded-2xl border border-line bg-panel shadow-2xl animate-[page-in_150ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-extrabold text-fg">
              {completed ? t("gitc.postInstall.title") : t("gitc.presets.modalTitle")}
            </h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">
              {completed ? "DLSS 5 · Neural Rendering + Frame Gen" : t("gitc.presets.modalSubtitle")}
            </p>
          </div>
          <button
            type="button"
            disabled={isBusy}
            onClick={onClose}
            aria-label={t("common.close")}
            className="grid size-8 place-items-center rounded-lg text-fg-muted transition-colors hover:bg-raised hover:text-fg disabled:opacity-40"
          >
            <X size={16} />
          </button>
        </div>

        {/* Body */}
        {completed ? (
          <div className="space-y-4 px-6 py-6">
            <div className="flex items-start gap-3 rounded-xl border border-ok/30 bg-ok/10 p-4">
              <CheckCircle2 size={20} className="mt-0.5 shrink-0 text-ok" />
              <div className="space-y-2 text-[13.5px] font-semibold leading-relaxed text-fg">
                <p>{t("gitc.postInstall.line1")}</p>
                <p className="text-fg-soft">{t("gitc.postInstall.line2")}</p>
                <p className="text-fg-soft">{t("gitc.postInstall.line3")}</p>
              </div>
            </div>

            <div className="flex justify-end pt-1">
              <Button variant="primary" onClick={onClose}>
                {t("gitc.actions.done")}
              </Button>
            </div>
          </div>
        ) : (
          <>
            <div className="scroll-area flex-1 space-y-4 px-6 py-5">
              {/* 5 Preset Cards */}
              <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
                {GITC_PRESETS.map((id) => {
                  const active = preset === id;
                  const fullSpan = id === "developer_default";
                  return (
                    <button
                      key={id}
                      type="button"
                      disabled={isBusy}
                      onClick={() => setPreset(id)}
                      className={cn(
                        "flex flex-col rounded-xl border p-3.5 text-start transition-all",
                        fullSpan && "sm:col-span-2",
                        active
                          ? "border-accent bg-accent/12 shadow-[0_0_0_1px_rgba(232,123,38,0.22)]"
                          : "border-line bg-raised/70 hover:border-fg-faint hover:bg-raised",
                      )}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="flex items-center gap-2 text-[13.5px] font-bold text-fg">
                          {t(`gitc.presets.${id}.name`)}
                          {id === "balanced" && (
                            <span className="rounded bg-accent/20 px-1.5 py-0.5 text-[10px] font-bold text-accent">
                              {t("gitc.presets.recommended")}
                            </span>
                          )}
                        </span>
                        {active && <Check size={14} strokeWidth={2.6} className="shrink-0 text-accent" />}
                      </div>
                      <p className="mt-1.5 text-[11.5px] font-medium leading-relaxed text-fg-muted">
                        {t(`gitc.presets.${id}.desc`)}
                      </p>
                      <div
                        dir={locale === "en" ? "ltr" : undefined}
                        className="mt-2 rounded-md bg-well/80 px-2 py-1 text-[10.5px] font-semibold text-fg-soft"
                      >
                        {t(`gitc.presets.${id}.summary`)}
                      </div>
                    </button>
                  );
                })}
              </div>

              {/* Manual Customization Panel */}
              {preset === "custom" && (
                <GitcManualFields value={manual} onChange={setManual} disabled={isBusy} />
              )}

              {/* Live progress bar */}
              {isBusy && progress && progress.modId === "gitc-uplift" && (
                <div>
                  <div className="mb-1.5 flex items-center justify-between text-[12px] font-semibold text-fg-soft">
                    <span>{t("gitc.installingProgress")}</span>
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

              {errorMsg && (
                <div className="rounded-xl border border-danger/40 bg-danger/10 p-3 text-[12px] font-semibold text-danger">
                  {errorMsg}
                </div>
              )}
            </div>

            {/* Footer */}
            <div className="flex items-center justify-end gap-2.5 border-t border-line px-6 py-3.5">
              <Button variant="ghost" disabled={isBusy} onClick={onClose}>
                {t("common.cancel")}
              </Button>
              <Button
                variant="primary"
                icon={<Download size={14} strokeWidth={2.2} />}
                disabled={isBusy || !hasBackend || (pf ? !pf.writable : false)}
                onClick={() => void handleConfirmInstall()}
              >
                {isBusy ? t("mods.status.installing") : t("gitc.actions.continueInstall")}
              </Button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
