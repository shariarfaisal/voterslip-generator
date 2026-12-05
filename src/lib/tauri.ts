import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  Asset,
  ColumnMapping,
  ExportRequest,
  ExportResult,
  Project,
  ProjectMeta,
  SpreadsheetPreview,
  Template,
  Voter,
  VoterQuery,
  VoterQueryResult,
} from "../types/models";

export const api = {
  listProjects: () => invoke<Project[]>("list_projects"),
  importPdfProject: (path: string, projectName?: string) =>
    invoke<Project>("import_pdf_project", { path, projectName }),
  inspectSpreadsheet: (path: string, sheetName?: string) =>
    invoke<SpreadsheetPreview>("inspect_spreadsheet", { path, sheetName }),
  importSpreadsheetProject: (
    path: string,
    sheetName: string | undefined,
    mapping: ColumnMapping,
    projectName: string,
    meta: ProjectMeta
  ) =>
    invoke<Project>("import_spreadsheet_project", {
      path,
      sheetName,
      mapping,
      projectName,
      meta,
    }),
  updateProjectMeta: (projectId: string, name: string, meta: ProjectMeta) =>
    invoke<void>("update_project_meta", { projectId, name, meta }),
  deleteProject: (projectId: string) =>
    invoke<void>("delete_project", { projectId }),

  queryVoters: (query: VoterQuery) =>
    invoke<VoterQueryResult>("query_voters", { query }),
  upsertVoter: (voter: Voter) => invoke<void>("upsert_voter", { voter }),
  deleteVoter: (voterId: string) => invoke<void>("delete_voter", { voterId }),
  setVotersSelectedBulk: (
    projectId: string,
    selected: boolean,
    onlyActive: boolean
  ) =>
    invoke<void>("set_voters_selected_bulk", {
      projectId,
      selected,
      onlyActive,
    }),

  listTemplates: () => invoke<Template[]>("list_templates"),
  saveTemplate: (template: Template) =>
    invoke<Template>("save_template", { template }),
  deleteTemplate: (templateId: string) =>
    invoke<void>("delete_template", { templateId }),
  resetBuiltinTemplate: (templateId: string) =>
    invoke<Template>("reset_builtin_template", { templateId }),
  exportTemplateFile: (templateId: string, outputPath: string) =>
    invoke<void>("export_template_file", { templateId, outputPath }),
  importTemplateFile: (sourcePath: string) =>
    invoke<Template>("import_template_file", { sourcePath }),

  listAssets: () => invoke<Asset[]>("list_assets"),
  uploadAsset: (sourcePath: string, kind: "image" | "font", category?: string) =>
    invoke<Asset>("upload_asset", { sourcePath, kind, category }),
  readAssetBytes: (assetId: string) =>
    invoke<number[]>("read_asset_bytes", { assetId }),
  saveAssetBytes: (
    name: string,
    bytes: number[],
    kind: "image" | "font",
    category?: string
  ) => invoke<Asset>("save_asset_bytes", { name, bytes, kind, category }),
  removeAssetBgFast: (assetId: string, tolerance: number, feather: number) =>
    invoke<Asset>("remove_asset_bg_fast", { assetId, tolerance, feather }),
  updateAssetMeta: (assetId: string, category: string, isFavorite: boolean) =>
    invoke<void>("update_asset_meta", { assetId, category, isFavorite }),
  deleteAsset: (assetId: string) => invoke<void>("delete_asset", { assetId }),

  exportSlips: (req: ExportRequest) => invoke<ExportResult>("export_slips", { req }),
  exportPoster: (templateId: string, outputPath: string, format: "pdf" | "png") =>
    invoke<ExportResult>("export_poster", { templateId, outputPath, format }),
  printPdf: (path: string) => invoke<void>("print_pdf", { path }),
};

export async function pickFile(
  filters: { name: string; extensions: string[] }[]
): Promise<string | null> {
  const res = await open({ multiple: false, filters });
  return typeof res === "string" ? res : null;
}

export async function pickSaveFile(
  defaultName: string,
  filters: { name: string; extensions: string[] }[]
): Promise<string | null> {
  const res = await save({ defaultPath: defaultName, filters });
  return typeof res === "string" ? res : null;
}

export function assetToSrc(filePath: string): string {
  return convertFileSrc(filePath);
}
