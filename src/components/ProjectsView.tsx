import { useEffect, useState } from "react";
import {
  FileSpreadsheet,
  FileText,
  FolderOpen,
  Loader2,
  Save,
  Trash2,
  Upload,
} from "lucide-react";
import { t } from "../lib/i18n";
import { api, pickFile } from "../lib/tauri";
import { useAppStore } from "../store/useAppStore";
import type { ColumnMapping, ProjectMeta, SpreadsheetPreview } from "../types/models";

export function ProjectsView() {
  const {
    lang,
    projects,
    activeProjectId,
    setActiveProjectId,
    refreshProjects,
    setActiveTab,
  } = useAppStore();

  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Excel mapping modal state
  const [excelPath, setExcelPath] = useState<string | null>(null);
  const [preview, setPreview] = useState<SpreadsheetPreview | null>(null);
  const [mapping, setMapping] = useState<ColumnMapping>({});
  const [excelProjName, setExcelProjName] = useState("");

  // Active project metadata editing
  const activeProject = projects.find((p) => p.id === activeProjectId) || null;
  const [metaName, setMetaName] = useState("");
  const [metaForm, setMetaForm] = useState<ProjectMeta | null>(null);
  const [metaSaved, setMetaSaved] = useState(false);

  useEffect(() => {
    if (activeProject) {
      setMetaName(activeProject.name);
      setMetaForm({ ...activeProject.meta });
    } else {
      setMetaForm(null);
    }
  }, [activeProjectId, activeProject?.updated_at]);

  const handleImportPdf = async () => {
    setError(null);
    try {
      const path = await pickFile([{ name: "PDF Files", extensions: ["pdf"] }]);
      if (!path) return;
      setBusy("Parsing EC Voter PDF...");
      const proj = await api.importPdfProject(path);
      await refreshProjects();
      setActiveProjectId(proj.id);
      setActiveTab("voters");
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const handleImportExcelPick = async () => {
    setError(null);
    try {
      const path = await pickFile([
        { name: "Spreadsheets", extensions: ["xlsx", "xls", "ods", "csv"] },
      ]);
      if (!path) return;
      setBusy("Reading spreadsheet...");
      const prev = await api.inspectSpreadsheet(path);
      setExcelPath(path);
      setPreview(prev);
      setMapping(prev.suggested_mapping);
      const base = path.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") || "Excel Project";
      setExcelProjName(base);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const handleSheetChange = async (sheet: string) => {
    if (!excelPath) return;
    const prev = await api.inspectSpreadsheet(excelPath, sheet);
    setPreview(prev);
    setMapping(prev.suggested_mapping);
  };

  const handleConfirmExcel = async () => {
    if (!excelPath || !preview) return;
    setError(null);
    try {
      setBusy("Importing spreadsheet rows...");
      const emptyMeta: ProjectMeta = {
        district: "",
        upazila: "",
        union_ward: "",
        municipality: "",
        post_office: "",
        post_code: "",
        voter_area: "",
        voter_area_code: "",
        center_name: "",
        serial_range: "",
        publish_date: "",
        total_voters: String(preview.total_rows),
        category_voters: "",
      };
      const proj = await api.importSpreadsheetProject(
        excelPath,
        preview.active_sheet,
        mapping,
        excelProjName,
        emptyMeta
      );
      setExcelPath(null);
      setPreview(null);
      await refreshProjects();
      setActiveProjectId(proj.id);
      setActiveTab("voters");
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const handleSaveMeta = async () => {
    if (!activeProject || !metaForm) return;
    await api.updateProjectMeta(activeProject.id, metaName, metaForm);
    await refreshProjects();
    setMetaSaved(true);
    setTimeout(() => setMetaSaved(false), 2000);
  };

  const handleDeleteProject = async (id: string) => {
    await api.deleteProject(id);
    await refreshProjects();
  };

  const mapField = (key: keyof ColumnMapping, label: string) => (
    <label className="flex flex-col gap-1 text-xs">
      <span className="font-medium text-slate-700">{label}</span>
      <select
        value={mapping[key] || ""}
        onChange={(e) => setMapping({ ...mapping, [key]: e.target.value || null })}
        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-sm"
      >
        <option value="">-- Skip --</option>
        {preview?.headers.map((h) => (
          <option key={h} value={h}>
            {h}
          </option>
        ))}
      </select>
    </label>
  );

  return (
    <div className="mx-auto w-full max-w-6xl space-y-6 p-4 md:p-6">
      {error && (
        <div className="rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800">
          {error}
        </div>
      )}

      {busy && (
        <div className="flex items-center gap-2 rounded-xl border border-teal-200 bg-teal-50 px-4 py-3 text-sm text-teal-800">
          <Loader2 className="h-4 w-4 animate-spin" />
          <span>{busy}</span>
        </div>
      )}

      {/* Import Cards */}
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <button
          onClick={handleImportPdf}
          disabled={!!busy}
          className="group flex items-start gap-4 rounded-2xl border-2 border-dashed border-slate-300 bg-white p-5 text-left transition hover:border-teal-500 hover:bg-teal-50/40"
        >
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-teal-100 text-teal-700 group-hover:bg-teal-600 group-hover:text-white">
            <FileText className="h-6 w-6" />
          </div>
          <div>
            <div className="flex items-center gap-2 font-semibold text-slate-900">
              <span>{t(lang, "importPdf")}</span>
              <Upload className="h-4 w-4 text-slate-400" />
            </div>
            <p className="mt-1 text-sm text-slate-600">{t(lang, "importPdfDesc")}</p>
          </div>
        </button>

        <button
          onClick={handleImportExcelPick}
          disabled={!!busy}
          className="group flex items-start gap-4 rounded-2xl border-2 border-dashed border-slate-300 bg-white p-5 text-left transition hover:border-emerald-500 hover:bg-emerald-50/40"
        >
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-emerald-100 text-emerald-700 group-hover:bg-emerald-600 group-hover:text-white">
            <FileSpreadsheet className="h-6 w-6" />
          </div>
          <div>
            <div className="flex items-center gap-2 font-semibold text-slate-900">
              <span>{t(lang, "importExcel")}</span>
              <Upload className="h-4 w-4 text-slate-400" />
            </div>
            <p className="mt-1 text-sm text-slate-600">{t(lang, "importExcelDesc")}</p>
          </div>
        </button>
      </div>

      {/* Saved Projects + Metadata */}
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
        <div className="space-y-3 lg:col-span-6">
          <h2 className="text-sm font-semibold uppercase tracking-wider text-slate-500">
            {t(lang, "savedProjects")}
          </h2>
          {projects.length === 0 ? (
            <div className="rounded-xl border border-slate-200 bg-white p-6 text-center text-sm text-slate-500">
              {t(lang, "noProjects")}
            </div>
          ) : (
            <div className="space-y-2.5">
              {projects.map((p) => {
                const isActive = p.id === activeProjectId;
                return (
                  <div
                    key={p.id}
                    onClick={() => setActiveProjectId(p.id)}
                    className={`cursor-pointer rounded-xl border p-4 transition ${
                      isActive
                        ? "border-teal-500 bg-teal-50/40 ring-1 ring-teal-500"
                        : "border-slate-200 bg-white hover:border-slate-300"
                    }`}
                  >
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0">
                        <div className="truncate font-semibold text-slate-900 font-bengali">
                          {p.name}
                        </div>
                        <div className="mt-1 flex flex-wrap items-center gap-2 text-xs text-slate-500">
                          <span className="rounded bg-slate-100 px-1.5 py-0.5 uppercase font-medium text-slate-700">
                            {p.source_type}
                          </span>
                          <span>
                            Active: <strong className="text-teal-700">{p.active_count}</strong> /{" "}
                            {p.total_count}
                          </span>
                          {p.meta.district && <span>• {p.meta.district}</span>}
                        </div>
                      </div>
                      <div className="flex items-center gap-1.5">
                        <button
                          onClick={(e) => {
                            e.stopPropagation();
                            setActiveProjectId(p.id);
                            setActiveTab("editor");
                          }}
                          className="inline-flex items-center gap-1 rounded-lg bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-slate-800"
                        >
                          <FolderOpen className="h-3.5 w-3.5" />
                          {t(lang, "openProject")}
                        </button>
                        <button
                          onClick={(e) => {
                            e.stopPropagation();
                            handleDeleteProject(p.id);
                          }}
                          className="rounded-lg p-1.5 text-slate-400 hover:bg-red-50 hover:text-red-600"
                          title="Delete Project"
                        >
                          <Trash2 className="h-4 w-4" />
                        </button>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>

        {/* Metadata Editor */}
        <div className="lg:col-span-6">
          {activeProject && metaForm && (
            <div className="rounded-2xl border border-slate-200 bg-white p-5 space-y-4">
              <div className="flex items-center justify-between">
                <h2 className="font-semibold text-slate-900">{t(lang, "projectMeta")}</h2>
                {metaSaved && (
                  <span className="text-xs font-medium text-teal-600">Saved!</span>
                )}
              </div>

              <div className="grid gap-3 sm:grid-cols-2">
                <label className="sm:col-span-2 flex flex-col gap-1 text-xs">
                  <span className="font-medium text-slate-600">Project Name</span>
                  <input
                    value={metaName}
                    onChange={(e) => setMetaName(e.target.value)}
                    className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-bengali"
                  />
                </label>
                <label className="sm:col-span-2 flex flex-col gap-1 text-xs">
                  <span className="font-medium text-slate-600">
                    Polling Center Name ({"{{center_name}}"})
                  </span>
                  <input
                    value={metaForm.center_name}
                    placeholder="যেমন: মেরিগোল্ড ইন্টারন্যাশনাল স্কুল, শ্যামলী"
                    onChange={(e) =>
                      setMetaForm({ ...metaForm, center_name: e.target.value })
                    }
                    className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-bengali"
                  />
                </label>
                {(
                  [
                    ["district", "District ({{district}})"],
                    ["upazila", "Upazila ({{upazila}})"],
                    ["union_ward", "Ward / Union ({{ward}})"],
                    ["voter_area", "Voter Area ({{voter_area}})"],
                    ["serial_range", "Serial Range ({{serial_range}})"],
                    ["publish_date", "Date ({{publish_date}})"],
                  ] as [keyof ProjectMeta, string][]
                ).map(([key, label]) => (
                  <label key={key} className="flex flex-col gap-1 text-xs">
                    <span className="font-medium text-slate-600">{label}</span>
                    <input
                      value={metaForm[key]}
                      onChange={(e) =>
                        setMetaForm({ ...metaForm, [key]: e.target.value })
                      }
                      className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-bengali"
                    />
                  </label>
                ))}
              </div>

              <button
                onClick={handleSaveMeta}
                className="inline-flex items-center gap-1.5 rounded-lg bg-teal-600 px-4 py-2 text-sm font-medium text-white hover:bg-teal-700"
              >
                <Save className="h-4 w-4" />
                {t(lang, "saveMeta")}
              </button>
            </div>
          )}
        </div>
      </div>

      {/* Excel Column Mapping Modal */}
      {preview && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
          <div className="max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-2xl bg-white p-6 shadow-xl space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-lg font-semibold text-slate-900">
                Map Spreadsheet Columns ({preview.total_rows} rows)
              </h3>
              <button
                onClick={() => setPreview(null)}
                className="text-sm text-slate-500 hover:text-slate-800"
              >
                Cancel
              </button>
            </div>

            <div className="grid gap-3 sm:grid-cols-2">
              <label className="flex flex-col gap-1 text-xs">
                <span className="font-medium text-slate-700">Project Name</span>
                <input
                  value={excelProjName}
                  onChange={(e) => setExcelProjName(e.target.value)}
                  className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm"
                />
              </label>
              {preview.sheets.length > 1 && (
                <label className="flex flex-col gap-1 text-xs">
                  <span className="font-medium text-slate-700">Worksheet</span>
                  <select
                    value={preview.active_sheet}
                    onChange={(e) => handleSheetChange(e.target.value)}
                    className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm"
                  >
                    {preview.sheets.map((s) => (
                      <option key={s} value={s}>
                        {s}
                      </option>
                    ))}
                  </select>
                </label>
              )}
            </div>

            <div className="grid gap-3 sm:grid-cols-3">
              {mapField("serial_no", "Serial No")}
              {mapField("name", "Voter Name *")}
              {mapField("voter_no", "Voter No")}
              {mapField("father_name", "Father / Husband")}
              {mapField("mother_name", "Mother Name")}
              {mapField("occupation", "Occupation")}
              {mapField("dob", "Date of Birth")}
              {mapField("address", "Address")}
              {mapField("status", "Status")}
            </div>

            <div className="overflow-x-auto rounded-lg border border-slate-200">
              <table className="w-full text-left text-xs">
                <thead className="bg-slate-50 text-slate-600">
                  <tr>
                    {preview.headers.map((h) => (
                      <th key={h} className="px-2.5 py-2 font-medium whitespace-nowrap">
                        {h}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {preview.sample_rows.slice(0, 4).map((r, i) => (
                    <tr key={i}>
                      {r.map((c, j) => (
                        <td key={j} className="px-2.5 py-1.5 whitespace-nowrap font-bengali">
                          {c}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div className="flex justify-end gap-2 pt-2">
              <button
                onClick={() => setPreview(null)}
                className="rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium text-slate-700"
              >
                Cancel
              </button>
              <button
                onClick={handleConfirmExcel}
                className="rounded-lg bg-teal-600 px-4 py-2 text-sm font-medium text-white hover:bg-teal-700"
              >
                Import Voters
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
