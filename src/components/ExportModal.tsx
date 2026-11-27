import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { openPath } from "@tauri-apps/plugin-opener";
import { CheckCircle2, Download, Loader2, Printer, X } from "lucide-react";
import { api, pickSaveFile } from "../lib/tauri";
import { useAppStore } from "../store/useAppStore";
import type { ExportProgress, ExportResult } from "../types/models";

export function ExportModal() {
  const {
    exportOpen,
    setExportOpen,
    projects,
    activeProjectId,
    activeTemplate,
    previewVoters,
    previewVoterIdx,
  } = useAppStore();

  const activeProject = projects.find((p) => p.id === activeProjectId);
  const [format, setFormat] = useState<"pdf" | "png">("pdf");
  const [scope, setScope] = useState<"all_active" | "selected" | "range">("all_active");
  const [serialFrom, setSerialFrom] = useState("");
  const [serialTo, setSerialTo] = useState("");
  const [chunkPages, setChunkPages] = useState("");
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<ExportProgress | null>(null);
  const [result, setResult] = useState<ExportResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const unlisten = listen<ExportProgress>("export-progress", (e) => {
      setProgress(e.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  if (!exportOpen || !activeProject || !activeTemplate) return null;

  const handleExport = async (autoPrint = false) => {
    setError(null);
    setResult(null);
    try {
      // Save any unsaved template edits first so export matches canvas
      await api.saveTemplate(activeTemplate);

      const defaultName =
        format === "pdf"
          ? `${activeProject.name.replace(/[^\w\u0980-\u09FF-]+/g, "_")}_slips.pdf`
          : `slip_preview.png`;

      const outPath = await pickSaveFile(defaultName, [
        {
          name: format === "pdf" ? "PDF Document" : "PNG Image",
          extensions: [format],
        },
      ]);
      if (!outPath) return;

      setBusy(true);
      const res = await api.exportSlips({
        project_id: activeProject.id,
        template_id: activeTemplate.id,
        output_path: outPath,
        format,
        scope,
        serial_from: scope === "range" && serialFrom ? Number(serialFrom) : undefined,
        serial_to: scope === "range" && serialTo ? Number(serialTo) : undefined,
        chunk_pages: chunkPages ? Number(chunkPages) : undefined,
        single_voter_id:
          format === "png" ? previewVoters[previewVoterIdx]?.id : undefined,
      });
      setResult(res);
      if (autoPrint && res.output_paths[0]) {
        await api.printPdf(res.output_paths[0]);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
      <div className="w-full max-w-lg rounded-2xl bg-white p-6 shadow-xl space-y-4">
        <div className="flex items-center justify-between">
          <h3 className="text-lg font-semibold text-slate-900">
            Export & Print Voter Slips
          </h3>
          <button
            onClick={() => setExportOpen(false)}
            className="rounded-lg p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-700"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        <div className="rounded-xl bg-slate-50 p-3 text-xs text-slate-600 space-y-1">
          <div>
            <strong>Project:</strong> {activeProject.name} ({activeProject.active_count} active)
          </div>
          <div>
            <strong>Template:</strong> {activeTemplate.name} ({activeTemplate.page_config.columns}×
            {activeTemplate.page_config.rows} per {activeTemplate.page_config.page_size})
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <label className="flex flex-col gap-1 text-xs">
            <span className="font-medium text-slate-700">Output Format</span>
            <select
              value={format}
              onChange={(e) => setFormat(e.target.value as "pdf" | "png")}
              className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
            >
              <option value="pdf">Print-Ready Vector PDF</option>
              <option value="png">Single Slip PNG (WhatsApp/Share)</option>
            </select>
          </label>

          {format === "pdf" && (
            <label className="flex flex-col gap-1 text-xs">
              <span className="font-medium text-slate-700">Voter Scope</span>
              <select
                value={scope}
                onChange={(e) =>
                  setScope(e.target.value as "all_active" | "selected" | "range")
                }
                className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
              >
                <option value="all_active">All Active Voters ({activeProject.active_count})</option>
                <option value="selected">Checked / Selected Voters Only</option>
                <option value="range">Custom Serial Range</option>
              </select>
            </label>
          )}
        </div>

        {format === "pdf" && scope === "range" && (
          <div className="grid grid-cols-2 gap-3">
            <input
              type="number"
              placeholder="From Serial (e.g. 1)"
              value={serialFrom}
              onChange={(e) => setSerialFrom(e.target.value)}
              className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm"
            />
            <input
              type="number"
              placeholder="To Serial (e.g. 200)"
              value={serialTo}
              onChange={(e) => setSerialTo(e.target.value)}
              className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
        )}

        {format === "pdf" && (
          <label className="flex flex-col gap-1 text-xs">
            <span className="font-medium text-slate-700">
              Split into chunks of N pages (optional, e.g. 50 for older printers)
            </span>
            <input
              type="number"
              placeholder="Leave blank for single PDF"
              value={chunkPages}
              onChange={(e) => setChunkPages(e.target.value)}
              className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm"
            />
          </label>
        )}

        {busy && (
          <div className="flex items-center gap-2 rounded-xl border border-teal-200 bg-teal-50 px-3 py-2.5 text-xs text-teal-800">
            <Loader2 className="h-4 w-4 animate-spin" />
            <span>{progress?.message || "Generating vector slips..."}</span>
          </div>
        )}

        {error && (
          <div className="rounded-xl border border-red-200 bg-red-50 px-3 py-2.5 text-xs text-red-700">
            {error}
          </div>
        )}

        {result && (
          <div className="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-xs text-emerald-900 space-y-2">
            <div className="flex items-center gap-1.5 font-semibold">
              <CheckCircle2 className="h-4 w-4 text-emerald-600" />
              Generated {result.voter_count} slips ({result.page_count} pages) in{" "}
              {result.elapsed_ms} ms!
            </div>
            <div className="flex flex-wrap gap-2">
              {result.output_paths.map((p) => (
                <button
                  key={p}
                  onClick={() => openPath(p)}
                  className="rounded bg-emerald-700 px-2.5 py-1 text-white hover:bg-emerald-800"
                >
                  Open {p.split(/[\\/]/).pop()}
                </button>
              ))}
            </div>
          </div>
        )}

        <div className="flex justify-end gap-2 pt-2">
          <button
            disabled={busy}
            onClick={() => handleExport(true)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-40"
          >
            <Printer className="h-4 w-4" />
            Save & Print
          </button>
          <button
            disabled={busy}
            onClick={() => handleExport(false)}
            className="inline-flex items-center gap-1.5 rounded-lg bg-teal-600 px-4 py-2 text-sm font-medium text-white hover:bg-teal-700 disabled:opacity-40"
          >
            <Download className="h-4 w-4" />
            Download {format.toUpperCase()}
          </button>
        </div>
      </div>
    </div>
  );
}
