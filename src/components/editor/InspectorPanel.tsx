import { useState } from "react";
import { Eraser, ImagePlus, Loader2, Sparkles } from "lucide-react";
import { removeImageBgAI } from "../../lib/bgRemover";
import { t } from "../../lib/i18n";
import { api, pickFile } from "../../lib/tauri";
import { computeSlipDimensions } from "../../lib/tokens";
import { useAppStore } from "../../store/useAppStore";
import type { PageConfig } from "../../types/models";

const PAGE_PRESETS: Record<string, { w: number; h: number }> = {
  A4: { w: 210, h: 297 },
  Legal: { w: 215.9, h: 355.6 },
  Letter: { w: 215.9, h: 279.4 },
};

export function InspectorPanel() {
  const {
    lang,
    activeTemplate,
    updateActiveTemplate,
    selectedElementId,
    updateElement,
    assets,
    refreshAssets,
  } = useAppStore();

  const [bgBusy, setBgBusy] = useState<string | null>(null);
  const [bgError, setBgError] = useState<string | null>(null);
  const [tolerance, setTolerance] = useState(42);

  if (!activeTemplate) return null;
  const pc = activeTemplate.page_config;
  const { slipW, slipH } = computeSlipDimensions(pc);
  const selected = activeTemplate.elements.find((e) => e.id === selectedElementId) ?? null;

  const setPc = (patch: Partial<PageConfig>) => {
    updateActiveTemplate((tpl) => {
      const oldDim = computeSlipDimensions(tpl.page_config);
      const nextPc = { ...tpl.page_config, ...patch };
      const newDim = computeSlipDimensions(nextPc);
      const sx = oldDim.slipW > 0 ? newDim.slipW / oldDim.slipW : 1;
      const sy = oldDim.slipH > 0 ? newDim.slipH / oldDim.slipH : 1;
      const sf = Math.min(sx, sy);
      const changed = Math.abs(sx - 1) > 0.001 || Math.abs(sy - 1) > 0.001;

      const elements = changed
        ? tpl.elements.map((el) => ({
            ...el,
            x_mm: Number((el.x_mm * sx).toFixed(2)),
            y_mm: Number((el.y_mm * sy).toFixed(2)),
            width_mm: Number((el.width_mm * sx).toFixed(2)),
            height_mm: Number((el.height_mm * sy).toFixed(2)),
            font_size_pt:
              el.font_size_pt != null
                ? Number((el.font_size_pt * sf).toFixed(2))
                : el.font_size_pt,
            stroke_width_mm:
              el.stroke_width_mm != null
                ? Number((el.stroke_width_mm * sf).toFixed(2))
                : el.stroke_width_mm,
            corner_radius_mm:
              el.corner_radius_mm != null
                ? Number((el.corner_radius_mm * sf).toFixed(2))
                : el.corner_radius_mm,
            padding_mm:
              el.padding_mm != null
                ? Number((el.padding_mm * sf).toFixed(2))
                : el.padding_mm,
          }))
        : tpl.elements;

      return {
        ...tpl,
        page_config: nextPc,
        elements,
      };
    });
  };

  const fontFamilies = [
    "Noto Sans Bengali",
    "Hind Siliguri",
    "Tiro Bangla",
    ...assets
      .filter((a) => a.kind === "font")
      .map((a) => a.name.replace(/\.[^.]+$/, "")),
  ];

  return (
    <aside className="w-full md:w-72 shrink-0 border-t md:border-t-0 md:border-l border-slate-200 bg-white overflow-y-auto p-3 space-y-5">
      {/* Page & Grid Settings */}
      <div className="space-y-2.5">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
          {t(lang, "pageGrid")}
        </div>

        <div className="grid grid-cols-2 gap-2 text-xs">
          <label className="flex flex-col gap-1">
            <span className="text-slate-600">Paper Size</span>
            <select
              value={pc.page_size}
              onChange={(e) => {
                const ps = e.target.value;
                const dim = PAGE_PRESETS[ps];
                setPc(
                  dim
                    ? { page_size: ps, page_width_mm: dim.w, page_height_mm: dim.h }
                    : { page_size: ps }
                );
              }}
              className="rounded-lg border border-slate-300 px-2 py-1.5"
            >
              <option value="A4">A4 (210×297)</option>
              <option value="Legal">Legal (216×356)</option>
              <option value="Letter">Letter (216×279)</option>
              <option value="Custom">Custom (mm)</option>
            </select>
          </label>

          <label className="flex flex-col gap-1">
            <span className="text-slate-600">Grid (Cols × Rows)</span>
            <select
              value={`${pc.columns}x${pc.rows}`}
              onChange={(e) => {
                const [c, r] = e.target.value.split("x").map(Number);
                setPc({ columns: c, rows: r });
              }}
              className="rounded-lg border border-slate-300 px-2 py-1.5"
            >
              <option value="1x1">1 × 1 (1-Up)</option>
              <option value="2x1">2 × 1 (2-Up)</option>
              <option value="2x2">2 × 2 (4-Up)</option>
              <option value="2x3">2 × 3 (6-Up)</option>
              <option value="2x4">2 × 4 (8-Up)</option>
            </select>
          </label>

          <label className="flex flex-col gap-1">
            <span className="text-slate-600">Page W (mm)</span>
            <input
              type="number"
              value={pc.page_width_mm}
              onChange={(e) => setPc({ page_size: "Custom", page_width_mm: Number(e.target.value) })}
              className="rounded-lg border border-slate-300 px-2 py-1"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-600">Page H (mm)</span>
            <input
              type="number"
              value={pc.page_height_mm}
              onChange={(e) => setPc({ page_size: "Custom", page_height_mm: Number(e.target.value) })}
              className="rounded-lg border border-slate-300 px-2 py-1"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-600">Margin (mm)</span>
            <input
              type="number"
              value={pc.margin_left_mm}
              onChange={(e) => {
                const v = Number(e.target.value);
                setPc({
                  margin_top_mm: v,
                  margin_right_mm: v,
                  margin_bottom_mm: v,
                  margin_left_mm: v,
                });
              }}
              className="rounded-lg border border-slate-300 px-2 py-1"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-600">Gap (mm)</span>
            <input
              type="number"
              value={pc.gap_x_mm}
              onChange={(e) => {
                const v = Number(e.target.value);
                setPc({ gap_x_mm: v, gap_y_mm: v });
              }}
              className="rounded-lg border border-slate-300 px-2 py-1"
            />
          </label>
        </div>

        <label className="flex items-center gap-2 text-xs text-slate-700">
          <input
            type="checkbox"
            checked={pc.show_crop_marks}
            onChange={(e) => setPc({ show_crop_marks: e.target.checked })}
          />
          Show Corner Crop Marks
        </label>

        <div className="rounded-lg bg-slate-50 px-2.5 py-1.5 text-[11px] text-slate-600">
          Computed Slip Size: <strong>{slipW} × {slipH} mm</strong>
        </div>
      </div>

      {/* Selected Element Inspector */}
      {selected ? (
        <div className="border-t border-slate-200 pt-4 space-y-3">
          <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
            {t(lang, "properties")}: {selected.name}
          </div>

          <label className="flex flex-col gap-1 text-xs">
            <span className="text-slate-600">Layer Name</span>
            <input
              value={selected.name}
              onChange={(e) => updateElement(selected.id, { name: e.target.value })}
              className="rounded-lg border border-slate-300 px-2.5 py-1.5"
            />
          </label>

          {(selected.kind === "text" ||
            selected.kind === "dynamic_text" ||
            selected.kind === "rect") && (
            <label className="flex flex-col gap-1 text-xs">
              <span className="text-slate-600">Text / Dynamic Tokens</span>
              <textarea
                rows={4}
                value={selected.text ?? ""}
                onChange={(e) => updateElement(selected.id, { text: e.target.value })}
                className="rounded-lg border border-slate-300 px-2.5 py-1.5 font-bengali text-xs"
              />
            </label>
          )}

          <div className="grid grid-cols-2 gap-2 text-xs">
            {(
              [
                ["x_mm", "X (mm)"],
                ["y_mm", "Y (mm)"],
                ["width_mm", "Width (mm)"],
                ["height_mm", "Height (mm)"],
                ["rotation", "Rotation (°)"],
                ["opacity", "Opacity (0-1)"],
              ] as const
            ).map(([k, lbl]) => (
              <label key={k} className="flex flex-col gap-1">
                <span className="text-slate-600">{lbl}</span>
                <input
                  type="number"
                  step={k === "opacity" ? "0.1" : "0.5"}
                  value={selected[k]}
                  onChange={(e) =>
                    updateElement(selected.id, { [k]: Number(e.target.value) })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1"
                />
              </label>
            ))}
          </div>

          {(selected.kind === "text" ||
            selected.kind === "dynamic_text" ||
            selected.kind === "rect") && (
            <div className="grid grid-cols-2 gap-2 text-xs">
              <label className="col-span-2 flex flex-col gap-1">
                <span className="text-slate-600">Font Family</span>
                <select
                  value={selected.font_family || "Noto Sans Bengali"}
                  onChange={(e) =>
                    updateElement(selected.id, { font_family: e.target.value })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1.5"
                >
                  {fontFamilies.map((f) => (
                    <option key={f} value={f}>
                      {f}
                    </option>
                  ))}
                </select>
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Font Size (pt)</span>
                <input
                  type="number"
                  step="0.5"
                  value={selected.font_size_pt ?? 8.5}
                  onChange={(e) =>
                    updateElement(selected.id, { font_size_pt: Number(e.target.value) })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1"
                />
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Line Height</span>
                <input
                  type="number"
                  step="0.05"
                  value={selected.line_height ?? 1.25}
                  onChange={(e) =>
                    updateElement(selected.id, { line_height: Number(e.target.value) })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1"
                />
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Weight</span>
                <select
                  value={selected.font_weight || "normal"}
                  onChange={(e) =>
                    updateElement(selected.id, { font_weight: e.target.value })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1.5"
                >
                  <option value="normal">Normal</option>
                  <option value="bold">Bold</option>
                </select>
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Align</span>
                <select
                  value={selected.text_align || "left"}
                  onChange={(e) =>
                    updateElement(selected.id, { text_align: e.target.value })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1.5"
                >
                  <option value="left">Left</option>
                  <option value="center">Center</option>
                  <option value="right">Right</option>
                </select>
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Text Color</span>
                <input
                  type="color"
                  value={selected.color || "#111827"}
                  onChange={(e) => updateElement(selected.id, { color: e.target.value })}
                  className="h-8 w-full rounded border border-slate-300"
                />
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Fill Color</span>
                <div className="flex gap-1">
                  <input
                    type="color"
                    value={selected.fill || "#ffffff"}
                    onChange={(e) => updateElement(selected.id, { fill: e.target.value })}
                    className="h-8 flex-1 rounded border border-slate-300"
                  />
                  <button
                    onClick={() => updateElement(selected.id, { fill: null })}
                    className="rounded border border-slate-300 px-1.5 text-[10px]"
                    title="Clear Fill"
                  >
                    None
                  </button>
                </div>
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Border Color</span>
                <div className="flex gap-1">
                  <input
                    type="color"
                    value={selected.stroke || "#111827"}
                    onChange={(e) => updateElement(selected.id, { stroke: e.target.value })}
                    className="h-8 flex-1 rounded border border-slate-300"
                  />
                  <button
                    onClick={() => updateElement(selected.id, { stroke: null })}
                    className="rounded border border-slate-300 px-1.5 text-[10px]"
                    title="Clear Border"
                  >
                    None
                  </button>
                </div>
              </label>

              <label className="flex flex-col gap-1">
                <span className="text-slate-600">Border (mm)</span>
                <input
                  type="number"
                  step="0.05"
                  value={selected.stroke_width_mm ?? 0}
                  onChange={(e) =>
                    updateElement(selected.id, { stroke_width_mm: Number(e.target.value) })
                  }
                  className="rounded-lg border border-slate-300 px-2 py-1"
                />
              </label>
            </div>
          )}

          {selected.kind === "image" && (
            <div className="space-y-3 text-xs">
              <button
                onClick={async () => {
                  const path = await pickFile([
                    { name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "svg"] },
                  ]);
                  if (!path) return;
                  const asset = await api.uploadAsset(path, "image", "uploads");
                  await refreshAssets();
                  updateElement(selected.id, { asset_id: asset.id, name: asset.name });
                }}
                className="flex w-full items-center justify-center gap-1.5 rounded-lg bg-teal-600 px-3 py-2 font-medium text-white hover:bg-teal-700"
              >
                <ImagePlus className="h-3.5 w-3.5" />
                Replace Image
              </button>

              {/* Background Remover */}
              <div className="rounded-xl border border-slate-200 bg-slate-50 p-2.5 space-y-2">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-600">
                  Background Remover
                </div>

                <button
                  disabled={!!bgBusy || !selected.asset_id}
                  onClick={async () => {
                    if (!selected.asset_id) return;
                    setBgError(null);
                    setBgBusy("Starting AI...");
                    try {
                      const newAsset = await removeImageBgAI(
                        selected.asset_id,
                        selected.name,
                        (msg) => setBgBusy(msg)
                      );
                      await refreshAssets();
                      updateElement(selected.id, {
                        original_asset_id: selected.original_asset_id ?? selected.asset_id,
                        asset_id: newAsset.id,
                        name: newAsset.name,
                      });
                    } catch (e) {
                      setBgError(
                        `AI failed (${String(e)}). Try Quick Solid-BG Erase below for offline removal.`
                      );
                    } finally {
                      setBgBusy(null);
                    }
                  }}
                  className="flex w-full items-center justify-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-2 font-medium text-white hover:bg-indigo-700 disabled:opacity-50"
                >
                  {bgBusy ? (
                    <>
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      <span className="truncate">{bgBusy}</span>
                    </>
                  ) : (
                    <>
                      <Sparkles className="h-3.5 w-3.5" />
                      AI Remove Background
                    </>
                  )}
                </button>

                <div className="space-y-1 pt-1 border-t border-slate-200">
                  <div className="flex items-center justify-between text-[11px] text-slate-600">
                    <span>Solid-BG Tolerance</span>
                    <span className="font-medium">{tolerance}</span>
                  </div>
                  <input
                    type="range"
                    min={15}
                    max={95}
                    value={tolerance}
                    onChange={(e) => setTolerance(Number(e.target.value))}
                    className="w-full accent-slate-800"
                  />
                  <button
                    disabled={!!bgBusy || !selected.asset_id}
                    onClick={async () => {
                      if (!selected.asset_id) return;
                      setBgError(null);
                      setBgBusy("Erasing background...");
                      try {
                        const newAsset = await api.removeAssetBgFast(
                          selected.asset_id,
                          tolerance,
                          18
                        );
                        await refreshAssets();
                        updateElement(selected.id, {
                          original_asset_id: selected.original_asset_id ?? selected.asset_id,
                          asset_id: newAsset.id,
                          name: newAsset.name,
                        });
                      } catch (e) {
                        setBgError(String(e));
                      } finally {
                        setBgBusy(null);
                      }
                    }}
                    className="flex w-full items-center justify-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-1.5 font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-50"
                  >
                    <Eraser className="h-3.5 w-3.5" />
                    Quick Solid-BG Erase (Offline)
                  </button>
                </div>

                {selected.original_asset_id &&
                  selected.original_asset_id !== selected.asset_id && (
                    <button
                      onClick={() =>
                        updateElement(selected.id, {
                          asset_id: selected.original_asset_id,
                        })
                      }
                      className="flex w-full items-center justify-center gap-1.5 rounded-lg border border-amber-300 bg-amber-50 px-3 py-1.5 font-medium text-amber-800 hover:bg-amber-100"
                    >
                      Restore Original Background
                    </button>
                  )}

                {bgError && (
                  <div className="rounded bg-rose-50 p-1.5 text-[11px] text-rose-700">
                    {bgError}
                  </div>
                )}
              </div>

              <div className="rounded-xl border border-slate-200 bg-slate-50 p-2.5">
                <label className="flex items-center justify-between gap-2 cursor-pointer">
                  <div>
                    <div className="font-medium text-slate-800">Black &amp; White (Grayscale)</div>
                    <div className="text-[11px] text-slate-500">
                      Convert image to monochrome for B&amp;W printing
                    </div>
                  </div>
                  <input
                    type="checkbox"
                    checked={!!selected.grayscale}
                    onChange={(e) =>
                      updateElement(selected.id, { grayscale: e.target.checked })
                    }
                    className="h-4 w-4 accent-teal-600 rounded"
                  />
                </label>
              </div>

              <div className="grid grid-cols-2 gap-2">
                <label className="flex flex-col gap-1">
                  <span className="text-slate-600">Image Fit</span>
                  <select
                    value={selected.image_fit || "contain"}
                    onChange={(e) =>
                      updateElement(selected.id, { image_fit: e.target.value })
                    }
                    className="rounded-lg border border-slate-300 px-2 py-1.5"
                  >
                    <option value="contain">Contain</option>
                    <option value="cover">Cover</option>
                    <option value="stretch">Stretch</option>
                  </select>
                </label>
                <label className="flex flex-col gap-1">
                  <span className="text-slate-600">Corner (mm)</span>
                  <input
                    type="number"
                    step="0.5"
                    value={selected.corner_radius_mm ?? 0}
                    onChange={(e) =>
                      updateElement(selected.id, { corner_radius_mm: Number(e.target.value) })
                    }
                    className="rounded-lg border border-slate-300 px-2 py-1"
                  />
                </label>
              </div>
            </div>
          )}
        </div>
      ) : (
        <div className="border-t border-slate-200 pt-4 text-xs text-slate-400">
          Click any element on the slip canvas to edit its text, font, size, or colors.
        </div>
      )}
    </aside>
  );
}
