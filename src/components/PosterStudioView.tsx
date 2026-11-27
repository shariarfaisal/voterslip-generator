import { useEffect, useState } from "react";
import { openPath } from "@tauri-apps/plugin-opener";
import { Download, FileImage, FileText, Loader2, Sparkles } from "lucide-react";
import { api, pickSaveFile } from "../lib/tauri";
import { useAppStore } from "../store/useAppStore";
import { EditorToolbar } from "./editor/EditorToolbar";
import { InspectorPanel } from "./editor/InspectorPanel";
import { SlipCanvas } from "./editor/SlipCanvas";

export function PosterStudioView() {
  const { templates, activeTemplate, selectTemplate } = useAppStore();
  const [busy, setBusy] = useState<"png" | "pdf" | null>(null);
  const [savedPath, setSavedPath] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [mobilePane, setMobilePane] = useState<"canvas" | "tools" | "props">("canvas");

  const posterTemplates = templates.filter(
    (t) =>
      t.id.startsWith("builtin-poster-") ||
      t.id.startsWith("builtin-modern-") ||
      (t.page_config.columns === 1 && t.page_config.rows === 1)
  );

  // Auto-select a poster/modern template if currently viewing a standard voter slip
  useEffect(() => {
    if (
      activeTemplate &&
      !activeTemplate.id.startsWith("builtin-poster-") &&
      !activeTemplate.id.startsWith("builtin-modern-")
    ) {
      const firstPoster = posterTemplates[0];
      if (firstPoster) {
        selectTemplate(firstPoster);
      }
    }
  }, [templates.length]);

  const handleDownload = async (format: "png" | "pdf") => {
    if (!activeTemplate) return;
    setError(null);
    setSavedPath(null);
    try {
      await api.saveTemplate(activeTemplate);
      const safeName = activeTemplate.name
        .replace(/[^\w\u0980-\u09FF-]+/g, "_")
        .replace(/^_+|_+$/g, "");
      const outPath = await pickSaveFile(`${safeName || "poster"}.${format}`, [
        {
          name: format === "pdf" ? "PDF Document" : "PNG Image",
          extensions: [format],
        },
      ]);
      if (!outPath) return;

      setBusy(format);
      const res = await api.exportPoster(activeTemplate.id, outPath, format);
      setSavedPath(res.output_paths[0] ?? outPath);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="flex flex-1 flex-col overflow-hidden">
      {/* Dedicated Standalone Poster Studio Action Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-gradient-to-r from-teal-50/80 via-white to-slate-50 px-3 sm:px-4 py-2 shrink-0">
        <div className="flex items-center gap-2 min-w-0">
          <Sparkles className="h-4 w-4 shrink-0 text-teal-600" />
          <span className="text-xs font-semibold text-teal-800 truncate">
            Standalone Poster Studio
          </span>
          <span className="hidden lg:inline text-[11px] text-slate-500">
            — No voter data needed: pick a template, upload photos, and download.
          </span>
        </div>

        <div className="flex items-center gap-2">
          {savedPath && (
            <button
              onClick={() => openPath(savedPath)}
              className="rounded-lg border border-emerald-200 bg-emerald-50 px-2.5 py-1 text-xs font-medium text-emerald-700 hover:bg-emerald-100"
            >
              Open File
            </button>
          )}
          {error && (
            <span className="max-w-[180px] truncate text-xs text-rose-600" title={error}>
              {error}
            </span>
          )}
          <button
            disabled={!!busy || !activeTemplate}
            onClick={() => handleDownload("png")}
            className="flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-2.5 sm:px-3 py-1.5 text-xs font-medium text-slate-800 hover:bg-slate-50 disabled:opacity-50"
          >
            {busy === "png" ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <FileImage className="h-3.5 w-3.5 text-teal-600" />
            )}
            <span>PNG</span>
          </button>
          <button
            disabled={!!busy || !activeTemplate}
            onClick={() => handleDownload("pdf")}
            className="flex items-center gap-1.5 rounded-lg bg-teal-600 px-2.5 sm:px-3 py-1.5 text-xs font-medium text-white hover:bg-teal-700 disabled:opacity-50"
          >
            {busy === "pdf" ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Download className="h-3.5 w-3.5" />
            )}
            <FileText className="h-3.5 w-3.5 hidden sm:inline" />
            <span>PDF</span>
          </button>
        </div>
      </div>

      {/* Mobile Pane Switcher */}
      <div className="md:hidden grid grid-cols-3 border-b border-slate-200 bg-white p-1 gap-1 shrink-0">
        {(
          [
            ["canvas", "Canvas"],
            ["tools", "Tools & Templates"],
            ["props", "Properties"],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            onClick={() => setMobilePane(id)}
            className={`rounded-md py-1.5 text-xs font-medium transition ${
              mobilePane === id
                ? "bg-teal-600 text-white shadow-sm"
                : "text-slate-600 hover:bg-slate-100"
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {/* Full Editor Workspace */}
      <div className="flex flex-1 flex-col md:flex-row overflow-hidden">
        <div className={`${mobilePane === "tools" ? "flex flex-1 overflow-hidden" : "hidden"} md:flex`}>
          <EditorToolbar />
        </div>
        <div className={`${mobilePane === "canvas" ? "flex flex-1 overflow-hidden" : "hidden"} md:flex md:flex-1`}>
          <SlipCanvas />
        </div>
        <div className={`${mobilePane === "props" ? "flex flex-1 overflow-hidden" : "hidden"} md:flex`}>
          <InspectorPanel />
        </div>
      </div>
    </div>
  );
}
