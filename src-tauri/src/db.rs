use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::models::{
    Asset, CanvasElement, PageConfig, Project, ProjectMeta, Template, Voter, VoterQuery,
    VoterQueryResult, VoterStatus,
};

pub fn init_db(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            source_type TEXT NOT NULL,
            source_filename TEXT NOT NULL,
            meta_json TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS voters (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
            serial_no TEXT NOT NULL,
            serial_num INTEGER NOT NULL,
            name TEXT NOT NULL,
            voter_no TEXT NOT NULL,
            father_name TEXT NOT NULL,
            mother_name TEXT NOT NULL,
            occupation TEXT NOT NULL,
            dob TEXT NOT NULL,
            address TEXT NOT NULL,
            status TEXT NOT NULL,
            is_selected INTEGER NOT NULL DEFAULT 1
        );
        CREATE INDEX IF NOT EXISTS idx_voters_project_serial ON voters(project_id, serial_num);

        CREATE TABLE IF NOT EXISTS templates (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            page_config_json TEXT NOT NULL,
            elements_json TEXT NOT NULL,
            is_builtin INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS assets (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            kind TEXT NOT NULL,
            category TEXT NOT NULL DEFAULT 'uploads',
            is_favorite INTEGER NOT NULL DEFAULT 0,
            file_path TEXT NOT NULL,
            mime_type TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| e.to_string())?;

    // Safe idempotent migrations for existing databases
    {
        let mut stmt = conn.prepare("PRAGMA table_info(assets)").map_err(|e| e.to_string())?;
        let cols: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(1))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if !cols.iter().any(|c| c == "category") {
            conn.execute(
                "ALTER TABLE assets ADD COLUMN category TEXT NOT NULL DEFAULT 'uploads'",
                [],
            )
            .map_err(|e| e.to_string())?;
        }
        if !cols.iter().any(|c| c == "is_favorite") {
            conn.execute(
                "ALTER TABLE assets ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    seed_builtin_templates(&conn)?;
    Ok(conn)
}

fn mk_el(id: &str, kind: &str, name: &str, x: f64, y: f64, w: f64, h: f64) -> CanvasElement {
    CanvasElement {
        id: id.into(),
        kind: kind.into(),
        name: name.into(),
        x_mm: x,
        y_mm: y,
        width_mm: w,
        height_mm: h,
        rotation: 0.0,
        visible: true,
        locked: false,
        opacity: 1.0,
        text: None,
        font_family: None,
        font_size_pt: None,
        font_weight: None,
        font_style: None,
        text_align: None,
        line_height: None,
        color: None,
        fill: None,
        stroke: None,
        stroke_width_mm: None,
        corner_radius_mm: None,
        padding_mm: None,
        dashed: None,
        asset_id: None,
        original_asset_id: None,
        image_fit: None,
        grayscale: None,
    }
}

pub fn builtin_classic_4up_template() -> Template {
    let now = Utc::now().to_rfc3339();
    Template {
        id: "builtin-classic-4up".into(),
        name: "Classic 4-Up Election Slip (A4 2×2)".into(),
        is_builtin: true,
        updated_at: now,
        page_config: PageConfig {
            page_size: "A4".into(),
            page_width_mm: 210.0,
            page_height_mm: 297.0,
            columns: 2,
            rows: 2,
            margin_top_mm: 10.0,
            margin_right_mm: 11.0,
            margin_bottom_mm: 10.0,
            margin_left_mm: 11.0,
            gap_x_mm: 10.0,
            gap_y_mm: 10.0,
            show_crop_marks: true,
        },
        elements: vec![
            CanvasElement {
                fill: Some("#ffffff".into()),
                stroke: Some("#000000".into()),
                stroke_width_mm: Some(0.45),
                corner_radius_mm: Some(0.0),
                ..mk_el("outer-border", "rect", "Slip Outer Border", 0.0, 0.0, 89.0, 133.5)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 0.8, 11.5, 29.5, 36.8)
            },
            CanvasElement {
                asset_id: Some("builtin-leaders".into()),
                image_fit: Some("contain".into()),
                ..mk_el("leaders-photo", "image", "Leaders Photo", 0.8, 0.8, 19.8, 10.8)
            },
            CanvasElement {
                text: Some("বিসমিল্লাহির রাহমানির রাহিম".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(5.2),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                corner_radius_mm: Some(0.5),
                padding_mm: Some(0.4),
                ..mk_el("bismillah-ribbon", "text", "Bismillah Ribbon", 33.2, 0.6, 22.8, 3.8)
            },
            CanvasElement {
                text: Some("বাংলাদেশ   জিন্দাবাদ".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(5.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#111827".into()),
                corner_radius_mm: Some(0.6),
                padding_mm: Some(0.4),
                ..mk_el("slogan-top-sub", "text", "Top Subtitle Ribbon", 35.0, 4.8, 19.2, 3.3)
            },
            CanvasElement {
                rotation: -4.0,
                text: Some("“\nনতুন প্রজন্মের\nপ্রথম ভোট\nধানের শীষের\nপক্ষে হউক\n”".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(5.4),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.15),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                corner_radius_mm: Some(2.2),
                padding_mm: Some(0.9),
                ..mk_el("slogan-bubble", "text", "Slogan Bubble", 31.0, 13.5, 20.5, 15.5)
            },
            CanvasElement {
                text: Some("আসন্ন".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("election-prefix", "text", "Election Prefix", 65.0, 1.8, 14.0, 4.0)
            },
            CanvasElement {
                text: Some("ত্রয়োদশ জাতীয়".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(11.4),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#000000".into()),
                ..mk_el("election-title", "text", "Election Title", 55.2, 5.2, 32.8, 8.2)
            },
            CanvasElement {
                text: Some("স  ং  স  দ   নি  র্বা  চ  নে".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(6.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                corner_radius_mm: Some(0.5),
                padding_mm: Some(0.4),
                ..mk_el("election-sub-bar", "text", "Election Sub-Bar", 56.2, 13.2, 31.0, 4.2)
            },
            CanvasElement {
                text: Some("টাঙ্গাইল - ৮ আসনে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(9.2),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#000000".into()),
                fill: Some("#e5e7eb".into()),
                stroke: Some("#9ca3af".into()),
                stroke_width_mm: Some(0.2),
                corner_radius_mm: Some(0.8),
                padding_mm: Some(0.5),
                ..mk_el("constituency-banner", "text", "Constituency Banner", 56.2, 18.2, 31.0, 5.4)
            },
            CanvasElement {
                text: Some("বাংলাদেশ জাতীয়তাবাদী দল\n(বিএনপি) মনোনীত".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(6.8),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.25),
                color: Some("#111827".into()),
                ..mk_el("party-text", "text", "Party Nomination", 55.2, 24.4, 32.8, 8.0)
            },
            CanvasElement {
                text: Some("সংসদ সদস্য".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(10.2),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                corner_radius_mm: Some(1.8),
                padding_mm: Some(0.6),
                ..mk_el("mp-ribbon", "text", "MP Ribbon", 57.8, 33.2, 27.8, 6.5)
            },
            CanvasElement {
                text: Some("পদপ্রার্থী".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.2),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#d1d5db".into()),
                corner_radius_mm: Some(0.8),
                padding_mm: Some(0.4),
                ..mk_el("candidate-role", "text", "Candidate Role", 62.2, 40.3, 19.0, 4.8)
            },
            CanvasElement {
                fill: Some("#000000".into()),
                corner_radius_mm: Some(1.0),
                ..mk_el("candidate-banner-bg", "rect", "Candidate Banner BG", 0.6, 48.8, 60.5, 10.6)
            },
            CanvasElement {
                text: Some("জনাব আব্দুর রহমান".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(10.8),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                padding_mm: Some(0.5),
                ..mk_el("candidate-name", "text", "Candidate Name", 1.4, 49.4, 53.0, 9.4)
            },
            CanvasElement {
                text: Some("কে".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(6.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#000000".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#000000".into()),
                stroke_width_mm: Some(0.25),
                corner_radius_mm: Some(2.6),
                ..mk_el("candidate-ke-badge", "text", "Suffix Badge (কে)", 54.8, 51.5, 5.2, 5.2)
            },
            CanvasElement {
                asset_id: Some("builtin-symbol".into()),
                image_fit: Some("contain".into()),
                stroke: Some("#000000".into()),
                stroke_width_mm: Some(0.38),
                corner_radius_mm: Some(2.5),
                ..mk_el("symbol-image", "image", "Election Symbol", 62.2, 46.8, 25.5, 26.5)
            },
            CanvasElement {
                text: Some("ধানের শীষ".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(11.2),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#000000".into()),
                ..mk_el("symbol-name", "text", "Symbol Name", 1.8, 60.4, 23.0, 7.5)
            },
            CanvasElement {
                text: Some("মার্কায় ভোট দিয়ে জয়যুক্ত করে দেশ\nও জনগণের সেবা করার সুযোগ দিন।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(6.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.28),
                color: Some("#111827".into()),
                ..mk_el("vote-appeal", "text", "Vote Appeal Text", 24.8, 60.8, 36.2, 7.8)
            },
            CanvasElement {
                text: Some("ভোটার স্লিপ".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(9.8),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                corner_radius_mm: Some(3.0),
                padding_mm: Some(0.5),
                ..mk_el("slip-badge", "text", "Voter Slip Badge", 26.5, 69.0, 32.0, 6.0)
            },
            CanvasElement {
                text: Some("✂".into()),
                font_size_pt: Some(9.0),
                color: Some("#000000".into()),
                stroke: Some("#000000".into()),
                stroke_width_mm: Some(0.3),
                dashed: Some(true),
                ..mk_el("cut-divider", "cut_line", "Scissors Cut Line", 1.4, 76.0, 86.2, 4.0)
            },
            CanvasElement {
                text: Some("কেন্দ্রের নাম: {{center_name}}\nক্রমিক: {{serial_range}}\nভোটার এলাকা: {{voter_area}}    ওয়ার্ড: {{ward}}".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(7.2),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.32),
                color: Some("#000000".into()),
                padding_mm: Some(0.4),
                ..mk_el("center-info", "dynamic_text", "Center & Area Info", 3.8, 80.2, 81.4, 11.6)
            },
            CanvasElement {
                text: Some("{{serial}}. নাম: {{name}}\nভোটার নং: {{voter_no}}\nপিতা: {{father_name}}\nমাতা: {{mother_name}}\nপেশা: {{occupation}}, জন্ম তারিখ: {{dob}}\nঠিকানা: {{address}}".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(7.3),
                font_weight: Some("normal".into()),
                text_align: Some("left".into()),
                line_height: Some(1.34),
                color: Some("#000000".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#000000".into()),
                stroke_width_mm: Some(0.4),
                corner_radius_mm: Some(0.4),
                padding_mm: Some(1.8),
                ..mk_el("voter-box", "dynamic_text", "Voter Data Block", 3.8, 92.4, 81.4, 30.8)
            },
            CanvasElement {
                text: Some("মুদ্রণ: VoterSlip Studio, ঢাকা। মোবাঃ ০১৭০০০০০০০০   তারিখ: {{publish_date}}".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(6.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#000000".into()),
                corner_radius_mm: Some(0.5),
                padding_mm: Some(0.6),
                ..mk_el("footer-bar", "text", "Printer Footer", 1.4, 126.5, 86.2, 6.0)
            },
        ],
    }
}

pub fn builtin_compact_6up_template() -> Template {
    let now = Utc::now().to_rfc3339();
    Template {
        id: "builtin-compact-6up".into(),
        name: "Compact 6-Up Print Slip (A4 2×3)".into(),
        is_builtin: true,
        updated_at: now,
        page_config: PageConfig {
            page_size: "A4".into(),
            page_width_mm: 210.0,
            page_height_mm: 297.0,
            columns: 2,
            rows: 3,
            margin_top_mm: 8.0,
            margin_right_mm: 8.0,
            margin_bottom_mm: 8.0,
            margin_left_mm: 8.0,
            gap_x_mm: 6.0,
            gap_y_mm: 5.0,
            show_crop_marks: true,
        },
        elements: vec![
            CanvasElement {
                id: "c6-border".into(),
                kind: "rect".into(),
                name: "Slip Border".into(),
                x_mm: 0.0,
                y_mm: 0.0,
                width_mm: 94.0,
                height_mm: 90.0,
                rotation: 0.0,
                visible: true,
                locked: false,
                opacity: 1.0,
                text: None,
                font_family: None,
                font_size_pt: None,
                font_weight: None,
                font_style: None,
                text_align: None,
                line_height: None,
                color: None,
                fill: Some("#ffffff".into()),
                stroke: Some("#1e293b".into()),
                stroke_width_mm: Some(0.35),
                corner_radius_mm: Some(1.5),
                padding_mm: None,
                dashed: Some(false),
                asset_id: None,
                original_asset_id: None,
                image_fit: None,
                grayscale: None,
            },
            CanvasElement {
                id: "c6-header".into(),
                kind: "text".into(),
                name: "Header Bar".into(),
                x_mm: 0.0,
                y_mm: 0.0,
                width_mm: 94.0,
                height_mm: 12.0,
                rotation: 0.0,
                visible: true,
                locked: false,
                opacity: 1.0,
                text: Some("ভোটার স্লিপ — {{district}} ({{ward}})".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(10.0),
                font_weight: Some("bold".into()),
                font_style: Some("normal".into()),
                text_align: Some("center".into()),
                line_height: Some(1.2),
                color: Some("#ffffff".into()),
                fill: Some("#0f766e".into()),
                stroke: None,
                stroke_width_mm: None,
                corner_radius_mm: Some(0.0),
                padding_mm: Some(2.2),
                dashed: None,
                asset_id: None,
                original_asset_id: None,
                image_fit: None,
                grayscale: None,
            },
            CanvasElement {
                id: "c6-center".into(),
                kind: "dynamic_text".into(),
                name: "Center Line".into(),
                x_mm: 3.0,
                y_mm: 14.0,
                width_mm: 88.0,
                height_mm: 11.0,
                rotation: 0.0,
                visible: true,
                locked: false,
                opacity: 1.0,
                text: Some("কেন্দ্র: {{center_name}}\nএলাকা: {{voter_area}}".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.0),
                font_weight: Some("bold".into()),
                font_style: Some("normal".into()),
                text_align: Some("left".into()),
                line_height: Some(1.3),
                color: Some("#0f172a".into()),
                fill: None,
                stroke: None,
                stroke_width_mm: None,
                corner_radius_mm: None,
                padding_mm: Some(0.5),
                dashed: None,
                asset_id: None,
                original_asset_id: None,
                image_fit: None,
                grayscale: None,
            },
            CanvasElement {
                id: "c6-body".into(),
                kind: "dynamic_text".into(),
                name: "Voter Details".into(),
                x_mm: 3.0,
                y_mm: 26.5,
                width_mm: 88.0,
                height_mm: 58.0,
                rotation: 0.0,
                visible: true,
                locked: false,
                opacity: 1.0,
                text: Some(
                    "{{serial}}. নাম: {{name}}\nভোটার নং: {{voter_no}}\nপিতা: {{father_name}}\nমাতা: {{mother_name}}\nপেশা: {{occupation}}, জন্ম তারিখ: {{dob}}\nঠিকানা: {{address}}".into(),
                ),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.2),
                font_weight: Some("normal".into()),
                font_style: Some("normal".into()),
                text_align: Some("left".into()),
                line_height: Some(1.35),
                color: Some("#111827".into()),
                fill: Some("#f8fafc".into()),
                stroke: Some("#cbd5e1".into()),
                stroke_width_mm: Some(0.25),
                corner_radius_mm: Some(1.5),
                padding_mm: Some(2.5),
                dashed: None,
                asset_id: None,
                original_asset_id: None,
                image_fit: None,
                grayscale: None,
            },
        ],
    }
}

fn poster_page_config() -> PageConfig {
    PageConfig {
        page_size: "A4".into(),
        page_width_mm: 210.0,
        page_height_mm: 297.0,
        columns: 2,
        rows: 2,
        margin_top_mm: 10.0,
        margin_right_mm: 11.0,
        margin_bottom_mm: 10.0,
        margin_left_mm: 11.0,
        gap_x_mm: 10.0,
        gap_y_mm: 10.0,
        show_crop_marks: true,
    }
}

fn scale_poster_to_slip(mut tpl: Template) -> Template {
    let sx: f64 = 89.0 / 210.0;
    let sy: f64 = 133.5 / 297.0;
    let sf = sx.min(sy);
    for el in &mut tpl.elements {
        el.x_mm = (el.x_mm * sx * 100.0).round() / 100.0;
        el.y_mm = (el.y_mm * sy * 100.0).round() / 100.0;
        el.width_mm = (el.width_mm * sx * 100.0).round() / 100.0;
        el.height_mm = (el.height_mm * sy * 100.0).round() / 100.0;
        if let Some(fs) = el.font_size_pt {
            el.font_size_pt = Some((fs * sf * 100.0).round() / 100.0);
        }
        if let Some(sw) = el.stroke_width_mm {
            el.stroke_width_mm = Some((sw * sf * 100.0).round() / 100.0);
        }
        if let Some(cr) = el.corner_radius_mm {
            el.corner_radius_mm = Some((cr * sf * 100.0).round() / 100.0);
        }
        if let Some(pd) = el.padding_mm {
            el.padding_mm = Some((pd * sf * 100.0).round() / 100.0);
        }
    }
    tpl
}

pub fn builtin_poster_mp_halo() -> Template {
    Template {
        id: "builtin-poster-mp-halo".into(),
        name: "Poster: Parliamentary Halo & Symbol (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#ffffff".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                fill: Some("#e2e8f0".into()),
                corner_radius_mm: Some(90.0),
                ..mk_el("candidate-halo", "rect", "Portrait Halo", -28.0, 42.0, 152.0, 168.0)
            },
            CanvasElement {
                fill: Some("#e2e8f0".into()),
                corner_radius_mm: Some(50.0),
                ..mk_el("symbol-halo", "rect", "Symbol Halo", 132.0, 148.0, 62.0, 62.0)
            },
            CanvasElement {
                text: Some("বিসমিল্লাহির রাহমানির রাহিম".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("bismillah", "text", "Bismillah", 65.0, 6.0, 80.0, 6.0)
            },
            CanvasElement {
                text: Some("“তারুণ্যের প্রথম ভোট\nউন্নয়ন ও শান্তির পক্ষে হউক”".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.25),
                color: Some("#111827".into()),
                ..mk_el("top-slogan", "text", "Top Slogan", 10.0, 14.0, 72.0, 16.0)
            },
            CanvasElement {
                text: Some("একতা • শান্তি\nসমৃদ্ধি".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#334155".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(1.5),
                ..mk_el("top-right-badge", "text", "Top Right Badge", 168.0, 14.0, 32.0, 13.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 6.0, 56.0, 108.0, 160.0)
            },
            CanvasElement {
                text: Some("আসন্ন ত্রয়োদশ জাতীয় সংসদ নির্বাচনে\nনিরপেক্ষ ও জনকল্যাণমূলক\nঢাকা - ১ আসনে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(12.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.3),
                color: Some("#111827".into()),
                ..mk_el("election-info", "text", "Election & Constituency", 122.0, 52.0, 80.0, 34.0)
            },
            CanvasElement {
                text: Some("সংসদ সদস্য প্রার্থী".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(14.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#cbd5e1".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(2.0),
                ..mk_el("role-badge", "text", "Candidate Role Badge", 122.0, 90.0, 78.0, 12.0)
            },
            CanvasElement {
                asset_id: Some("builtin-symbol".into()),
                image_fit: Some("contain".into()),
                ..mk_el("symbol-image", "image", "Election Symbol", 126.0, 120.0, 74.0, 82.0)
            },
            CanvasElement {
                fill: Some("#334155".into()),
                ..mk_el("name-bar-bg", "rect", "Name Bar Background", 0.0, 216.0, 210.0, 30.0)
            },
            CanvasElement {
                text: Some("জনাব আব্দুর রহমান - কে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(23.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                ..mk_el("candidate-name", "text", "Candidate Name", 8.0, 222.0, 194.0, 18.0)
            },
            CanvasElement {
                text: Some("আপনার মূল্যবান ভোট দিয়ে জয়যুক্ত করুন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(17.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("vote-appeal", "text", "Vote Appeal", 10.0, 255.0, 190.0, 14.0)
            },
            CanvasElement {
                text: Some("প্রচারেঃ এলাকার সর্বস্তরের জনগণ।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.5),
                font_weight: Some("normal".into()),
                text_align: Some("center".into()),
                color: Some("#334155".into()),
                ..mk_el("footer", "text", "Footer Credit", 15.0, 278.0, 180.0, 10.0)
            },
        ],
    }
}

pub fn builtin_poster_rally_event() -> Template {
    Template {
        id: "builtin-poster-rally-event".into(),
        name: "Poster: Rally & Public Meeting (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#ffffff".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                text: Some("সবার\nআগে\nবাংলাদেশ".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(22.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.05),
                color: Some("#111827".into()),
                ..mk_el("headline", "text", "Main Headline", 10.0, 14.0, 74.0, 42.0)
            },
            CanvasElement {
                asset_id: Some("builtin-symbol".into()),
                image_fit: Some("contain".into()),
                ..mk_el("symbol-image", "image", "Election Symbol", 14.0, 62.0, 68.0, 72.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("guest-photo", "image", "Chief Guest Photo", 96.0, 28.0, 104.0, 118.0)
            },
            CanvasElement {
                text: Some("জনগণের অধিকার\nপ্রতিষ্ঠায় ঐক্যবদ্ধ হোন".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#111827".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(2.0),
                ..mk_el("slogan-ribbon", "text", "Slogan Ribbon", 142.0, 46.0, 58.0, 16.0)
            },
            CanvasElement {
                stroke: Some("#111827".into()),
                stroke_width_mm: Some(1.0),
                ..mk_el("divider", "line", "Divider Line", 8.0, 148.0, 194.0, 1.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("organizer-photo", "image", "Organizer Photo", 8.0, 156.0, 74.0, 96.0)
            },
            CanvasElement {
                text: Some("ঐতিহাসিক জনসভা".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(20.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#111827".into()),
                ..mk_el("event-title", "text", "Event Title", 88.0, 158.0, 114.0, 16.0)
            },
            CanvasElement {
                text: Some("প্রধান অতিথি: জনাব মোঃ হাসান আলী\nতারিখ: আগামী শুক্রবার, বিকাল ৩:০০ ঘটিকা\nস্থান: কেন্দ্রীয় ঈদগাহ মাঠ প্রাঙ্গণ।\n\nদলে দলে যোগ দিয়ে\nঅনুষ্ঠানটি সফল করুন...".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.35),
                color: Some("#1e293b".into()),
                ..mk_el("event-details", "text", "Event Details", 88.0, 178.0, 114.0, 68.0)
            },
            CanvasElement {
                fill: Some("#111827".into()),
                ..mk_el("footer-bg", "rect", "Footer Background", 0.0, 254.0, 210.0, 43.0)
            },
            CanvasElement {
                text: Some("জনাব মোঃ শফিকুল ইসলাম".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(20.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                ..mk_el("organizer-name", "text", "Organizer Name", 10.0, 259.0, 190.0, 16.0)
            },
            CanvasElement {
                text: Some("আহ্বায়ক, এলাকা নাগরিক উন্নয়ন কমিটি।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.0),
                font_weight: Some("normal".into()),
                text_align: Some("center".into()),
                color: Some("#e2e8f0".into()),
                ..mk_el("organizer-role", "text", "Organizer Designation", 10.0, 277.0, 190.0, 12.0)
            },
        ],
    }
}

pub fn builtin_poster_up_bold() -> Template {
    Template {
        id: "builtin-poster-up-bold".into(),
        name: "Poster: UP Chairman Bold Header (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#ffffff".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                fill: Some("#111827".into()),
                ..mk_el("top-header-bg", "rect", "Dark Top Header", 0.0, 0.0, 210.0, 96.0)
            },
            CanvasElement {
                text: Some("আল্লাহ সর্বশক্তিমান".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#e2e8f0".into()),
                ..mk_el("top-blessing", "text", "Top Blessing", 55.0, 6.0, 100.0, 8.0)
            },
            CanvasElement {
                text: Some("আসন্ন\n১ নং আদর্শ ইউনিয়ন পরিষদ\nনির্বাচন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(16.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.25),
                color: Some("#ffffff".into()),
                ..mk_el("election-title", "text", "Election Title", 62.0, 24.0, 138.0, 44.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 8.0, 68.0, 94.0, 132.0)
            },
            CanvasElement {
                text: Some("চেয়ারম্যান".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(18.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#111827".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(2.0),
                ..mk_el("role-badge", "text", "Chairman Badge", 112.0, 114.0, 88.0, 16.0)
            },
            CanvasElement {
                text: Some("পদে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(14.0),
                font_weight: Some("bold".into()),
                text_align: Some("right".into()),
                color: Some("#111827".into()),
                ..mk_el("role-sub", "text", "Post Label", 140.0, 132.0, 56.0, 10.0)
            },
            CanvasElement {
                asset_id: Some("builtin-sym-boat".into()),
                image_fit: Some("contain".into()),
                ..mk_el("symbol-image", "image", "Election Symbol", 114.0, 142.0, 84.0, 56.0)
            },
            CanvasElement {
                fill: Some("#111827".into()),
                ..mk_el("name-bar-bg", "rect", "Name Bar Background", 0.0, 202.0, 210.0, 30.0)
            },
            CanvasElement {
                text: Some("মোঃ শফিকুল ইসলাম".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(22.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                ..mk_el("candidate-name", "text", "Candidate Name", 8.0, 208.0, 174.0, 18.0)
            },
            CanvasElement {
                text: Some("কে".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(12.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#ffffff".into()),
                corner_radius_mm: Some(8.0),
                ..mk_el("ke-badge", "text", "Suffix Badge", 184.0, 209.0, 16.0, 16.0)
            },
            CanvasElement {
                text: Some("নৌকা মার্কায়".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(19.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#111827".into()),
                ..mk_el("symbol-text", "text", "Symbol Vote Line", 12.0, 240.0, 82.0, 18.0)
            },
            CanvasElement {
                text: Some("আপনার মূল্যবান ভোট দিয়ে\nসর্বিক উন্নয়নের সুযোগ দিন।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.5),
                font_weight: Some("bold".into()),
                text_align: Some("right".into()),
                line_height: Some(1.3),
                color: Some("#334155".into()),
                ..mk_el("appeal-text", "text", "Vote Appeal", 104.0, 239.0, 96.0, 20.0)
            },
            CanvasElement {
                fill: Some("#111827".into()),
                ..mk_el("footer-bg", "rect", "Footer Background", 0.0, 272.0, 210.0, 25.0)
            },
            CanvasElement {
                text: Some("প্রচারেঃ ১ নং আদর্শ ইউনিয়নের সর্বস্তরের জনগণ।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.0),
                font_weight: Some("normal".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                ..mk_el("footer", "text", "Footer", 10.0, 279.0, 190.0, 12.0)
            },
        ],
    }
}

pub fn builtin_poster_up_diagonal() -> Template {
    Template {
        id: "builtin-poster-up-diagonal".into(),
        name: "Poster: UP Chairman Diagonal Split (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#f8fafc".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                text: Some("আল্লাহ সর্বশক্তিমান".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#e2e8f0".into()),
                corner_radius_mm: Some(1.5),
                padding_mm: Some(1.5),
                ..mk_el("top-blessing", "text", "Top Blessing", 68.0, 6.0, 74.0, 9.0)
            },
            CanvasElement {
                text: Some("আসন্ন ১ নং আজিমপুর ইউনিয়ন\nপরিষদ নির্বাচনে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(15.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.25),
                color: Some("#111827".into()),
                ..mk_el("election-header", "text", "Election Header", 68.0, 34.0, 134.0, 28.0)
            },
            CanvasElement {
                text: Some("সৎ ও যোগ্য জনপ্রতিনিধি হিসেবে\nমনোনীত প্রার্থী".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(12.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#111827".into()),
                corner_radius_mm: Some(4.0),
                padding_mm: Some(2.0),
                ..mk_el("nomination-pill", "text", "Nomination Pill", 82.0, 70.0, 120.0, 18.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 8.0, 88.0, 88.0, 114.0)
            },
            CanvasElement {
                asset_id: Some("builtin-sym-boat".into()),
                image_fit: Some("contain".into()),
                ..mk_el("symbol-image", "image", "Election Symbol", 104.0, 96.0, 92.0, 48.0)
            },
            CanvasElement {
                text: Some("চেয়ারম্যান পদপ্রার্থী".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(15.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#94a3b8".into()),
                stroke_width_mm: Some(0.4),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(2.0),
                ..mk_el("role-box", "text", "Chairman Role Box", 102.0, 150.0, 98.0, 14.0)
            },
            CanvasElement {
                text: Some("বিশিষ্ট সমাজসেবক ও শিক্ষানুরাগী\nগরীব দুঃখী মানুষের প্রিয় মুখ".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.3),
                color: Some("#1e293b".into()),
                ..mk_el("candidate-bio", "text", "Candidate Bio", 100.0, 170.0, 102.0, 22.0)
            },
            CanvasElement {
                fill: Some("#111827".into()),
                ..mk_el("name-bar-bg", "rect", "Name Bar Background", 0.0, 204.0, 210.0, 26.0)
            },
            CanvasElement {
                text: Some("জনাব মোঃ তানভীর আহমেদ - কে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(21.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                ..mk_el("candidate-name", "text", "Candidate Name", 8.0, 209.0, 194.0, 16.0)
            },
            CanvasElement {
                text: Some("নৌকা মার্কায় ভোট দিয়ে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(24.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("vote-cta", "text", "Vote Call to Action", 10.0, 240.0, 190.0, 22.0)
            },
            CanvasElement {
                fill: Some("#111827".into()),
                ..mk_el("footer-bg", "rect", "Footer Background", 0.0, 274.0, 210.0, 23.0)
            },
            CanvasElement {
                text: Some("সৌজন্যেঃ এলাকাবাসী  |  দেশ ও জাতির সেবা করার সুযোগ দিন।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                ..mk_el("footer", "text", "Footer", 8.0, 280.0, 194.0, 12.0)
            },
        ],
    }
}

pub fn builtin_poster_minimal_appeal() -> Template {
    Template {
        id: "builtin-poster-minimal-appeal".into(),
        name: "Poster: Minimalist Vote Appeal (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#f1f5f9".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                text: Some("বিসমিল্লাহির রাহমানির রাহিম".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("bismillah", "text", "Bismillah", 55.0, 8.0, 100.0, 8.0)
            },
            CanvasElement {
                text: Some("বাংলাদেশ\nজিন্দাবাদ".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#111827".into()),
                corner_radius_mm: Some(1.5),
                padding_mm: Some(1.5),
                ..mk_el("top-ribbon", "text", "Top Right Ribbon", 166.0, 10.0, 34.0, 14.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 98.0, 34.0, 104.0, 152.0)
            },
            CanvasElement {
                text: Some("জনাব\nমোঃ কামাল উদ্দিন\nভাইয়ের\nসালাম নিন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(22.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.2),
                color: Some("#111827".into()),
                ..mk_el("greeting-title", "text", "Greeting Headline", 12.0, 88.0, 84.0, 90.0)
            },
            CanvasElement {
                asset_id: Some("builtin-symbol".into()),
                image_fit: Some("contain".into()),
                ..mk_el("symbol-image", "image", "Election Symbol", 78.0, 174.0, 60.0, 56.0)
            },
            CanvasElement {
                text: Some("ধানের শীষে\nভোট দিন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(26.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.15),
                color: Some("#ffffff".into()),
                fill: Some("#111827".into()),
                corner_radius_mm: Some(6.0),
                padding_mm: Some(4.0),
                ..mk_el("vote-badge", "text", "Vote Callout Badge", 24.0, 224.0, 162.0, 56.0)
            },
        ],
    }
}

pub fn builtin_poster_modern_profile() -> Template {
    Template {
        id: "builtin-poster-modern-profile".into(),
        name: "Poster: Modern Angled Profile (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#ffffff".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                fill: Some("#e2e8f0".into()),
                corner_radius_mm: Some(4.0),
                ..mk_el("photo-backdrop", "rect", "Photo Backdrop", 96.0, 56.0, 108.0, 152.0)
            },
            CanvasElement {
                text: Some("আল্লাহ সর্বশক্তিমান".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("top-blessing", "text", "Top Blessing", 65.0, 8.0, 80.0, 7.0)
            },
            CanvasElement {
                text: Some("দ্বাদশ জাতীয় সংসদ নির্বাচনে\nঢাকা - ৭ আসনে\nজনকল্যাণমূলক কাজে নিবেদিত".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(11.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.3),
                color: Some("#111827".into()),
                ..mk_el("election-info", "text", "Election Info", 12.0, 48.0, 82.0, 32.0)
            },
            CanvasElement {
                text: Some("মনোনীত প্রার্থী".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(13.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#334155".into()),
                corner_radius_mm: Some(1.5),
                padding_mm: Some(1.5),
                ..mk_el("nominee-badge", "text", "Nominee Badge", 12.0, 82.0, 62.0, 11.0)
            },
            CanvasElement {
                text: Some("নৌকায়\nভোট দিন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(21.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.1),
                color: Some("#1e293b".into()),
                ..mk_el("vote-headline", "text", "Vote Headline", 12.0, 102.0, 72.0, 32.0)
            },
            CanvasElement {
                asset_id: Some("builtin-sym-boat".into()),
                image_fit: Some("contain".into()),
                ..mk_el("symbol-image", "image", "Election Symbol", 12.0, 144.0, 76.0, 48.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 98.0, 48.0, 102.0, 158.0)
            },
            CanvasElement {
                text: Some("বিশিষ্ট চিকিৎসক ও সমাজসেবক\nসাবেক সভাপতি, নাগরিক উন্নয়ন ফোরাম\nসর্বস্তরের মানুষের আস্থার প্রতীক".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("normal".into()),
                text_align: Some("left".into()),
                line_height: Some(1.35),
                color: Some("#334155".into()),
                ..mk_el("credentials", "text", "Candidate Credentials", 14.0, 212.0, 180.0, 22.0)
            },
            CanvasElement {
                text: Some("ডা. মোঃ রফিকুল ইসলাম - কে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(23.0),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#111827".into()),
                ..mk_el("candidate-name", "text", "Candidate Name", 14.0, 238.0, 184.0, 18.0)
            },
            CanvasElement {
                text: Some("নৌকা মার্কায় ভোট দিয়ে উন্নয়নের ধারা অব্যাহত রাখুন।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#1e293b".into()),
                ..mk_el("appeal", "text", "Vote Appeal", 14.0, 258.0, 184.0, 10.0)
            },
            CanvasElement {
                text: Some("প্রচারেঃ এলাকার সর্বস্তরের জনগণ".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#334155".into()),
                ..mk_el("footer", "text", "Footer", 14.0, 274.0, 180.0, 10.0)
            },
        ],
    }
}

pub fn builtin_poster_festive_eid() -> Template {
    Template {
        id: "builtin-poster-festive-eid".into(),
        name: "Poster: Festive Eid & Election Greeting (A4)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#f0fdf4".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                text: Some("ঈদ মোবারক".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(22.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#b91c1c".into()),
                ..mk_el("eid-title", "text", "Eid Mubarak Title", 55.0, 20.0, 100.0, 20.0)
            },
            CanvasElement {
                text: Some("ঈদ উল আযহা".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(14.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#9333ea".into()),
                ..mk_el("eid-sub", "text", "Eid Subtitle", 55.0, 42.0, 100.0, 10.0)
            },
            CanvasElement {
                text: Some("ঈদ বয়ে আনুক সুন্দর জীবন\nদুঃখ না হয়ে মুখই হোক আমাদের জীবনের সাথী".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("normal".into()),
                text_align: Some("center".into()),
                line_height: Some(1.3),
                color: Some("#1e293b".into()),
                ..mk_el("eid-poem", "text", "Eid Wishes", 50.0, 54.0, 110.0, 16.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(false),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 6.0, 88.0, 96.0, 146.0)
            },
            CanvasElement {
                text: Some("আসন্ন ২ নং ইউনিয়ন পরিষদ নির্বাচনে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(12.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#15803d".into()),
                ..mk_el("election-line", "text", "Election Line", 104.0, 88.0, 100.0, 12.0)
            },
            CanvasElement {
                text: Some("চেয়ারম্যান".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(16.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#1d4ed8".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(1.5),
                ..mk_el("chairman-badge", "text", "Chairman Badge", 106.0, 104.0, 54.0, 14.0)
            },
            CanvasElement {
                text: Some("পদপ্রার্থী".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(13.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#dc2626".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(1.5),
                ..mk_el("candidate-badge", "text", "Candidate Badge", 163.0, 104.0, 38.0, 14.0)
            },
            CanvasElement {
                text: Some("হিসেবে আপনাদের সকলের দোয়া প্রত্যাশী\n\nপবিত্র ঈদ-উল-আযহা উপলক্ষ্যে\nএলাকার সর্বস্তরের জনগণকে জানাই\nআন্তরিক শুভেচ্ছা ও ভালোবাসা।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.35),
                color: Some("#1e293b".into()),
                ..mk_el("greeting-body", "text", "Greeting Body", 104.0, 128.0, 100.0, 68.0)
            },
            CanvasElement {
                fill: Some("#dc2626".into()),
                corner_radius_mm: Some(8.0),
                ..mk_el("footer-banner-bg", "rect", "Footer Banner", 0.0, 232.0, 210.0, 65.0)
            },
            CanvasElement {
                text: Some("শুভেচ্ছান্তেঃ".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#16a34a".into()),
                corner_radius_mm: Some(3.0),
                padding_mm: Some(1.5),
                ..mk_el("courtesy-pill", "text", "Courtesy Pill", 78.0, 226.0, 54.0, 11.0)
            },
            CanvasElement {
                text: Some("জনাব মোঃ মিজানুর রহমান".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(22.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#fef08a".into()),
                ..mk_el("candidate-name", "text", "Candidate Name", 10.0, 244.0, 190.0, 18.0)
            },
            CanvasElement {
                text: Some("সমাজসেবক ও উন্নয়ন কর্মী\n২ নং আদর্শ ইউনিয়ন পরিষদ।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(11.5),
                font_weight: Some("normal".into()),
                text_align: Some("center".into()),
                line_height: Some(1.3),
                color: Some("#ffffff".into()),
                ..mk_el("designation", "text", "Designation", 10.0, 266.0, 190.0, 20.0)
            },
        ],
    }
}

pub fn builtin_modern_slip_2026() -> Template {
    Template {
        id: "builtin-modern-slip-2026".into(),
        name: "Modern Voter Slip 2026 — Scales & Halo (4-Up)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#f1f5f9".into()),
                stroke: Some("#cbd5e1".into()),
                stroke_width_mm: Some(0.8),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                fill: Some("#e2e8f0".into()),
                stroke: Some("#94a3b8".into()),
                stroke_width_mm: Some(1.2),
                corner_radius_mm: Some(38.0),
                ..mk_el("portrait-circle", "rect", "Portrait Circle Frame", 18.0, 22.0, 74.0, 74.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                grayscale: Some(true),
                corner_radius_mm: Some(36.0),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 20.0, 24.0, 70.0, 70.0)
            },
            CanvasElement {
                text: Some("“উন্নয়ন, শান্তি, সমৃদ্ধ ও বৈষম্যহীন সমাজ\nগড়তে সৎ ও যোগ্য নেতৃত্বের বিকল্প নেই”".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.25),
                color: Some("#111827".into()),
                ..mk_el("top-quote", "text", "Top Quote", 98.0, 16.0, 102.0, 22.0)
            },
            CanvasElement {
                text: Some("আসন্ন জাতীয় সংসদ নির্বাচনে\nনিরপেক্ষ ও জনকল্যাণমূলক\nব্রাহ্মণবাড়িয়া - ৩\nসদর ও বিজয়নগর আসনে".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.3),
                color: Some("#111827".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#334155".into()),
                stroke_width_mm: Some(0.6),
                corner_radius_mm: Some(5.0),
                padding_mm: Some(2.0),
                ..mk_el("constituency-box", "text", "Constituency Box", 98.0, 42.0, 102.0, 34.0)
            },
            CanvasElement {
                text: Some("“তারুণ্যের প্রথম ভোট\nদাঁড়িপাল্লায় পক্ষে হোক”".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.25),
                color: Some("#111827".into()),
                ..mk_el("youth-quote", "text", "Youth Quote", 54.0, 98.0, 46.0, 28.0)
            },
            CanvasElement {
                text: Some("দাঁড়িপাল্লায়\nভোট দিন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(16.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.1),
                color: Some("#475569".into()),
                ..mk_el("vote-cta", "text", "Vote Callout", 102.0, 86.0, 56.0, 34.0)
            },
            CanvasElement {
                asset_id: Some("builtin-sym-scales".into()),
                image_fit: Some("contain".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#94a3b8".into()),
                stroke_width_mm: Some(0.8),
                corner_radius_mm: Some(20.0),
                ..mk_el("symbol-image", "image", "Election Symbol", 160.0, 84.0, 40.0, 40.0)
            },
            CanvasElement {
                text: Some("অধ্যাপক মোঃ জোনায়েদ হাসান".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(16.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#e2e8f0".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(2.0),
                ..mk_el("candidate-name", "text", "Candidate Name", 14.0, 134.0, 182.0, 18.0)
            },
            CanvasElement {
                text: Some("ভোটার স্লিপ".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(12.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#cbd5e1".into()),
                corner_radius_mm: Some(4.0),
                padding_mm: Some(1.5),
                ..mk_el("slip-badge", "text", "Voter Slip Badge", 66.0, 155.0, 78.0, 12.0)
            },
            CanvasElement {
                text: Some("ভোটারের নাম : {{voter_name}}\nভোটার নং : {{voter_no}}\nপিতা / স্বামীর নাম : {{father_name}}\nমাতা : {{mother_name}}\nপেশা : {{occupation}}\nভোট কেন্দ্র : {{center_name}}".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.45),
                color: Some("#111827".into()),
                fill: Some("#ffffff".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(4.0),
                ..mk_el("voter-data-box", "dynamic_text", "Voter Data Block", 14.0, 170.0, 182.0, 110.0)
            },
        ],
    }
}

pub fn builtin_poster_green_mp() -> Template {
    Template {
        id: "builtin-poster-green-mp".into(),
        name: "Poster: Emerald & Red MP Salam (4-Up)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#fefce8".into()),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                fill: Some("#047857".into()),
                ..mk_el("green-band", "rect", "Emerald Center Band", 0.0, 56.0, 210.0, 172.0)
            },
            CanvasElement {
                text: Some("বিসমিল্লাহির রাহমানির রাহিম".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(7.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("bismillah", "text", "Bismillah", 65.0, 8.0, 80.0, 7.0)
            },
            CanvasElement {
                text: Some("ন্যায় ও ইনসাফ ভিত্তিক এবং".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#047857".into()),
                padding_mm: Some(1.2),
                ..mk_el("top-ribbon-1", "text", "Top Green Ribbon", 112.0, 24.0, 98.0, 10.0)
            },
            CanvasElement {
                text: Some("দুর্নীতিমুক্ত সমাজ গড়ার লক্ষ্যে".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#dc2626".into()),
                padding_mm: Some(1.2),
                ..mk_el("top-ribbon-2", "text", "Top Red Ribbon", 104.0, 35.0, 106.0, 10.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 6.0, 62.0, 94.0, 166.0)
            },
            CanvasElement {
                text: Some("কুমিল্লা-৪\n(দেবিদ্বার) আসনের\nজনকল্যাণমূলক কাজে\nমনোনীত".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(11.0),
                font_weight: Some("bold".into()),
                text_align: Some("right".into()),
                line_height: Some(1.25),
                color: Some("#ffffff".into()),
                ..mk_el("constituency-info", "text", "Constituency Info", 102.0, 62.0, 98.0, 38.0)
            },
            CanvasElement {
                text: Some("এমপি প্রার্থীর".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(15.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#dc2626".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(1.5),
                ..mk_el("mp-badge", "text", "MP Candidate Badge", 112.0, 102.0, 88.0, 14.0)
            },
            CanvasElement {
                text: Some("সালাম নিন".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(13.5),
                font_weight: Some("bold".into()),
                text_align: Some("right".into()),
                color: Some("#ffffff".into()),
                ..mk_el("salam-text", "text", "Salam Text", 120.0, 118.0, 80.0, 12.0)
            },
            CanvasElement {
                asset_id: Some("builtin-sym-scales".into()),
                image_fit: Some("contain".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#16a34a".into()),
                stroke_width_mm: Some(1.5),
                corner_radius_mm: Some(38.0),
                ..mk_el("symbol-image", "image", "Election Symbol", 112.0, 136.0, 82.0, 82.0)
            },
            CanvasElement {
                text: Some("সাইফুল ইসলাম শহীদ".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(22.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#dc2626".into()),
                ..mk_el("candidate-name", "text", "Candidate Name", 8.0, 234.0, 194.0, 20.0)
            },
            CanvasElement {
                text: Some("সমাজসেবক ও উন্নয়ন কর্মী, কুমিল্লা উত্তর।\nসাবেক ভাইস চেয়ারম্যান, উপজেলা পরিষদ।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.3),
                color: Some("#1e293b".into()),
                ..mk_el("credentials", "text", "Credentials", 12.0, 256.0, 186.0, 18.0)
            },
            CanvasElement {
                text: Some("প্রচারেঃ উপজেলার সর্বস্তরের জনগণ।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#047857".into()),
                corner_radius_mm: Some(3.0),
                padding_mm: Some(1.5),
                ..mk_el("footer", "text", "Footer", 18.0, 278.0, 174.0, 11.0)
            },
        ],
    }
}

pub fn builtin_poster_multiband() -> Template {
    Template {
        id: "builtin-poster-multiband".into(),
        name: "Poster: Multi-Band Candidate & Supporter (4-Up)".into(),
        is_builtin: true,
        updated_at: Utc::now().to_rfc3339(),
        page_config: poster_page_config(),
        elements: vec![
            CanvasElement {
                fill: Some("#ffffff".into()),
                stroke: Some("#047857".into()),
                stroke_width_mm: Some(0.8),
                ..mk_el("bg", "rect", "Background", 0.0, 0.0, 210.0, 297.0)
            },
            CanvasElement {
                text: Some("বিসমিল্লাহির রাহমানির রাহিম".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                ..mk_el("bismillah", "text", "Bismillah", 65.0, 6.0, 80.0, 7.0)
            },
            CanvasElement {
                text: Some("“ন্যায় ও সত্যের পথে\nসৎ লোকের শাসন চাই”".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.25),
                color: Some("#b91c1c".into()),
                fill: Some("#fef9c3".into()),
                corner_radius_mm: Some(2.0),
                padding_mm: Some(2.0),
                ..mk_el("quote-box", "text", "Quote Box", 10.0, 20.0, 88.0, 32.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                ..mk_el("candidate-photo", "image", "Candidate Photo", 112.0, 18.0, 90.0, 144.0)
            },
            CanvasElement {
                text: Some("আসন্ন জাতীয় সংসদ নির্বাচনে".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(11.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#ffffff".into()),
                fill: Some("#047857".into()),
                padding_mm: Some(1.5),
                ..mk_el("election-bar", "text", "Election Bar", 10.0, 56.0, 102.0, 12.0)
            },
            CanvasElement {
                text: Some("কিশোরগঞ্জ-০৪".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(13.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#111827".into()),
                fill: Some("#facc15".into()),
                padding_mm: Some(1.2),
                ..mk_el("constituency-bar", "text", "Constituency Bar", 10.0, 70.0, 78.0, 12.0)
            },
            CanvasElement {
                text: Some("সংসদ সদস্য\nপদপ্রার্থী".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(15.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                line_height: Some(1.15),
                color: Some("#facc15".into()),
                fill: Some("#065f46".into()),
                padding_mm: Some(2.0),
                ..mk_el("mp-role", "text", "MP Role", 10.0, 86.0, 84.0, 28.0)
            },
            CanvasElement {
                asset_id: Some("builtin-sym-scales".into()),
                image_fit: Some("contain".into()),
                fill: Some("#ffffff".into()),
                stroke: Some("#16a34a".into()),
                stroke_width_mm: Some(1.2),
                corner_radius_mm: Some(24.0),
                ..mk_el("symbol-image", "image", "Election Symbol", 94.0, 106.0, 48.0, 48.0)
            },
            CanvasElement {
                text: Some("আপনাদের দোয়া ও সমর্থন চাই".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(11.5),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#1d4ed8".into()),
                padding_mm: Some(1.5),
                ..mk_el("appeal-bar", "text", "Appeal Bar", 10.0, 152.0, 118.0, 12.0)
            },
            CanvasElement {
                text: Some("এ্যাডভোকেট মোঃ কামরুল হাসান".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(19.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#dc2626".into()),
                padding_mm: Some(2.0),
                ..mk_el("candidate-name", "text", "Candidate Name", 8.0, 166.0, 194.0, 18.0)
            },
            CanvasElement {
                text: Some("বিশিষ্ট আইনজীবী ও সমাজসেবক\nসদস্য, নাগরিক অধিকার ফোরাম".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(9.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                line_height: Some(1.3),
                color: Some("#111827".into()),
                ..mk_el("credentials", "text", "Credentials", 12.0, 188.0, 108.0, 26.0)
            },
            CanvasElement {
                asset_id: Some("builtin-candidate".into()),
                image_fit: Some("cover".into()),
                ..mk_el("supporter-photo", "image", "Supporter Photo", 128.0, 200.0, 72.0, 78.0)
            },
            CanvasElement {
                text: Some("সৌজন্যেঃ".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(10.0),
                font_weight: Some("bold".into()),
                text_align: Some("center".into()),
                color: Some("#ffffff".into()),
                fill: Some("#ea580c".into()),
                padding_mm: Some(1.2),
                ..mk_el("courtesy-badge", "text", "Courtesy Badge", 10.0, 224.0, 48.0, 10.0)
            },
            CanvasElement {
                fill: Some("#047857".into()),
                ..mk_el("supporter-footer-bg", "rect", "Supporter Footer BG", 8.0, 236.0, 194.0, 42.0)
            },
            CanvasElement {
                text: Some("মোহাম্মদ আবু হানিফ".into()),
                font_family: Some("Hind Siliguri".into()),
                font_size_pt: Some(14.5),
                font_weight: Some("bold".into()),
                text_align: Some("left".into()),
                color: Some("#fde047".into()),
                ..mk_el("supporter-name", "text", "Supporter Name", 14.0, 239.0, 112.0, 14.0)
            },
            CanvasElement {
                text: Some("সভাপতি, যুব কল্যাণ সংস্থা।\nপ্রচারেঃ এলাকার সর্বস্তরের জনগণ।".into()),
                font_family: Some("Noto Sans Bengali".into()),
                font_size_pt: Some(8.5),
                font_weight: Some("normal".into()),
                text_align: Some("left".into()),
                line_height: Some(1.3),
                color: Some("#ffffff".into()),
                ..mk_el("supporter-role", "text", "Supporter Role", 14.0, 255.0, 112.0, 20.0)
            },
        ],
    }
}

fn seed_builtin_templates(conn: &Connection) -> Result<(), String> {
    let builtins = [
        builtin_classic_4up_template(),
        builtin_compact_6up_template(),
        scale_poster_to_slip(builtin_poster_mp_halo()),
        scale_poster_to_slip(builtin_poster_rally_event()),
        scale_poster_to_slip(builtin_poster_up_bold()),
        scale_poster_to_slip(builtin_poster_up_diagonal()),
        scale_poster_to_slip(builtin_poster_minimal_appeal()),
        scale_poster_to_slip(builtin_poster_modern_profile()),
        scale_poster_to_slip(builtin_poster_festive_eid()),
        scale_poster_to_slip(builtin_modern_slip_2026()),
        scale_poster_to_slip(builtin_poster_green_mp()),
        scale_poster_to_slip(builtin_poster_multiband()),
    ];
    for tpl in builtins {
        let existing: Option<(String, String)> = conn
            .query_row(
                "SELECT page_config_json, elements_json FROM templates WHERE id = ?1",
                params![tpl.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        match existing {
            None => save_template(conn, &tpl)?,
            Some((_, el_json))
                if tpl.id == "builtin-classic-4up"
                    && (el_json.contains("photo-placeholder")
                        || el_json.contains("এডভোকেট আহমেদ আজম খান")) =>
            {
                save_template(conn, &tpl)?;
            }
            Some((pc_json, _))
                if tpl.id.starts_with("builtin-poster-")
                    && pc_json.contains("\"columns\":1") =>
            {
                save_template(conn, &tpl)?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn reset_builtin_template(conn: &Connection, template_id: &str) -> Result<Template, String> {
    let tpl = match template_id {
        "builtin-classic-4up" => builtin_classic_4up_template(),
        "builtin-compact-6up" => builtin_compact_6up_template(),
        "builtin-poster-mp-halo" => scale_poster_to_slip(builtin_poster_mp_halo()),
        "builtin-poster-rally-event" => scale_poster_to_slip(builtin_poster_rally_event()),
        "builtin-poster-up-bold" => scale_poster_to_slip(builtin_poster_up_bold()),
        "builtin-poster-up-diagonal" => scale_poster_to_slip(builtin_poster_up_diagonal()),
        "builtin-poster-minimal-appeal" => scale_poster_to_slip(builtin_poster_minimal_appeal()),
        "builtin-poster-modern-profile" => scale_poster_to_slip(builtin_poster_modern_profile()),
        "builtin-poster-festive-eid" => scale_poster_to_slip(builtin_poster_festive_eid()),
        "builtin-modern-slip-2026" => scale_poster_to_slip(builtin_modern_slip_2026()),
        "builtin-poster-green-mp" => scale_poster_to_slip(builtin_poster_green_mp()),
        "builtin-poster-multiband" => scale_poster_to_slip(builtin_poster_multiband()),
        _ => return Err("Not a built-in template".into()),
    };
    save_template(conn, &tpl)?;
    Ok(tpl)
}

pub fn seed_builtin_assets(conn: &Connection, asset_dirs: &[std::path::PathBuf]) -> Result<(), String> {
    let items = [
        ("builtin-symbol", "ধানের শীষ (Paddy Sheaf)", "builtin-symbol.png", "symbols"),
        ("builtin-sym-scales", "দাঁড়িপাল্লা (Scales)", "builtin-sym-scales.png", "symbols"),
        ("builtin-sym-boat", "নৌকা (Boat)", "builtin-sym-boat.png", "symbols"),
        ("builtin-sym-handfan", "হাতপাখা (Hand Fan)", "builtin-sym-handfan.png", "symbols"),
        ("builtin-sym-plough", "লাঙল (Plough)", "builtin-sym-plough.png", "symbols"),
        ("builtin-sym-shapla", "শাপলা (Water Lily)", "builtin-sym-shapla.png", "symbols"),
        ("builtin-sym-clock", "দেয়াল ঘড়ি (Wall Clock)", "builtin-sym-clock.png", "symbols"),
        ("builtin-sym-eagle", "ঈগল (Eagle)", "builtin-sym-eagle.png", "symbols"),
        ("builtin-sym-pineapple", "আনারস (Pineapple)", "builtin-sym-pineapple.png", "symbols"),
        ("builtin-sym-bicycle", "বাইসাইকেল (Bicycle)", "builtin-sym-bicycle.png", "symbols"),
        ("builtin-sym-cup", "কাপ-পিরিচ (Cup & Saucer)", "builtin-sym-cup.png", "symbols"),
        ("builtin-leaders", "Leaders Banner", "builtin-leaders.png", "banners"),
        ("builtin-candidate", "Sample Candidate", "builtin-candidate.png", "portraits"),
    ];
    let now = Utc::now().to_rfc3339();
    for (id, name, filename, category) in items {
        if let Some(found) = asset_dirs
            .iter()
            .map(|d| d.join(filename))
            .find(|p| p.exists())
        {
            let existing_fav: i64 = conn
                .query_row(
                    "SELECT is_favorite FROM assets WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            let asset = Asset {
                id: id.into(),
                name: name.into(),
                kind: "image".into(),
                category: category.into(),
                is_favorite: existing_fav != 0,
                file_path: found.to_string_lossy().to_string(),
                mime_type: "image/png".into(),
                created_at: now.clone(),
            };
            save_asset(conn, &asset)?;
        }
    }
    Ok(())
}

pub fn save_project_with_voters(
    conn: &mut Connection,
    project: &Project,
    voters: &[Voter],
) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let meta_json = serde_json::to_string(&project.meta).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT OR REPLACE INTO projects (id, name, source_type, source_filename, meta_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            project.id,
            project.name,
            project.source_type,
            project.source_filename,
            meta_json,
            project.created_at,
            project.updated_at
        ],
    )
    .map_err(|e| e.to_string())?;

    {
        let mut stmt = tx
            .prepare(
                "INSERT OR REPLACE INTO voters
                 (id, project_id, serial_no, serial_num, name, voter_no, father_name, mother_name, occupation, dob, address, status, is_selected)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            )
            .map_err(|e| e.to_string())?;

        for v in voters {
            stmt.execute(params![
                v.id,
                v.project_id,
                v.serial_no,
                v.serial_num,
                v.name,
                v.voter_no,
                v.father_name,
                v.mother_name,
                v.occupation,
                v.dob,
                v.address,
                v.status.as_str(),
                if v.is_selected { 1 } else { 0 }
            ])
            .map_err(|e| e.to_string())?;
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_projects(conn: &Connection) -> Result<Vec<Project>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.name, p.source_type, p.source_filename, p.meta_json, p.created_at, p.updated_at,
                    (SELECT COUNT(*) FROM voters v WHERE v.project_id = p.id) as total_count,
                    (SELECT COUNT(*) FROM voters v WHERE v.project_id = p.id AND v.status = 'active') as active_count
             FROM projects p
             ORDER BY p.updated_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            let meta_json: String = r.get(4)?;
            let meta: ProjectMeta = serde_json::from_str(&meta_json).unwrap_or_default();
            Ok(Project {
                id: r.get(0)?,
                name: r.get(1)?,
                source_type: r.get(2)?,
                source_filename: r.get(3)?,
                meta,
                created_at: r.get(5)?,
                updated_at: r.get(6)?,
                total_count: r.get(7)?,
                active_count: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn update_project_meta(
    conn: &Connection,
    project_id: &str,
    name: &str,
    meta: &ProjectMeta,
) -> Result<(), String> {
    let meta_json = serde_json::to_string(meta).map_err(|e| e.to_string())?;
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE projects SET name = ?1, meta_json = ?2, updated_at = ?3 WHERE id = ?4",
        params![name, meta_json, now, project_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_project(conn: &Connection, project_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM projects WHERE id = ?1", params![project_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn query_voters(conn: &Connection, q: &VoterQuery) -> Result<VoterQueryResult, String> {
    let mut where_clauses = vec!["project_id = ?1".to_string()];
    let mut sql_params: Vec<rusqlite::types::Value> = vec![q.project_id.clone().into()];

    if let Some(st) = q.status.as_deref().filter(|s| !s.is_empty() && *s != "all") {
        sql_params.push(st.to_string().into());
        where_clauses.push(format!("status = ?{}", sql_params.len()));
    }
    if let Some(from) = q.serial_from {
        sql_params.push(from.into());
        where_clauses.push(format!("serial_num >= ?{}", sql_params.len()));
    }
    if let Some(to) = q.serial_to {
        sql_params.push(to.into());
        where_clauses.push(format!("serial_num <= ?{}", sql_params.len()));
    }
    if let Some(search) = q.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{search}%");
        let idx1 = sql_params.len() + 1;
        sql_params.push(like.clone().into());
        let idx2 = sql_params.len() + 1;
        sql_params.push(like.clone().into());
        let idx3 = sql_params.len() + 1;
        sql_params.push(like.clone().into());
        let idx4 = sql_params.len() + 1;
        sql_params.push(like.clone().into());
        let idx5 = sql_params.len() + 1;
        sql_params.push(like.into());
        where_clauses.push(format!(
            "(serial_no LIKE ?{idx1} OR name LIKE ?{idx2} OR voter_no LIKE ?{idx3} OR father_name LIKE ?{idx4} OR address LIKE ?{idx5})"
        ));
    }

    let where_sql = where_clauses.join(" AND ");
    let count_sql = format!(
        "SELECT COUNT(*),
                COALESCE(SUM(CASE WHEN status = 'active' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN is_selected = 1 THEN 1 ELSE 0 END), 0)
         FROM voters WHERE {where_sql}"
    );
    let (total_matching, active_matching, selected_matching): (i64, i64, i64) = conn
        .query_row(&count_sql, rusqlite::params_from_iter(sql_params.iter()), |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .map_err(|e| e.to_string())?;

    let offset = (q.page.max(1) - 1) * q.page_size.max(1);
    let limit_idx = sql_params.len() + 1;
    let offset_idx = sql_params.len() + 2;
    sql_params.push(q.page_size.max(1).into());
    sql_params.push(offset.into());

    let data_sql = format!(
        "SELECT id, project_id, serial_no, serial_num, name, voter_no, father_name, mother_name, occupation, dob, address, status, is_selected
         FROM voters WHERE {where_sql}
         ORDER BY serial_num ASC, rowid ASC
         LIMIT ?{limit_idx} OFFSET ?{offset_idx}"
    );

    let mut stmt = conn.prepare(&data_sql).map_err(|e| e.to_string())?;
    let items = stmt
        .query_map(rusqlite::params_from_iter(sql_params.iter()), |r| {
            let status_str: String = r.get(11)?;
            let sel_int: i64 = r.get(12)?;
            Ok(Voter {
                id: r.get(0)?,
                project_id: r.get(1)?,
                serial_no: r.get(2)?,
                serial_num: r.get(3)?,
                name: r.get(4)?,
                voter_no: r.get(5)?,
                father_name: r.get(6)?,
                mother_name: r.get(7)?,
                occupation: r.get(8)?,
                dob: r.get(9)?,
                address: r.get(10)?,
                status: VoterStatus::from_str(&status_str),
                is_selected: sel_int != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(VoterQueryResult {
        items,
        total_matching,
        active_matching,
        selected_matching,
    })
}

pub fn upsert_voter(conn: &Connection, v: &Voter) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO voters
         (id, project_id, serial_no, serial_num, name, voter_no, father_name, mother_name, occupation, dob, address, status, is_selected)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            v.id,
            v.project_id,
            v.serial_no,
            v.serial_num,
            v.name,
            v.voter_no,
            v.father_name,
            v.mother_name,
            v.occupation,
            v.dob,
            v.address,
            v.status.as_str(),
            if v.is_selected { 1 } else { 0 }
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_voter(conn: &Connection, voter_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM voters WHERE id = ?1", params![voter_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn set_voters_selected_bulk(
    conn: &Connection,
    project_id: &str,
    selected: bool,
    only_active: bool,
) -> Result<(), String> {
    if only_active {
        conn.execute(
            "UPDATE voters SET is_selected = ?1 WHERE project_id = ?2 AND status = 'active'",
            params![if selected { 1 } else { 0 }, project_id],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "UPDATE voters SET is_selected = ?1 WHERE project_id = ?2",
            params![if selected { 1 } else { 0 }, project_id],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn get_voters_for_export(
    conn: &Connection,
    project_id: &str,
    scope: &str,
    serial_from: Option<i64>,
    serial_to: Option<i64>,
    single_voter_id: Option<&str>,
) -> Result<Vec<Voter>, String> {
    let mut sql = String::from(
        "SELECT id, project_id, serial_no, serial_num, name, voter_no, father_name, mother_name, occupation, dob, address, status, is_selected
         FROM voters WHERE project_id = ?1",
    );
    let mut params_vec: Vec<rusqlite::types::Value> = vec![project_id.to_string().into()];

    if let Some(vid) = single_voter_id {
        params_vec.push(vid.to_string().into());
        sql.push_str(&format!(" AND id = ?{}", params_vec.len()));
    } else {
        match scope {
            "selected" => sql.push_str(" AND is_selected = 1"),
            "range" => {
                sql.push_str(" AND status = 'active'");
                if let Some(f) = serial_from {
                    params_vec.push(f.into());
                    sql.push_str(&format!(" AND serial_num >= ?{}", params_vec.len()));
                }
                if let Some(t) = serial_to {
                    params_vec.push(t.into());
                    sql.push_str(&format!(" AND serial_num <= ?{}", params_vec.len()));
                }
            }
            _ => sql.push_str(" AND status = 'active'"),
        }
    }
    sql.push_str(" ORDER BY serial_num ASC, rowid ASC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(params_vec.iter()), |r| {
            let status_str: String = r.get(11)?;
            let sel_int: i64 = r.get(12)?;
            Ok(Voter {
                id: r.get(0)?,
                project_id: r.get(1)?,
                serial_no: r.get(2)?,
                serial_num: r.get(3)?,
                name: r.get(4)?,
                voter_no: r.get(5)?,
                father_name: r.get(6)?,
                mother_name: r.get(7)?,
                occupation: r.get(8)?,
                dob: r.get(9)?,
                address: r.get(10)?,
                status: VoterStatus::from_str(&status_str),
                is_selected: sel_int != 0,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn list_templates(conn: &Connection) -> Result<Vec<Template>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, page_config_json, elements_json, is_builtin, updated_at
             FROM templates ORDER BY is_builtin DESC, updated_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            let pc_json: String = r.get(2)?;
            let el_json: String = r.get(3)?;
            let pc: PageConfig = serde_json::from_str(&pc_json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(e))
            })?;
            let els: Vec<CanvasElement> = serde_json::from_str(&el_json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(3, rusqlite::types::Type::Text, Box::new(e))
            })?;
            let b: i64 = r.get(4)?;
            Ok(Template {
                id: r.get(0)?,
                name: r.get(1)?,
                page_config: pc,
                elements: els,
                is_builtin: b != 0,
                updated_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn save_template(conn: &Connection, tpl: &Template) -> Result<(), String> {
    let pc_json = serde_json::to_string(&tpl.page_config).map_err(|e| e.to_string())?;
    let el_json = serde_json::to_string(&tpl.elements).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO templates (id, name, page_config_json, elements_json, is_builtin, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            tpl.id,
            tpl.name,
            pc_json,
            el_json,
            if tpl.is_builtin { 1 } else { 0 },
            tpl.updated_at
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_template(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM templates WHERE id = ?1 AND is_builtin = 0",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_asset(conn: &Connection, asset: &Asset) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO assets (id, name, kind, category, is_favorite, file_path, mime_type, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            asset.id,
            asset.name,
            asset.kind,
            asset.category,
            if asset.is_favorite { 1 } else { 0 },
            asset.file_path,
            asset.mime_type,
            asset.created_at
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_assets(conn: &Connection) -> Result<Vec<Asset>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, kind, category, is_favorite, file_path, mime_type, created_at
             FROM assets ORDER BY is_favorite DESC, created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            let fav: i64 = r.get(4)?;
            Ok(Asset {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: r.get(2)?,
                category: r.get(3)?,
                is_favorite: fav != 0,
                file_path: r.get(5)?,
                mime_type: r.get(6)?,
                created_at: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn get_asset_by_id(conn: &Connection, id: &str) -> Result<Asset, String> {
    conn.query_row(
        "SELECT id, name, kind, category, is_favorite, file_path, mime_type, created_at
         FROM assets WHERE id = ?1",
        params![id],
        |r| {
            let fav: i64 = r.get(4)?;
            Ok(Asset {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: r.get(2)?,
                category: r.get(3)?,
                is_favorite: fav != 0,
                file_path: r.get(5)?,
                mime_type: r.get(6)?,
                created_at: r.get(7)?,
            })
        },
    )
    .map_err(|e| format!("Asset not found: {e}"))
}

pub fn update_asset_meta(
    conn: &Connection,
    id: &str,
    category: &str,
    is_favorite: bool,
) -> Result<(), String> {
    conn.execute(
        "UPDATE assets SET category = ?1, is_favorite = ?2 WHERE id = ?3",
        params![category, if is_favorite { 1 } else { 0 }, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_asset(conn: &Connection, id: &str) -> Result<(), String> {
    if id.starts_with("builtin-") {
        return Err("Built-in library assets cannot be deleted".into());
    }
    if let Ok(asset) = get_asset_by_id(conn, id) {
        let _ = std::fs::remove_file(&asset.file_path);
    }
    conn.execute("DELETE FROM assets WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
