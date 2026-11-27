export type VoterStatus = "active" | "deleted" | "migrated";

export interface ProjectMeta {
  district: string;
  upazila: string;
  union_ward: string;
  municipality: string;
  post_office: string;
  post_code: string;
  voter_area: string;
  voter_area_code: string;
  center_name: string;
  serial_range: string;
  publish_date: string;
  total_voters: string;
  category_voters: string;
}

export interface Project {
  id: string;
  name: string;
  source_type: string;
  source_filename: string;
  meta: ProjectMeta;
  total_count: number;
  active_count: number;
  created_at: string;
  updated_at: string;
}

export interface Voter {
  id: string;
  project_id: string;
  serial_no: string;
  serial_num: number;
  name: string;
  voter_no: string;
  father_name: string;
  mother_name: string;
  occupation: string;
  dob: string;
  address: string;
  status: VoterStatus;
  is_selected: boolean;
}

export interface VoterQuery {
  project_id: string;
  search?: string;
  status?: string;
  serial_from?: number;
  serial_to?: number;
  page: number;
  page_size: number;
}

export interface VoterQueryResult {
  items: Voter[];
  total_matching: number;
  active_matching: number;
  selected_matching: number;
}

export interface PageConfig {
  page_size: string;
  page_width_mm: number;
  page_height_mm: number;
  columns: number;
  rows: number;
  margin_top_mm: number;
  margin_right_mm: number;
  margin_bottom_mm: number;
  margin_left_mm: number;
  gap_x_mm: number;
  gap_y_mm: number;
  show_crop_marks: boolean;
}

export type ElementKind =
  | "text"
  | "dynamic_text"
  | "image"
  | "rect"
  | "line"
  | "cut_line";

export interface CanvasElement {
  id: string;
  kind: ElementKind;
  name: string;
  x_mm: number;
  y_mm: number;
  width_mm: number;
  height_mm: number;
  rotation: number;
  visible: boolean;
  locked: boolean;
  opacity: number;
  text?: string | null;
  font_family?: string | null;
  font_size_pt?: number | null;
  font_weight?: string | null;
  font_style?: string | null;
  text_align?: string | null;
  line_height?: number | null;
  color?: string | null;
  fill?: string | null;
  stroke?: string | null;
  stroke_width_mm?: number | null;
  corner_radius_mm?: number | null;
  padding_mm?: number | null;
  dashed?: boolean | null;
  asset_id?: string | null;
  original_asset_id?: string | null;
  image_fit?: string | null;
  grayscale?: boolean | null;
}

export interface Template {
  id: string;
  name: string;
  page_config: PageConfig;
  elements: CanvasElement[];
  is_builtin: boolean;
  updated_at: string;
}

export interface Asset {
  id: string;
  name: string;
  kind: "image" | "font";
  category: string;
  is_favorite: boolean;
  file_path: string;
  mime_type: string;
  created_at: string;
}

export interface ColumnMapping {
  serial_no?: string | null;
  name?: string | null;
  voter_no?: string | null;
  father_name?: string | null;
  mother_name?: string | null;
  occupation?: string | null;
  dob?: string | null;
  address?: string | null;
  status?: string | null;
}

export interface SpreadsheetPreview {
  sheets: string[];
  active_sheet: string;
  headers: string[];
  sample_rows: string[][];
  total_rows: number;
  suggested_mapping: ColumnMapping;
}

export interface ExportRequest {
  project_id: string;
  template_id: string;
  output_path: string;
  format: "pdf" | "png";
  scope: "all_active" | "selected" | "range";
  serial_from?: number;
  serial_to?: number;
  chunk_pages?: number;
  single_voter_id?: string;
}

export interface ExportProgress {
  stage: string;
  current: number;
  total: number;
  message: string;
}

export interface ExportResult {
  output_paths: string[];
  voter_count: number;
  page_count: number;
  elapsed_ms: number;
}
