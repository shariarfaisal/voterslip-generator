use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VoterStatus {
    Active,
    Deleted,
    Migrated,
}

impl VoterStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            VoterStatus::Active => "active",
            VoterStatus::Deleted => "deleted",
            VoterStatus::Migrated => "migrated",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "deleted" => VoterStatus::Deleted,
            "migrated" => VoterStatus::Migrated,
            _ => VoterStatus::Active,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectMeta {
    pub district: String,
    pub upazila: String,
    pub union_ward: String,
    pub municipality: String,
    pub post_office: String,
    pub post_code: String,
    pub voter_area: String,
    pub voter_area_code: String,
    pub center_name: String,
    pub serial_range: String,
    pub publish_date: String,
    pub total_voters: String,
    pub category_voters: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub source_type: String,
    pub source_filename: String,
    pub meta: ProjectMeta,
    pub total_count: i64,
    pub active_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voter {
    pub id: String,
    pub project_id: String,
    pub serial_no: String,
    pub serial_num: i64,
    pub name: String,
    pub voter_no: String,
    pub father_name: String,
    pub mother_name: String,
    pub occupation: String,
    pub dob: String,
    pub address: String,
    pub status: VoterStatus,
    pub is_selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoterQuery {
    pub project_id: String,
    pub search: Option<String>,
    pub status: Option<String>,
    pub serial_from: Option<i64>,
    pub serial_to: Option<i64>,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoterQueryResult {
    pub items: Vec<Voter>,
    pub total_matching: i64,
    pub active_matching: i64,
    pub selected_matching: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageConfig {
    pub page_size: String,
    pub page_width_mm: f64,
    pub page_height_mm: f64,
    pub columns: i64,
    pub rows: i64,
    pub margin_top_mm: f64,
    pub margin_right_mm: f64,
    pub margin_bottom_mm: f64,
    pub margin_left_mm: f64,
    pub gap_x_mm: f64,
    pub gap_y_mm: f64,
    pub show_crop_marks: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasElement {
    pub id: String,
    pub kind: String, // "text" | "dynamic_text" | "image" | "rect" | "line" | "cut_line"
    pub name: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub rotation: f64,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f64,
    // Text properties
    pub text: Option<String>,
    pub font_family: Option<String>,
    pub font_size_pt: Option<f64>,
    pub font_weight: Option<String>, // "normal" | "bold"
    pub font_style: Option<String>,  // "normal" | "italic"
    pub text_align: Option<String>,  // "left" | "center" | "right"
    pub line_height: Option<f64>,
    pub color: Option<String>,
    // Box / Shape properties
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width_mm: Option<f64>,
    pub corner_radius_mm: Option<f64>,
    pub padding_mm: Option<f64>,
    pub dashed: Option<bool>,
    // Image properties
    pub asset_id: Option<String>,
    #[serde(default)]
    pub original_asset_id: Option<String>,
    pub image_fit: Option<String>, // "cover" | "contain" | "fill"
    pub grayscale: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub page_config: PageConfig,
    pub elements: Vec<CanvasElement>,
    pub is_builtin: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    pub name: String,
    pub kind: String, // "image" | "font"
    #[serde(default = "default_asset_category")]
    pub category: String, // "symbols" | "banners" | "portraits" | "uploads" | "cutouts"
    #[serde(default)]
    pub is_favorite: bool,
    pub file_path: String,
    pub mime_type: String,
    pub created_at: String,
}

fn default_asset_category() -> String {
    "uploads".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnMapping {
    pub serial_no: Option<String>,
    pub name: Option<String>,
    pub voter_no: Option<String>,
    pub father_name: Option<String>,
    pub mother_name: Option<String>,
    pub occupation: Option<String>,
    pub dob: Option<String>,
    pub address: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpreadsheetPreview {
    pub sheets: Vec<String>,
    pub active_sheet: String,
    pub headers: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    pub total_rows: usize,
    pub suggested_mapping: ColumnMapping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRequest {
    pub project_id: String,
    pub template_id: String,
    pub output_path: String,
    pub format: String, // "pdf" | "png"
    pub scope: String,  // "all_active" | "selected" | "range"
    pub serial_from: Option<i64>,
    pub serial_to: Option<i64>,
    pub chunk_pages: Option<i64>,
    pub single_voter_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportProgress {
    pub stage: String,
    pub current: usize,
    pub total: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub output_paths: Vec<String>,
    pub voter_count: usize,
    pub page_count: usize,
    pub elapsed_ms: u128,
}
