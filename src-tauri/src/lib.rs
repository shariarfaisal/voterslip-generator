pub mod bg_remove;
pub mod db;
pub mod ec_bangla;
pub mod excel_parser;
pub mod models;
pub mod pdf_parser;
pub mod typst_export;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

use crate::models::{
    Asset, ColumnMapping, ExportProgress, ExportRequest, ExportResult, Project, ProjectMeta,
    SpreadsheetPreview, Template, Voter, VoterQuery, VoterQueryResult,
};

pub struct AppState {
    pub db: Mutex<Connection>,
    pub data_dir: PathBuf,
    pub font_dirs: Vec<PathBuf>,
}

#[tauri::command]
fn list_projects(state: State<'_, AppState>) -> Result<Vec<Project>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_projects(&conn)
}

#[tauri::command]
fn import_pdf_project(
    path: String,
    project_name: Option<String>,
    state: State<'_, AppState>,
) -> Result<Project, String> {
    let p = Path::new(&path);
    let project_id = Uuid::new_v4().to_string();
    let (meta, voters) = pdf_parser::parse_ec_pdf(p, &project_id)?;

    let filename = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("voter_list.pdf")
        .to_string();
    let name = project_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            if !meta.voter_area.is_empty() {
                format!("{} ({})", meta.voter_area, meta.union_ward)
            } else {
                filename.clone()
            }
        });

    let now = Utc::now().to_rfc3339();
    let active_count = voters
        .iter()
        .filter(|v| v.status == models::VoterStatus::Active)
        .count() as i64;
    let project = Project {
        id: project_id,
        name,
        source_type: "pdf".into(),
        source_filename: filename,
        meta,
        total_count: voters.len() as i64,
        active_count,
        created_at: now.clone(),
        updated_at: now,
    };

    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_project_with_voters(&mut conn, &project, &voters)?;
    Ok(project)
}

#[tauri::command]
fn inspect_spreadsheet(
    path: String,
    sheet_name: Option<String>,
) -> Result<SpreadsheetPreview, String> {
    excel_parser::inspect_spreadsheet(Path::new(&path), sheet_name.as_deref())
}

#[tauri::command]
fn import_spreadsheet_project(
    path: String,
    sheet_name: Option<String>,
    mapping: ColumnMapping,
    project_name: String,
    meta: ProjectMeta,
    state: State<'_, AppState>,
) -> Result<Project, String> {
    let p = Path::new(&path);
    let project_id = Uuid::new_v4().to_string();
    let voters =
        excel_parser::parse_spreadsheet(p, sheet_name.as_deref(), &mapping, &project_id)?;
    if voters.is_empty() {
        return Err("No valid voter rows found with the selected column mapping".into());
    }

    let filename = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("voters.xlsx")
        .to_string();
    let now = Utc::now().to_rfc3339();
    let active_count = voters
        .iter()
        .filter(|v| v.status == models::VoterStatus::Active)
        .count() as i64;
    let project = Project {
        id: project_id,
        name: if project_name.trim().is_empty() {
            filename.clone()
        } else {
            project_name
        },
        source_type: "excel".into(),
        source_filename: filename,
        meta,
        total_count: voters.len() as i64,
        active_count,
        created_at: now.clone(),
        updated_at: now,
    };

    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_project_with_voters(&mut conn, &project, &voters)?;
    Ok(project)
}

#[tauri::command]
fn update_project_meta(
    project_id: String,
    name: String,
    meta: ProjectMeta,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_project_meta(&conn, &project_id, &name, &meta)
}

#[tauri::command]
fn delete_project(project_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_project(&conn, &project_id)
}

#[tauri::command]
fn query_voters(query: VoterQuery, state: State<'_, AppState>) -> Result<VoterQueryResult, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::query_voters(&conn, &query)
}

#[tauri::command]
fn upsert_voter(voter: Voter, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::upsert_voter(&conn, &voter)
}

#[tauri::command]
fn delete_voter(voter_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_voter(&conn, &voter_id)
}

#[tauri::command]
fn set_voters_selected_bulk(
    project_id: String,
    selected: bool,
    only_active: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::set_voters_selected_bulk(&conn, &project_id, selected, only_active)
}

#[tauri::command]
fn list_templates(state: State<'_, AppState>) -> Result<Vec<Template>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_templates(&conn)
}

#[tauri::command]
fn save_template(mut template: Template, state: State<'_, AppState>) -> Result<Template, String> {
    template.updated_at = Utc::now().to_rfc3339();
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_template(&conn, &template)?;
    Ok(template)
}

#[tauri::command]
fn delete_template(template_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_template(&conn, &template_id)
}

#[tauri::command]
fn reset_builtin_template(template_id: String, state: State<'_, AppState>) -> Result<Template, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::reset_builtin_template(&conn, &template_id)
}

#[tauri::command]
fn list_assets(state: State<'_, AppState>) -> Result<Vec<Asset>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_assets(&conn)
}

#[tauri::command]
fn upload_asset(
    source_path: String,
    kind: String,
    category: Option<String>,
    state: State<'_, AppState>,
) -> Result<Asset, String> {
    let src = Path::new(&source_path);
    if !src.exists() {
        return Err("Selected file does not exist".into());
    }
    let id = Uuid::new_v4().to_string();
    let name = src
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("asset")
        .to_string();
    let ext = src
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("bin")
        .to_lowercase();

    let sub_dir = if kind == "font" { "fonts" } else { "images" };
    let target_dir = state.data_dir.join("assets").join(sub_dir);
    std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    let dst = target_dir.join(format!("{id}.{ext}"));
    std::fs::copy(src, &dst).map_err(|e| e.to_string())?;

    let mime_type = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
    .to_string();

    let asset = Asset {
        id,
        name,
        kind,
        category: category.unwrap_or_else(|| "uploads".into()),
        is_favorite: false,
        file_path: dst.to_string_lossy().to_string(),
        mime_type,
        created_at: Utc::now().to_rfc3339(),
    };

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_asset(&conn, &asset)?;
    Ok(asset)
}

#[tauri::command]
fn read_asset_bytes(asset_id: String, state: State<'_, AppState>) -> Result<Vec<u8>, String> {
    let asset = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::get_asset_by_id(&conn, &asset_id)?
    };
    std::fs::read(&asset.file_path).map_err(|e| format!("Failed to read asset bytes: {e}"))
}

#[tauri::command]
fn save_asset_bytes(
    name: String,
    bytes: Vec<u8>,
    kind: String,
    category: Option<String>,
    state: State<'_, AppState>,
) -> Result<Asset, String> {
    let id = Uuid::new_v4().to_string();
    let target_dir = state.data_dir.join("assets").join("images");
    std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    let dst = target_dir.join(format!("{id}.png"));
    std::fs::write(&dst, &bytes).map_err(|e| e.to_string())?;

    let asset = Asset {
        id,
        name,
        kind,
        category: category.unwrap_or_else(|| "cutouts".into()),
        is_favorite: false,
        file_path: dst.to_string_lossy().to_string(),
        mime_type: "image/png".into(),
        created_at: Utc::now().to_rfc3339(),
    };
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_asset(&conn, &asset)?;
    Ok(asset)
}

#[tauri::command]
fn remove_asset_bg_fast(
    asset_id: String,
    tolerance: u8,
    feather: u8,
    state: State<'_, AppState>,
) -> Result<Asset, String> {
    let src_asset = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::get_asset_by_id(&conn, &asset_id)?
    };
    let raw = std::fs::read(&src_asset.file_path)
        .map_err(|e| format!("Failed to read image file: {e}"))?;
    let out_png = bg_remove::remove_solid_background(&raw, tolerance, feather)?;

    let stem = Path::new(&src_asset.name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let new_name = format!("{stem}_nobg.png");

    let id = Uuid::new_v4().to_string();
    let target_dir = state.data_dir.join("assets").join("images");
    std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    let dst = target_dir.join(format!("{id}.png"));
    std::fs::write(&dst, &out_png).map_err(|e| e.to_string())?;

    let asset = Asset {
        id,
        name: new_name,
        kind: "image".into(),
        category: "cutouts".into(),
        is_favorite: false,
        file_path: dst.to_string_lossy().to_string(),
        mime_type: "image/png".into(),
        created_at: Utc::now().to_rfc3339(),
    };
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_asset(&conn, &asset)?;
    Ok(asset)
}

#[tauri::command]
fn update_asset_meta(
    asset_id: String,
    category: String,
    is_favorite: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_asset_meta(&conn, &asset_id, &category, is_favorite)
}

#[tauri::command]
fn delete_asset(asset_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_asset(&conn, &asset_id)
}

#[tauri::command]
async fn export_slips(
    app: AppHandle,
    req: ExportRequest,
    state: State<'_, AppState>,
) -> Result<ExportResult, String> {
    let (project, template, voters, assets) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let projects = db::list_projects(&conn)?;
        let project = projects
            .into_iter()
            .find(|p| p.id == req.project_id)
            .ok_or_else(|| "Project not found".to_string())?;
        let templates = db::list_templates(&conn)?;
        let template = templates
            .into_iter()
            .find(|t| t.id == req.template_id)
            .ok_or_else(|| "Template not found".to_string())?;
        let voters = db::get_voters_for_export(
            &conn,
            &req.project_id,
            &req.scope,
            req.serial_from,
            req.serial_to,
            req.single_voter_id.as_deref(),
        )?;
        let assets = db::list_assets(&conn)?;
        (project, template, voters, assets)
    };

    let _ = app.emit(
        "export-progress",
        ExportProgress {
            stage: "compiling".into(),
            current: 0,
            total: voters.len(),
            message: format!("Compiling {} voter slips...", voters.len()),
        },
    );

    let mut font_dirs = state.font_dirs.clone();
    font_dirs.push(state.data_dir.join("assets").join("fonts"));
    let work_root = state.data_dir.join("tmp_exports");
    let out_path = PathBuf::from(&req.output_path);
    let chunk_pages = req.chunk_pages.map(|c| c.max(1) as usize);

    let res = typst_export::export_slips(
        &template,
        &project,
        &voters,
        &assets,
        &font_dirs,
        &out_path,
        &req.format,
        chunk_pages,
        &work_root,
    )?;

    let _ = app.emit(
        "export-progress",
        ExportProgress {
            stage: "done".into(),
            current: voters.len(),
            total: voters.len(),
            message: format!("Generated {} pages in {} ms", res.page_count, res.elapsed_ms),
        },
    );

    Ok(res)
}

#[tauri::command]
fn export_poster(
    state: State<'_, AppState>,
    template_id: String,
    output_path: String,
    format: String,
) -> Result<ExportResult, String> {
    let (template, assets) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let tpl = db::list_templates(&conn)?
            .into_iter()
            .find(|t| t.id == template_id)
            .ok_or_else(|| "Template not found".to_string())?;
        let assets = db::list_assets(&conn)?;
        (tpl, assets)
    };

    let dummy_project = Project {
        id: "poster-standalone".into(),
        name: template.name.clone(),
        source_type: "poster".into(),
        source_filename: "".into(),
        meta: ProjectMeta::default(),
        total_count: 1,
        active_count: 1,
        created_at: "".into(),
        updated_at: "".into(),
    };
    let dummy_voter = Voter {
        id: "poster-voter".into(),
        project_id: "poster-standalone".into(),
        serial_no: "".into(),
        serial_num: 1,
        name: "".into(),
        voter_no: "".into(),
        father_name: "".into(),
        mother_name: "".into(),
        occupation: "".into(),
        dob: "".into(),
        address: "".into(),
        status: models::VoterStatus::Active,
        is_selected: true,
    };

    let mut font_dirs = state.font_dirs.clone();
    font_dirs.push(state.data_dir.join("assets").join("fonts"));
    let work_root = state.data_dir.join("tmp_exports");
    let out_path = PathBuf::from(&output_path);

    typst_export::export_slips(
        &template,
        &dummy_project,
        &[dummy_voter],
        &assets,
        &font_dirs,
        &out_path,
        &format,
        None,
        &work_root,
    )
}

#[derive(serde::Serialize, serde::Deserialize)]
struct EmbeddedAsset {
    id: String,
    name: String,
    kind: String,
    category: String,
    mime_type: String,
    bytes: Vec<u8>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct TemplateBundle {
    format: String,
    template: Template,
    #[serde(default)]
    embedded_assets: Vec<EmbeddedAsset>,
}

#[tauri::command]
fn export_template_file(
    state: State<'_, AppState>,
    template_id: String,
    output_path: String,
) -> Result<(), String> {
    let (template, assets) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let tpl = db::list_templates(&conn)?
            .into_iter()
            .find(|t| t.id == template_id)
            .ok_or_else(|| "Template not found".to_string())?;
        let assets = db::list_assets(&conn)?;
        (tpl, assets)
    };

    let mut needed_ids = std::collections::HashSet::new();
    for el in &template.elements {
        if let Some(aid) = &el.asset_id {
            if !aid.starts_with("builtin-") {
                needed_ids.insert(aid.clone());
            }
        }
        if let Some(oaid) = &el.original_asset_id {
            if !oaid.starts_with("builtin-") {
                needed_ids.insert(oaid.clone());
            }
        }
    }

    let mut embedded_assets = Vec::new();
    for a in assets {
        if needed_ids.contains(&a.id) {
            if let Ok(bytes) = std::fs::read(&a.file_path) {
                embedded_assets.push(EmbeddedAsset {
                    id: a.id,
                    name: a.name,
                    kind: a.kind,
                    category: a.category,
                    mime_type: a.mime_type,
                    bytes,
                });
            }
        }
    }

    let bundle = TemplateBundle {
        format: "voterslip-template-v1".into(),
        template,
        embedded_assets,
    };
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    std::fs::write(&output_path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn import_template_file(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<Template, String> {
    let raw = std::fs::read_to_string(&source_path).map_err(|e| e.to_string())?;
    let (mut tpl, embedded) = if let Ok(bundle) = serde_json::from_str::<TemplateBundle>(&raw) {
        (bundle.template, bundle.embedded_assets)
    } else if let Ok(plain) = serde_json::from_str::<Template>(&raw) {
        (plain, Vec::new())
    } else {
        return Err("Invalid template file format".into());
    };

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let assets_dir = state.data_dir.join("assets").join("uploads");
    std::fs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;

    let mut id_map = std::collections::HashMap::new();
    let now = chrono::Utc::now().to_rfc3339();
    for ea in embedded {
        let new_id = uuid::Uuid::new_v4().to_string();
        let ext = if ea.mime_type.contains("jpeg") {
            "jpg"
        } else if ea.mime_type.contains("webp") {
            "webp"
        } else if ea.mime_type.contains("svg") {
            "svg"
        } else {
            "png"
        };
        let dest = assets_dir.join(format!("{new_id}.{ext}"));
        std::fs::write(&dest, &ea.bytes).map_err(|e| e.to_string())?;
        let asset = Asset {
            id: new_id.clone(),
            name: ea.name,
            kind: ea.kind,
            category: ea.category,
            is_favorite: false,
            file_path: dest.to_string_lossy().to_string(),
            mime_type: ea.mime_type,
            created_at: now.clone(),
        };
        db::save_asset(&conn, &asset)?;
        id_map.insert(ea.id, new_id);
    }

    tpl.id = uuid::Uuid::new_v4().to_string();
    tpl.is_builtin = false;
    tpl.updated_at = now;
    for el in &mut tpl.elements {
        if let Some(aid) = &el.asset_id {
            if let Some(mapped) = id_map.get(aid) {
                el.asset_id = Some(mapped.clone());
            }
        }
        if let Some(oaid) = &el.original_asset_id {
            if let Some(mapped) = id_map.get(oaid) {
                el.original_asset_id = Some(mapped.clone());
            }
        }
    }

    db::save_template(&conn, &tpl)?;
    Ok(tpl)
}

#[tauri::command]
fn print_pdf(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("open")
            .arg(&path)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Failed to open PDF for printing".into());
        }
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &path])
            .status()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&path)
            .status()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let db_path = data_dir.join("voterslip.db");
            let conn = db::init_db(&db_path).expect("Failed to initialize SQLite database");

            let mut font_dirs = Vec::new();
            let mut asset_dirs = Vec::new();
            if let Ok(res_dir) = app.path().resource_dir() {
                let typst_name = if cfg!(windows) { "typst.exe" } else { "typst" };
                typst_export::set_bundled_typst(
                    res_dir.join("resources").join("bin").join(typst_name),
                );
                font_dirs.push(res_dir.join("resources").join("fonts"));
                font_dirs.push(res_dir.join("fonts"));
                asset_dirs.push(res_dir.join("resources").join("assets"));
                asset_dirs.push(res_dir.join("assets"));
            }
            // Dev fallback
            font_dirs.push(PathBuf::from("resources/fonts"));
            font_dirs.push(PathBuf::from("src-tauri/resources/fonts"));
            asset_dirs.push(PathBuf::from("resources/assets"));
            asset_dirs.push(PathBuf::from("src-tauri/resources/assets"));

            let _ = db::seed_builtin_assets(&conn, &asset_dirs);

            app.manage(AppState {
                db: Mutex::new(conn),
                data_dir,
                font_dirs,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_projects,
            import_pdf_project,
            inspect_spreadsheet,
            import_spreadsheet_project,
            update_project_meta,
            delete_project,
            query_voters,
            upsert_voter,
            delete_voter,
            set_voters_selected_bulk,
            list_templates,
            save_template,
            delete_template,
            reset_builtin_template,
            list_assets,
            upload_asset,
            read_asset_bytes,
            save_asset_bytes,
            remove_asset_bg_fast,
            update_asset_meta,
            delete_asset,
            export_slips,
            export_poster,
            export_template_file,
            import_template_file,
            print_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoterSlip Studio");
}
