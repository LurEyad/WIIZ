import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Car,
  ChevronDown,
  ChevronUp,
  Download,
  FolderOpen,
  Info,
  Save,
  Search,
  Terminal,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import { Button } from "@/components/ui/Button";
import { SettingRow } from "@/components/ui/Layout";
import { Toggle } from "@/components/ui/Toggle";
import { hasBackend } from "@/core/backend";
import { MODS } from "@/core/catalog";
import { GAME_VEHICLES } from "@/core/vehicles";
import { useLocalized } from "@/i18n/useLocalized";
import { useAppStore } from "@/store/app";
import type { CarsConfig, ZftCarEntry } from "@/core/types";
import { cn } from "@/lib/cn";

const DEFAULT_CARS_CONFIG: CarsConfig = {
  enabled: true,
  cars: [],
};

function formatBytes(b: number): string {
  if (b >= 1024 * 1024) return `${(b / (1024 * 1024)).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(b / 1024))} KB`;
}

function vehicleDisplayName(spawnCode: string): string {
  const low = spawnCode.toLowerCase();
  const found = GAME_VEHICLES.find((v) => v.id.toLowerCase() === low);
  return found ? `${found.name} (${found.id})` : spawnCode;
}

export function CarsDrawer({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useTranslation();
  const l = useLocalized();
  const port = useAppStore((s) => s.port);
  const carsState = useAppStore((s) => s.cars);
  const status = useAppStore((s) => s.statuses["wiiz-cars"]?.status ?? "not_installed");
  const busyModId = useAppStore((s) => s.busyModId);
  const installMod = useAppStore((s) => s.installMod);
  const refreshCars = useAppStore((s) => s.refreshCars);
  const saveCarsSettings = useAppStore((s) => s.saveCarsSettings);
  const importCarModel = useAppStore((s) => s.importCarModel);
  const deleteCarModel = useAppStore((s) => s.deleteCarModel);
  const openCarsModelsFolder = useAppStore((s) => s.openCarsModelsFolder);
  const showToast = useAppStore((s) => s.showToast);

  const [cfg, setCfg] = useState<CarsConfig>(DEFAULT_CARS_CONFIG);
  const [saving, setSaving] = useState(false);
  const [importing, setImporting] = useState(false);
  const [editingTargetId, setEditingTargetId] = useState<string | null>(null);
  const [vehQuery, setVehQuery] = useState("");
  const [showLog, setShowLog] = useState(false);

  const isInstalled = status === "installed";
  const isBusy = saving || importing || busyModId === "wiiz-cars";
  const carsMod = MODS.find((m) => m.id === "wiiz-cars");

  useEffect(() => {
    if (!open) return;
    if (carsState?.config) {
      setCfg(carsState.config);
    }
    if (hasBackend) {
      void refreshCars().then((rep) => {
        if (rep?.config) setCfg(rep.config);
      });
    }
  }, [open, refreshCars]);

  const filteredVehicles = useMemo(() => {
    const q = vehQuery.trim().toLowerCase();
    if (!q) return GAME_VEHICLES.slice(0, 40);
    return GAME_VEHICLES.filter(
      (v) =>
        v.name.toLowerCase().includes(q) ||
        v.id.toLowerCase().includes(q) ||
        v.category.toLowerCase().includes(q),
    ).slice(0, 60);
  }, [vehQuery]);

  if (!open) return null;

  const handleImport = async () => {
    if (!hasBackend) return;
    setImporting(true);
    try {
      const added = await importCarModel();
      if (added && added.length > 0) {
        const latest = useAppStore.getState().cars;
        if (latest?.config) setCfg(latest.config);
        const first = added[0];
        showToast(
          "ok",
          added.length === 1
            ? t("cars.toasts.imported", {
                name: first.label,
                target: first.targetVehicle,
              })
            : t("cars.toasts.importedMany", { count: added.length }),
        );
      }
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setImporting(false);
    }
  };

  const handleDelete = async (car: ZftCarEntry) => {
    try {
      const next = await deleteCarModel(car.id);
      setCfg(next.config);
      if (editingTargetId === car.id) setEditingTargetId(null);
      showToast("ok", t("cars.toasts.deleted", { name: car.label }));
    } catch (e) {
      showToast("danger", String(e));
    }
  };

  const updateCar = (id: string, patch: Partial<ZftCarEntry>) => {
    setCfg((c) => {
      let nextCars = c.cars.map((item) => (item.id === id ? { ...item, ...patch } : item));
      const updated = nextCars.find((item) => item.id === id);
      if (updated && updated.enabled) {
        const targetLow = updated.targetVehicle.toLowerCase();
        nextCars = nextCars.map((item) =>
          item.id !== id && item.targetVehicle.toLowerCase() === targetLow
            ? { ...item, enabled: false }
            : item,
        );
      }
      return { ...c, cars: nextCars };
    });
  };

  const handleSave = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await saveCarsSettings(cfg);
      showToast("ok", isInstalled ? t("cars.toasts.savedLive") : t("cars.toasts.savedPre"));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveAndInstall = async () => {
    if (!hasBackend) {
      onClose();
      return;
    }
    setSaving(true);
    try {
      await saveCarsSettings(cfg);
      await installMod("wiiz-cars");
      showToast("ok", t("mods.toasts.installed", { name: carsMod ? l(carsMod.name) : "Wiiz Cars" }));
      onClose();
    } catch (e) {
      showToast("danger", String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="absolute inset-0 z-20 flex justify-end bg-black/55 backdrop-blur-[2px]">
      <div className="flex h-full w-full max-w-[520px] flex-col border-s border-line bg-panel shadow-2xl animate-[page-in_160ms_ease-out]">
        {/* Header */}
        <div className="flex items-start justify-between border-b border-line px-6 py-4">
          <div>
            <h2 className="text-[18px] font-bold text-fg">{t("cars.drawer.title")}</h2>
            <p className="mt-0.5 text-[12px] font-medium text-fg-muted">
              {t("cars.drawer.subtitle")}
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="flex h-8 w-8 items-center justify-center rounded-md text-fg-muted transition-colors hover:bg-panel-hover hover:text-fg"
          >
            <X size={16} />
          </button>
        </div>

        {/* Body */}
        <div className="flex-1 space-y-5 overflow-y-auto px-6 py-5">
          {/* 1. Native ZFT Cars Library */}
          <div className="space-y-2.5">
            <div className="flex items-center justify-between gap-2">
              <div>
                <div className="text-[13px] font-bold text-fg">
                  {t("cars.drawer.carsTitle", { count: cfg.cars.length })}
                </div>
                <div className="text-[11.5px] text-fg-muted">{t("cars.drawer.carsHint")}</div>
              </div>
              <div className="flex shrink-0 items-center gap-1.5">
                <Button
                  variant="primary"
                  icon={<Upload size={13} />}
                  disabled={isBusy || !hasBackend}
                  onClick={() => void handleImport()}
                  className="h-8 min-w-0 px-3 text-[12px]"
                >
                  {importing ? t("cars.drawer.importing") : t("cars.drawer.importZft")}
                </Button>
                <Button
                  variant="ghost"
                  icon={<FolderOpen size={14} />}
                  disabled={!hasBackend}
                  onClick={() => void openCarsModelsFolder()}
                  title={t("cars.drawer.openFolder")}
                  className="h-8 px-2"
                />
              </div>
            </div>

            {cfg.cars.length === 0 ? (
              <div className="rounded-xl border border-dashed border-line bg-surface/60 px-4 py-6 text-center">
                <Car size={22} className="mx-auto mb-2 text-[#a78bfa]/80" />
                <div className="text-[12.5px] font-semibold text-fg-soft">
                  {t("cars.drawer.noCarsTitle")}
                </div>
                <div className="mt-1 text-[11.5px] text-fg-muted">
                  {t("cars.drawer.noCarsHint")}
                </div>
              </div>
            ) : (
              <div className="space-y-2">
                {cfg.cars.map((car) => {
                  const isEditingTarget = editingTargetId === car.id;
                  return (
                    <div
                      key={car.id}
                      className="space-y-2.5 rounded-xl border border-line bg-surface p-3"
                    >
                      <div className="flex items-start justify-between gap-2">
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <Car size={14} className="shrink-0 text-[#a78bfa]" />
                            <span className="truncate text-[13px] font-bold text-fg">
                              {car.label}
                            </span>
                            <span
                              dir="ltr"
                              className="shrink-0 rounded bg-panel-raised px-1.5 py-0.5 text-[10.5px] font-medium text-fg-muted"
                            >
                              {formatBytes(car.sizeBytes)}
                            </span>
                          </div>
                          <div className="mt-1 flex flex-wrap items-center gap-1.5 text-[11.5px] text-fg-muted">
                            <span>{t("cars.drawer.replacesLabel")}</span>
                            <span
                              dir="ltr"
                              className="rounded bg-[#a78bfa]/15 px-1.5 py-0.5 font-mono text-[11px] font-semibold text-[#c4b5fd]"
                            >
                              {vehicleDisplayName(car.targetVehicle)}
                            </span>
                          </div>
                        </div>

                        <div className="flex shrink-0 items-center gap-2">
                          <Toggle
                            label={car.label}
                            checked={car.enabled}
                            onChange={(v) => updateCar(car.id, { enabled: v })}
                          />
                          <button
                            type="button"
                            onClick={() => void handleDelete(car)}
                            className="rounded p-1 text-fg-muted transition-colors hover:bg-danger/15 hover:text-danger"
                            title={t("cars.drawer.deleteCar")}
                          >
                            <Trash2 size={14} />
                          </button>
                        </div>
                      </div>

                      {/* Target Vehicle Reassignment Picker */}
                      <div className="border-t border-line/60 pt-2">
                        <button
                          type="button"
                          onClick={() => {
                            setEditingTargetId(isEditingTarget ? null : car.id);
                            setVehQuery("");
                          }}
                          className="flex w-full items-center justify-between text-[11.5px] font-medium text-fg-muted transition-colors hover:text-fg"
                        >
                          <span>{t("cars.drawer.changeTarget")}</span>
                          {isEditingTarget ? <ChevronUp size={13} /> : <ChevronDown size={13} />}
                        </button>

                        {isEditingTarget && (
                          <div className="mt-2 space-y-1.5">
                            <div className="relative">
                              <Search
                                size={13}
                                className="pointer-events-none absolute start-2.5 top-1/2 -translate-y-1/2 text-fg-muted"
                              />
                              <input
                                type="text"
                                value={vehQuery}
                                onChange={(e) => setVehQuery(e.target.value)}
                                placeholder={t("cars.drawer.searchVehicle")}
                                className="w-full rounded-lg border border-line bg-panel py-1.5 pe-3 ps-8 text-[12px] text-fg outline-none focus:border-accent"
                              />
                            </div>
                            <div className="max-h-[130px] space-y-1 overflow-y-auto rounded-lg border border-line bg-panel p-1.5">
                              {filteredVehicles.map((v) => {
                                const active =
                                  car.targetVehicle.toLowerCase() === v.id.toLowerCase();
                                return (
                                  <button
                                    key={v.id}
                                    type="button"
                                    onClick={() => {
                                      updateCar(car.id, {
                                        targetVehicle: v.id,
                                        deployedFile: `${v.id}_hi.zft`,
                                      });
                                      setEditingTargetId(null);
                                      setVehQuery("");
                                    }}
                                    className={cn(
                                      "flex w-full items-center justify-between rounded-md px-2.5 py-1 text-start text-[12px] transition-colors",
                                      active
                                        ? "bg-accent/15 font-bold text-accent"
                                        : "text-fg-soft hover:bg-panel-hover hover:text-fg",
                                    )}
                                  >
                                    <span dir="ltr">
                                      {v.name} <span className="text-fg-muted">({v.id})</span>
                                    </span>
                                    <span className="text-[10.5px] text-fg-muted">
                                      {v.category}
                                    </span>
                                  </button>
                                );
                              })}
                            </div>
                          </div>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </div>

          {/* 2. Master Toggle */}
          <div className="border-t border-line pt-2">
            <SettingRow
              label={t("cars.drawer.masterEnabled")}
              description={t("cars.drawer.masterEnabledHint")}
              control={
                <Toggle
                  label={t("cars.drawer.masterEnabled")}
                  checked={cfg.enabled}
                  onChange={(v) => setCfg((c) => ({ ...c, enabled: v }))}
                />
              }
            />
          </div>

          {/* 3. How to Spawn / Use In-Game */}
          <div className="flex items-start gap-2.5 rounded-xl border border-line bg-surface/80 p-3.5 text-[12px] leading-relaxed text-fg-soft">
            <Info size={15} className="mt-0.5 shrink-0 text-[#a78bfa]" />
            <div>{t("cars.drawer.howToUse")}</div>
          </div>

          {/* 4. Optional Loader Diagnostics Log */}
          {carsState?.logTail && (
            <div className="rounded-xl border border-line bg-surface/70">
              <button
                type="button"
                onClick={() => setShowLog((v) => !v)}
                className="flex w-full items-center justify-between px-3.5 py-2.5 text-[12px] font-semibold text-fg-soft hover:text-fg"
              >
                <span className="flex items-center gap-2">
                  <Terminal size={13} className="text-[#a78bfa]" />
                  {t("cars.drawer.loaderLog")}
                </span>
                {showLog ? <ChevronUp size={13} /> : <ChevronDown size={13} />}
              </button>
              {showLog && (
                <pre
                  dir="ltr"
                  className="max-h-[140px] overflow-auto border-t border-line px-3.5 py-2.5 font-mono text-[10.5px] leading-relaxed text-fg-muted"
                >
                  {carsState.logTail}
                </pre>
              )}
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-end gap-2 border-t border-line px-6 py-4">
          <Button variant="ghost" onClick={onClose} disabled={isBusy}>
            {t("cars.drawer.cancel")}
          </Button>
          {isInstalled ? (
            <Button
              variant="primary"
              icon={<Save size={14} />}
              disabled={isBusy || !hasBackend}
              onClick={() => void handleSave()}
            >
              {saving ? t("cars.drawer.saving") : t("cars.drawer.saveApply")}
            </Button>
          ) : (
            <>
              <Button
                variant="ghost"
                icon={<Save size={14} />}
                disabled={isBusy || !hasBackend}
                onClick={() => void handleSave()}
              >
                {t("cars.drawer.saveOnly")}
              </Button>
              <Button
                variant="primary"
                icon={<Download size={14} />}
                disabled={isBusy || !hasBackend || !port}
                onClick={() => void handleSaveAndInstall()}
              >
                {t("cars.drawer.saveInstall")}
              </Button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
