import { useState } from "react";
import { Plus, RefreshCw, Search, Star, Trash2, Upload } from "lucide-react";
import { api, assetToSrc, pickFile } from "../../lib/tauri";
import { useAppStore } from "../../store/useAppStore";
import type { Asset } from "../../types/models";

const CATEGORIES = [
  { id: "all", label: "All" },
  { id: "favorites", label: "★" },
  { id: "symbols", label: "Symbols" },
  { id: "banners", label: "Banners" },
  { id: "uploads", label: "Uploads" },
];

export function LibraryPanel() {
  const {
    assets,
    refreshAssets,
    activeTemplate,
    updateActiveTemplate,
    selectedElementId,
    setSelectedElementId,
    updateElement,
  } = useAppStore();

  const [search, setSearch] = useState("");
  const [cat, setCat] = useState("all");
  const [uploadCat, setUploadCat] = useState("uploads");

  const imageAssets = assets.filter((a) => a.kind === "image");
  const filtered = imageAssets.filter((a) => {
    if (cat === "favorites" && !a.is_favorite) return false;
    if (cat === "uploads" && a.category !== "uploads" && a.category !== "cutouts" && a.category !== "portraits") {
      return false;
    }
    if (cat !== "all" && cat !== "favorites" && cat !== "uploads" && a.category !== cat) {
      return false;
    }
    if (search.trim()) {
      return a.name.toLowerCase().includes(search.toLowerCase());
    }
    return true;
  });

  const selectedEl = activeTemplate?.elements.find((e) => e.id === selectedElementId);
  const canReplaceSelected = selectedEl?.kind === "image";

  const getPreviewUrl = (a: Asset) =>
    a.id.startsWith("builtin-") ? `/assets/${a.id}.png` : assetToSrc(a.file_path);

  const handleInsertAsset = (a: Asset) => {
    const id = crypto.randomUUID();
    updateActiveTemplate((tpl) => ({
      ...tpl,
      elements: [
        ...tpl.elements,
        {
          id,
          kind: "image",
          name: a.name,
          x_mm: 5,
          y_mm: 5,
          width_mm: 24,
          height_mm: 24,
          rotation: 0,
          visible: true,
          locked: false,
          opacity: 1,
          asset_id: a.id,
          image_fit: "contain",
          grayscale: false,
          corner_radius_mm: 1,
        },
      ],
    }));
    setSelectedElementId(id);
  };

  const handleReplaceSelected = (a: Asset) => {
    if (!selectedEl) return;
    updateElement(selectedEl.id, { asset_id: a.id, name: a.name });
  };

  const handleUpload = async () => {
    const path = await pickFile([
      { name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "svg"] },
    ]);
    if (!path) return;
    await api.uploadAsset(path, "image", uploadCat);
    await refreshAssets();
  };

  const toggleFav = async (a: Asset) => {
    await api.updateAssetMeta(a.id, a.category, !a.is_favorite);
    await refreshAssets();
  };

  const handleDelete = async (a: Asset) => {
    await api.deleteAsset(a.id);
    await refreshAssets();
  };

  return (
    <div className="flex flex-1 flex-col overflow-hidden">
      {/* Search & Upload */}
      <div className="border-b border-slate-200 p-2.5 space-y-2">
        <div className="relative">
          <Search className="absolute left-2.5 top-2 h-3.5 w-3.5 text-slate-400" />
          <input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Search symbols, banners..."
            className="w-full rounded-lg border border-slate-300 py-1.5 pl-8 pr-2.5 text-xs font-bengali"
          />
        </div>

        <div className="flex items-center gap-1.5">
          <select
            value={uploadCat}
            onChange={(e) => setUploadCat(e.target.value)}
            className="rounded-lg border border-slate-300 bg-white px-2 py-1.5 text-[11px]"
          >
            <option value="uploads">Uploads</option>
            <option value="symbols">Symbols</option>
            <option value="banners">Banners</option>
            <option value="portraits">Portraits</option>
          </select>
          <button
            onClick={handleUpload}
            className="flex flex-1 items-center justify-center gap-1 rounded-lg bg-teal-600 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-teal-700"
          >
            <Upload className="h-3.5 w-3.5" />
            Save to Library
          </button>
        </div>

        {/* Category Pills */}
        <div className="flex flex-wrap gap-1">
          {CATEGORIES.map((c) => (
            <button
              key={c.id}
              onClick={() => setCat(c.id)}
              className={`rounded px-2 py-0.5 text-[11px] font-medium transition ${
                cat === c.id
                  ? "bg-slate-900 text-white"
                  : "bg-slate-100 text-slate-600 hover:bg-slate-200"
              }`}
            >
              {c.label}
            </button>
          ))}
        </div>
      </div>

      {/* Asset Grid */}
      <div className="flex-1 overflow-y-auto p-2.5">
        {filtered.length === 0 ? (
          <div className="py-8 text-center text-xs text-slate-400">
            No images in this category.
          </div>
        ) : (
          <div className="grid grid-cols-2 gap-2">
            {filtered.map((a) => (
              <div
                key={a.id}
                className="group relative flex flex-col overflow-hidden rounded-xl border border-slate-200 bg-white hover:border-teal-500"
              >
                <div
                  onClick={() =>
                    canReplaceSelected ? handleReplaceSelected(a) : handleInsertAsset(a)
                  }
                  className="relative flex h-20 cursor-pointer items-center justify-center p-2"
                  style={{
                    backgroundImage:
                      "linear-gradient(45deg, #f1f5f9 25%, transparent 25%), linear-gradient(-45deg, #f1f5f9 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #f1f5f9 75%), linear-gradient(-45deg, transparent 75%, #f1f5f9 75%)",
                    backgroundSize: "12px 12px",
                    backgroundPosition: "0 0, 0 6px, 6px -6px, -6px 0",
                  }}
                  title={canReplaceSelected ? "Click to replace selected image" : "Click to add to slip"}
                >
                  <img
                    src={getPreviewUrl(a)}
                    alt={a.name}
                    className="max-h-full max-w-full object-contain"
                  />
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      toggleFav(a);
                    }}
                    className={`absolute left-1 top-1 rounded p-0.5 ${
                      a.is_favorite
                        ? "text-amber-500"
                        : "text-slate-300 opacity-0 group-hover:opacity-100 hover:text-amber-400"
                    }`}
                    title="Pin to Favorites"
                  >
                    <Star className="h-3.5 w-3.5 fill-current" />
                  </button>
                  {!a.id.startsWith("builtin-") && (
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handleDelete(a);
                      }}
                      className="absolute right-1 top-1 rounded p-0.5 text-slate-400 opacity-0 group-hover:opacity-100 hover:bg-rose-50 hover:text-rose-600"
                      title="Delete from Library"
                    >
                      <Trash2 className="h-3 w-3" />
                    </button>
                  )}
                </div>

                <div className="border-t border-slate-100 px-1.5 py-1">
                  <div className="truncate text-[10px] font-medium text-slate-700 font-bengali">
                    {a.name}
                  </div>
                  <div className="mt-1 flex gap-1">
                    <button
                      onClick={() => handleInsertAsset(a)}
                      className="flex flex-1 items-center justify-center gap-0.5 rounded bg-slate-100 py-0.5 text-[10px] font-medium text-slate-700 hover:bg-teal-600 hover:text-white"
                    >
                      <Plus className="h-2.5 w-2.5" />
                      Add
                    </button>
                    {canReplaceSelected && (
                      <button
                        onClick={() => handleReplaceSelected(a)}
                        className="flex flex-1 items-center justify-center gap-0.5 rounded bg-teal-50 py-0.5 text-[10px] font-medium text-teal-700 hover:bg-teal-600 hover:text-white"
                      >
                        <RefreshCw className="h-2.5 w-2.5" />
                        Swap
                      </button>
                    )}
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
