import { useState } from "react";
import {
  Copy,
  Download,
  Eye,
  EyeOff,
  FilePlus2,
  FolderHeart,
  ImagePlus,
  Lock,
  Minus,
  Plus,
  RotateCcw,
  Save,
  Scissors,
  Square,
  Trash2,
  Type,
  Unlock,
  Upload,
  UserSquare2,
  ArrowUp,
  ArrowDown,
  Wrench,
} from "lucide-react";
import { t } from "../../lib/i18n";
import { api, pickFile, pickSaveFile } from "../../lib/tauri";
import { DYNAMIC_TOKENS } from "../../lib/tokens";
import { useAppStore } from "../../store/useAppStore";
import type { CanvasElement } from "../../types/models";
import { LibraryPanel } from "./LibraryPanel";

export function EditorToolbar() {
  const {
    lang,
    templates,
    activeTemplate,
    selectTemplate,
    updateActiveTemplate,
    refreshTemplates,
    refreshAssets,
    selectedElementId,
    setSelectedElementId,
    updateElement,
  } = useAppStore();

  const [sidebarMode, setSidebarMode] = useState<"tools" | "library">("tools");
  const [tplStatus, setTplStatus] = useState<string | null>(null);

  if (!activeTemplate) return null;

  const addEl = (el: CanvasElement) => {
    updateActiveTemplate((tpl) => ({
      ...tpl,
      elements: [...tpl.elements, el],
    }));
    setSelectedElementId(el.id);
  };

  const handleAddImage = async () => {
    const path = await pickFile([
      { name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "svg"] },
    ]);
    if (!path) return;
    const asset = await api.uploadAsset(path, "image");
    await refreshAssets();
    addEl({
      id: crypto.randomUUID(),
      kind: "image",
      name: asset.name,
      x_mm: 4,
      y_mm: 4,
      width_mm: 28,
      height_mm: 32,
      rotation: 0,
      visible: true,
      locked: false,
      opacity: 1,
      asset_id: asset.id,
      image_fit: "contain",
      grayscale: false,
      corner_radius_mm: 1,
    });
  };

  const handleUploadFont = async () => {
    const path = await pickFile([
      { name: "Fonts", extensions: ["ttf", "otf"] },
    ]);
    if (!path) return;
    const asset = await api.uploadAsset(path, "font");
    await refreshAssets();
    alert(`Font "${asset.name}" uploaded! Select it in the Font dropdown.`);
  };

  const handleAddText = () => {
    addEl({
      id: crypto.randomUUID(),
      kind: "text",
      name: "Text Label",
      x_mm: 10,
      y_mm: 10,
      width_mm: 60,
      height_mm: 10,
      rotation: 0,
      visible: true,
      locked: false,
      opacity: 1,
      text: "নতুন টেক্সট লিখুন",
      font_family: "Noto Sans Bengali",
      font_size_pt: 10,
      font_weight: "bold",
      font_style: "normal",
      text_align: "center",
      line_height: 1.25,
      color: "#111827",
      padding_mm: 1,
    });
  };

  const handleAddVoterBox = () => {
    addEl({
      id: crypto.randomUUID(),
      kind: "dynamic_text",
      name: "Voter Data Block",
      x_mm: 3,
      y_mm: 80,
      width_mm: 88,
      height_mm: 43,
      rotation: 0,
      visible: true,
      locked: false,
      opacity: 1,
      text: "{{serial}}. নাম: {{name}}\nভোটার নং: {{voter_no}}\nপিতা: {{father_name}}\nমাতা: {{mother_name}}\nপেশা: {{occupation}}, জন্ম তারিখ: {{dob}}\nঠিকানা: {{address}}",
      font_family: "Noto Sans Bengali",
      font_size_pt: 8.2,
      font_weight: "normal",
      font_style: "normal",
      text_align: "left",
      line_height: 1.38,
      color: "#111827",
      fill: "#ffffff",
      stroke: "#111827",
      stroke_width_mm: 0.35,
      corner_radius_mm: 1.2,
      padding_mm: 2.2,
    });
  };

  const handleInsertToken = (token: string) => {
    const sel = activeTemplate.elements.find((e) => e.id === selectedElementId);
    if (sel && (sel.kind === "text" || sel.kind === "dynamic_text" || sel.kind === "rect")) {
      updateElement(sel.id, {
        kind: sel.kind === "rect" ? "rect" : "dynamic_text",
        text: `${sel.text || ""}${sel.text ? " " : ""}${token}`,
      });
    } else {
      addEl({
        id: crypto.randomUUID(),
        kind: "dynamic_text",
        name: token,
        x_mm: 5,
        y_mm: 20,
        width_mm: 65,
        height_mm: 8,
        rotation: 0,
        visible: true,
        locked: false,
        opacity: 1,
        text: token,
        font_family: "Noto Sans Bengali",
        font_size_pt: 9,
        font_weight: "normal",
        font_style: "normal",
        text_align: "left",
        line_height: 1.3,
        color: "#111827",
        padding_mm: 0.5,
      });
    }
  };

  const handleSaveTemplate = async () => {
    const saved = await api.saveTemplate(activeTemplate);
    await refreshTemplates();
    selectTemplate(saved);
    setTplStatus("Saved locally");
    setTimeout(() => setTplStatus(null), 2000);
  };

  const handleDuplicate = async () => {
    const copy = {
      ...structuredClone(activeTemplate),
      id: crypto.randomUUID(),
      name: `${activeTemplate.name} (Copy)`,
      is_builtin: false,
    };
    const saved = await api.saveTemplate(copy);
    await refreshTemplates();
    selectTemplate(saved);
    setTplStatus("Saved as copy");
    setTimeout(() => setTplStatus(null), 2000);
  };

  const handleNewBlank = async () => {
    const blank = {
      ...structuredClone(activeTemplate),
      id: crypto.randomUUID(),
      name: `Custom Template ${templates.filter((x) => !x.is_builtin).length + 1}`,
      is_builtin: false,
      elements: [],
    };
    const saved = await api.saveTemplate(blank);
    await refreshTemplates();
    selectTemplate(saved);
  };

  const handleExportTemplate = async () => {
    await api.saveTemplate(activeTemplate);
    const safeName = activeTemplate.name
      .replace(/[^\w\u0980-\u09FF-]+/g, "_")
      .replace(/^_+|_+$/g, "");
    const outPath = await pickSaveFile(`${safeName || "template"}.vslip.json`, [
      { name: "VoterSlip Template", extensions: ["vslip.json", "json"] },
    ]);
    if (!outPath) return;
    await api.exportTemplateFile(activeTemplate.id, outPath);
    setTplStatus("Template exported");
    setTimeout(() => setTplStatus(null), 2500);
  };

  const handleImportTemplate = async () => {
    const path = await pickFile([
      { name: "VoterSlip Template", extensions: ["json"] },
    ]);
    if (!path) return;
    const imported = await api.importTemplateFile(path);
    await refreshTemplates();
    await refreshAssets();
    selectTemplate(imported);
    setTplStatus("Template imported");
    setTimeout(() => setTplStatus(null), 2500);
  };

  const handleDeleteCustomTemplate = async () => {
    if (activeTemplate.is_builtin) return;
    await api.deleteTemplate(activeTemplate.id);
    await refreshTemplates();
    const fallback = templates.find((x) => x.id === "builtin-classic-4up") ?? templates[0];
    if (fallback && fallback.id !== activeTemplate.id) {
      selectTemplate(fallback);
    }
  };

  const moveLayer = (idx: number, dir: -1 | 1) => {
    const target = idx + dir;
    if (target < 0 || target >= activeTemplate.elements.length) return;
    updateActiveTemplate((tpl) => {
      const els = [...tpl.elements];
      const [item] = els.splice(idx, 1);
      els.splice(target, 0, item);
      return { ...tpl, elements: els };
    });
  };

  return (
    <aside className="flex w-full md:w-64 shrink-0 flex-col border-b md:border-b-0 md:border-r border-slate-200 bg-white overflow-hidden">
      {/* Sidebar Mode Switcher */}
      <div className="grid grid-cols-2 border-b border-slate-200 bg-slate-50 p-1 gap-1 shrink-0">
        <button
          onClick={() => setSidebarMode("tools")}
          className={`flex items-center justify-center gap-1.5 rounded-md py-1.5 text-xs font-medium transition ${
            sidebarMode === "tools"
              ? "bg-white text-slate-900 shadow-sm"
              : "text-slate-600 hover:text-slate-900"
          }`}
        >
          <Wrench className="h-3.5 w-3.5" />
          Tools
        </button>
        <button
          onClick={() => setSidebarMode("library")}
          className={`flex items-center justify-center gap-1.5 rounded-md py-1.5 text-xs font-medium transition ${
            sidebarMode === "library"
              ? "bg-white text-teal-700 shadow-sm"
              : "text-slate-600 hover:text-slate-900"
          }`}
        >
          <FolderHeart className="h-3.5 w-3.5" />
          Library
        </button>
      </div>

      {sidebarMode === "library" ? (
        <LibraryPanel />
      ) : (
        <div className="flex flex-1 flex-col overflow-y-auto">
      {/* Template Management */}
      <div className="border-b border-slate-200 p-3 space-y-2">
        <select
          value={activeTemplate.id}
          onChange={(e) => {
            const found = templates.find((x) => x.id === e.target.value);
            if (found) selectTemplate(found);
          }}
          className="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-medium"
        >
          {templates.map((tpl) => (
            <option key={tpl.id} value={tpl.id}>
              {tpl.name}
            </option>
          ))}
        </select>
        <input
          type="text"
          value={activeTemplate.name}
          onChange={(e) =>
            updateActiveTemplate((tpl) => ({ ...tpl, name: e.target.value }), false)
          }
          placeholder="Template name..."
          className="w-full rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs text-slate-800 focus:border-teal-500 focus:bg-white focus:outline-none"
        />
        <div className="flex items-center gap-1.5">
          <button
            onClick={handleSaveTemplate}
            className="flex flex-1 items-center justify-center gap-1 rounded-lg bg-teal-600 px-2 py-1.5 text-xs font-medium text-white hover:bg-teal-700"
          >
            <Save className="h-3.5 w-3.5" />
            {t(lang, "saveTemplate")}
          </button>
          <button
            onClick={handleDuplicate}
            title="Save As Copy"
            className="rounded-lg border border-slate-300 p-1.5 text-slate-700 hover:bg-slate-50"
          >
            <Copy className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={handleNewBlank}
            title="Create New Blank Template"
            className="rounded-lg border border-slate-300 p-1.5 text-slate-700 hover:bg-slate-50"
          >
            <FilePlus2 className="h-3.5 w-3.5" />
          </button>
          {activeTemplate.is_builtin ? (
            <button
              onClick={async () => {
                const reset = await api.resetBuiltinTemplate(activeTemplate.id);
                await refreshTemplates();
                selectTemplate(reset);
              }}
              title="Reset Default Template"
              className="rounded-lg border border-slate-300 p-1.5 text-slate-700 hover:bg-slate-50"
            >
              <RotateCcw className="h-3.5 w-3.5" />
            </button>
          ) : (
            <button
              onClick={handleDeleteCustomTemplate}
              title="Delete Custom Template"
              className="rounded-lg border border-rose-200 p-1.5 text-rose-600 hover:bg-rose-50"
            >
              <Trash2 className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
        <div className="grid grid-cols-2 gap-1.5">
          <button
            onClick={handleImportTemplate}
            className="flex items-center justify-center gap-1 rounded-lg border border-slate-300 bg-white px-2 py-1.5 text-[11px] font-medium text-slate-700 hover:bg-slate-50"
          >
            <Upload className="h-3.5 w-3.5 text-teal-600" />
            Import
          </button>
          <button
            onClick={handleExportTemplate}
            className="flex items-center justify-center gap-1 rounded-lg border border-slate-300 bg-white px-2 py-1.5 text-[11px] font-medium text-slate-700 hover:bg-slate-50"
          >
            <Download className="h-3.5 w-3.5 text-slate-700" />
            Export
          </button>
        </div>
        {tplStatus && (
          <div className="text-[11px] font-medium text-emerald-700 bg-emerald-50 rounded px-2 py-1 text-center">
            {tplStatus}
          </div>
        )}
      </div>

      {/* Add Elements */}
      <div className="border-b border-slate-200 p-3 space-y-2">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
          Add Elements
        </div>
        <div className="grid grid-cols-2 gap-1.5">
          <button
            onClick={handleAddImage}
            className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <ImagePlus className="h-3.5 w-3.5 text-teal-600" />
            {t(lang, "addImage")}
          </button>
          <button
            onClick={handleAddText}
            className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <Type className="h-3.5 w-3.5 text-teal-600" />
            {t(lang, "addText")}
          </button>
          <button
            onClick={handleAddVoterBox}
            className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <UserSquare2 className="h-3.5 w-3.5 text-teal-600" />
            {t(lang, "addVoterBox")}
          </button>
          <button
            onClick={() =>
              addEl({
                id: crypto.randomUUID(),
                kind: "rect",
                name: "Rectangle / Badge",
                x_mm: 5,
                y_mm: 5,
                width_mm: 40,
                height_mm: 12,
                rotation: 0,
                visible: true,
                locked: false,
                opacity: 1,
                fill: "#f1f5f9",
                stroke: "#0f172a",
                stroke_width_mm: 0.35,
                corner_radius_mm: 1.5,
              })
            }
            className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <Square className="h-3.5 w-3.5 text-teal-600" />
            {t(lang, "addRect")}
          </button>
          <button
            onClick={() =>
              addEl({
                id: crypto.randomUUID(),
                kind: "line",
                name: "Divider Line",
                x_mm: 3,
                y_mm: 50,
                width_mm: 88,
                height_mm: 1,
                rotation: 0,
                visible: true,
                locked: false,
                opacity: 1,
                stroke: "#111827",
                stroke_width_mm: 0.35,
              })
            }
            className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <Minus className="h-3.5 w-3.5 text-teal-600" />
            {t(lang, "addLine")}
          </button>
          <button
            onClick={() =>
              addEl({
                id: crypto.randomUUID(),
                kind: "cut_line",
                name: "Scissors Cut Line",
                x_mm: 2,
                y_mm: 60,
                width_mm: 90,
                height_mm: 4,
                rotation: 0,
                visible: true,
                locked: false,
                opacity: 1,
                text: "✂",
                color: "#111827",
                stroke: "#111827",
                stroke_width_mm: 0.3,
                dashed: true,
              })
            }
            className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <Scissors className="h-3.5 w-3.5 text-teal-600" />
            {t(lang, "addCutLine")}
          </button>
        </div>

        <div className="grid grid-cols-2 gap-1.5 mt-1.5">
          <button
            onClick={() => setSidebarMode("library")}
            className="flex items-center justify-center gap-1.5 rounded-lg border border-teal-200 bg-teal-50/70 px-2.5 py-1.5 text-xs font-medium text-teal-800 hover:bg-teal-100"
          >
            <FolderHeart className="h-3.5 w-3.5" />
            Image Library
          </button>
          <button
            onClick={handleUploadFont}
            className="flex items-center justify-center gap-1 rounded-lg border border-dashed border-slate-300 px-2 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-50"
          >
            <Plus className="h-3.5 w-3.5" />
            {t(lang, "uploadFont")}
          </button>
        </div>
      </div>

      {/* Dynamic Tokens */}
      <div className="border-b border-slate-200 p-3 space-y-2">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
          {t(lang, "dynamicFields")}
        </div>
        <div className="flex flex-wrap gap-1">
          {DYNAMIC_TOKENS.map((tk) => (
            <button
              key={tk.token}
              onClick={() => handleInsertToken(tk.token)}
              className="rounded bg-slate-100 px-2 py-1 text-[11px] font-medium text-slate-700 hover:bg-teal-100 hover:text-teal-800 font-bengali"
              title={tk.token}
            >
              {lang === "bn" ? tk.labelBn : tk.labelEn}
            </button>
          ))}
        </div>
      </div>

      {/* Layers */}
      <div className="flex-1 p-3 space-y-1.5">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
          {t(lang, "layers")} ({activeTemplate.elements.length})
        </div>
        <div className="space-y-1">
          {[...activeTemplate.elements].reverse().map((el, revIdx) => {
            const realIdx = activeTemplate.elements.length - 1 - revIdx;
            const isSel = el.id === selectedElementId;
            return (
              <div
                key={el.id}
                onClick={() => setSelectedElementId(el.id)}
                className={`flex items-center justify-between rounded-lg px-2 py-1.5 text-xs cursor-pointer ${
                  isSel ? "bg-teal-50 text-teal-900 ring-1 ring-teal-500" : "hover:bg-slate-50 text-slate-700"
                }`}
              >
                <span className="truncate flex-1 font-medium">{el.name}</span>
                <div className="flex items-center gap-0.5 ml-1">
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      moveLayer(realIdx, 1);
                    }}
                    className="p-0.5 text-slate-400 hover:text-slate-700"
                  >
                    <ArrowUp className="h-3 w-3" />
                  </button>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      moveLayer(realIdx, -1);
                    }}
                    className="p-0.5 text-slate-400 hover:text-slate-700"
                  >
                    <ArrowDown className="h-3 w-3" />
                  </button>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      updateElement(el.id, { visible: !el.visible });
                    }}
                    className="p-0.5 text-slate-400 hover:text-slate-700"
                  >
                    {el.visible ? <Eye className="h-3 w-3" /> : <EyeOff className="h-3 w-3" />}
                  </button>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      updateElement(el.id, { locked: !el.locked });
                    }}
                    className="p-0.5 text-slate-400 hover:text-slate-700"
                  >
                    {el.locked ? <Lock className="h-3 w-3" /> : <Unlock className="h-3 w-3" />}
                  </button>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      updateActiveTemplate((tpl) => ({
                        ...tpl,
                        elements: tpl.elements.filter((x) => x.id !== el.id),
                      }));
                      if (isSel) setSelectedElementId(null);
                    }}
                    className="p-0.5 text-slate-400 hover:text-rose-600"
                  >
                    <Trash2 className="h-3 w-3" />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>
        </div>
      )}
    </aside>
  );
}
