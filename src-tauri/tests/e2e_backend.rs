use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::Utc;
use voterslip_studio_lib::db;
use voterslip_studio_lib::excel_parser;
use voterslip_studio_lib::models::{Project, VoterQuery, VoterStatus};
use voterslip_studio_lib::pdf_parser;
use voterslip_studio_lib::typst_export;

fn nfc(s: &str) -> String {
    s.replace("\u{09AF}\u{09BC}", "\u{09DF}")
        .replace("\u{09A1}\u{09BC}", "\u{09DC}")
        .replace("\u{09A2}\u{09BC}", "\u{09DD}")
}

#[test]
fn test_parse_sample_ec_pdf_and_export_all_745() {
    let pdf_path = Path::new("/Users/macbookm2air/Desktop/voterslip-generator/300598_com_745_female_without_photo_44_2023-10-1.pdf");
    assert!(pdf_path.exists(), "Sample PDF missing");

    let (meta, voters) = pdf_parser::parse_ec_pdf(pdf_path, "proj-test").expect("PDF parse failed");

    println!("Parsed metadata: {:?}", meta);
    assert!(meta.district.contains("ফেনী"), "District mismatch: {}", meta.district);
    assert!(meta.upazila.contains("সোনাগাজী"), "Upazila mismatch: {}", meta.upazila);
    assert!(meta.union_ward.contains(&nfc("ওয়ার্ড নং-০২")), "Ward mismatch: {:?}", meta.union_ward);
    assert!(meta.voter_area_code.contains("০৫৯৮"), "Area code mismatch: {}", meta.voter_area_code);
    assert!(meta.voter_area.contains(&nfc("উত্তর চর চান্দিয়া")), "Area mismatch: {}", meta.voter_area);

    assert_eq!(voters.len(), 775, "Expected 775 total voter slots");
    let active: Vec<_> = voters.iter().filter(|v| v.status == VoterStatus::Active).collect();
    let deleted_or_migrated: Vec<_> = voters.iter().filter(|v| v.status != VoterStatus::Active).collect();
    assert_eq!(active.len(), 745, "Expected 745 active voters");
    assert_eq!(deleted_or_migrated.len(), 30, "Expected 30 deleted/migrated slots");

    // Verify zero unmapped [0x...] or stray Latin-1 artifacts across all 775 voters
    let bad_chars = ['Ï', '×', 'ſ', 'ē', 'Ĥ', 'Ù', 'Ň', 'ĥ', '◌'];
    for v in &voters {
        for field in [&v.name, &v.father_name, &v.mother_name, &v.occupation, &v.address] {
            assert!(!field.contains("[0"), "Unmapped GID in voter {}: {}", v.serial_no, field);
            for bc in bad_chars {
                assert!(!field.contains(bc), "Corrupt char '{}' in voter {}: {}", bc, v.serial_no, field);
            }
        }
    }

    // Spot check specific voters
    let v1 = &voters[0];
    assert_eq!(v1.serial_no, "০০১");
    assert_eq!(v1.name, "রহিমা আক্তার");
    assert_eq!(v1.voter_no, "৩০০৫৯৮২০০০১৫");
    assert_eq!(v1.father_name, "আবুল কালাম");
    assert_eq!(v1.mother_name, "নুর বানু");
    assert_eq!(v1.occupation, "গৃহিনী");
    assert_eq!(v1.dob, "০৩/০৫/১৯৬৮");

    let v2 = &voters[1];
    assert_eq!(v2.name, "খাদিজা আক্তার");
    assert_eq!(v2.father_name, "মনির আহম্মদ");

    assert_eq!(voters[6].status, VoterStatus::Deleted); // 007
    assert_eq!(voters[34].status, VoterStatus::Migrated); // 035

    let v464 = &voters[463];
    assert!(v464.address.contains("মুক্তিযোদ্ধা"), "Expected মুক্তিযোদ্ধা in address: {}", v464.address);

    let v775 = &voters[774];
    assert_eq!(v775.serial_no, "৭৭৫");
    assert_eq!(v775.name, nfc("আয়েশা বিনতে নজরুল"));

    // SQLite CRUD roundtrip
    let tmp_dir = std::env::temp_dir().join(format!("voterslip-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let db_path = tmp_dir.join("test.db");
    let mut conn = db::init_db(&db_path).expect("init_db failed");

    let now = Utc::now().to_rfc3339();
    let project = Project {
        id: "proj-test".into(),
        name: "Test Feni Ward 2".into(),
        source_type: "pdf".into(),
        source_filename: "300598.pdf".into(),
        meta: meta.clone(),
        total_count: voters.len() as i64,
        active_count: active.len() as i64,
        created_at: now.clone(),
        updated_at: now,
    };
    db::save_project_with_voters(&mut conn, &project, &voters).expect("save project failed");

    let qr = db::query_voters(
        &conn,
        &VoterQuery {
            project_id: "proj-test".into(),
            search: Some("রহিমা আক্তার".into()),
            status: Some("active".into()),
            serial_from: Some(1),
            serial_to: Some(50),
            page: 1,
            page_size: 25,
        },
    )
    .expect("query_voters failed");
    assert!(qr.total_matching >= 1);

    // Export all 745 active voters using builtin 4-up A4 template + builtin graphic assets
    db::seed_builtin_assets(&conn, &[PathBuf::from("resources/assets")]).expect("seed_builtin_assets failed");
    let assets = db::list_assets(&conn).expect("list_assets failed");
    assert_eq!(assets.len(), 13, "Expected 13 built-in library assets");
    let templates = db::list_templates(&conn).expect("list_templates failed");
    assert_eq!(templates.len(), 12, "Expected 12 built-in templates");

    let tpl = db::builtin_classic_4up_template();
    let active_owned: Vec<_> = voters
        .iter()
        .filter(|v| v.status == VoterStatus::Active)
        .cloned()
        .collect();
    let out_pdf = tmp_dir.join("all_745_slips.pdf");
    let font_dirs = vec![PathBuf::from("resources/fonts")];
    let res = typst_export::export_slips(
        &tpl,
        &project,
        &active_owned,
        &assets,
        &font_dirs,
        &out_pdf,
        "pdf",
        None,
        &tmp_dir.join("work"),
    )
    .expect("Typst PDF export failed");

    println!("Typst exported {} pages ({} voters) in {} ms -> {:?}", res.page_count, res.voter_count, res.elapsed_ms, res.output_paths);
    assert_eq!(res.voter_count, 745);
    assert_eq!(res.page_count, 187);
    assert!(out_pdf.exists());

    // Render Page 1 to PNG for visual inspection
    let page1_png = tmp_dir.join("page1.png");
    let first4: Vec<_> = active_owned.iter().take(4).cloned().collect();
    let png_res = typst_export::export_slips(
        &tpl,
        &project,
        &first4,
        &assets,
        &font_dirs,
        &page1_png,
        "png",
        None,
        &tmp_dir.join("work_png"),
    )
    .expect("Typst PNG export failed");
    assert!(Path::new(&png_res.output_paths[0]).exists());
    // Copy page1.png to artifact dir for inspection
    let _ = std::fs::copy(
        &png_res.output_paths[0],
        "/Users/macbookm2air/.gemini/antigravity/brain/6b16c35c-5c5a-4496-999b-a6431c21bbca/test_slip_page1.png",
    );

    // Verify pdfinfo if available
    if let Ok(out) = Command::new("pdfinfo").arg(&out_pdf).output() {
        let info = String::from_utf8_lossy(&out.stdout);
        assert!(info.contains("Pages:           187") || info.contains("187"), "pdfinfo: {info}");
    }
    if let Ok(out) = Command::new("pdftotext").args(["-f", "1", "-l", "1"]).arg(&out_pdf).arg("-").output() {
        let txt = String::from_utf8_lossy(&out.stdout);
        assert!(txt.contains("৩০০৫৯৮২০০০১৫"), "Missing voter 1 in PDF text");
        assert!(txt.contains("৩০০৫৯৮২০০০১৮"), "Missing voter 2 in PDF text");
        assert!(txt.contains("৩০০৫৯৮২০০০১৯"), "Missing voter 3 in PDF text");
        assert!(txt.contains("৩০০৫৯৮২০০০২১"), "Missing voter 4 in PDF text");
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_csv_spreadsheet_import() {
    let tmp_dir = std::env::temp_dir().join(format!("voterslip-csv-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let csv_path = tmp_dir.join("sample.csv");
    std::fs::write(
        &csv_path,
        "ক্রমিক,নাম,ভোটার নং,পিতা,মাতা,পেশা,জন্ম তারিখ,ঠিকানা\n\
         ০০১,রহিমা আক্তার,৩০০৫৯৮২০০০১৫,আবুল কালাম,নুর বানু,গৃহিনী,০৩/০৫/১৯৬৮,সোনাগাজী ফেনী\n\
         ০০২,করিম উদ্দিন,৩০০৫৯৮২০০০১৬,রহিম উদ্দিন,আমেনা বেগম,ব্যবসা,০১/০১/১৯৮০,ফেনী\n",
    )
    .unwrap();

    let preview = excel_parser::inspect_spreadsheet(&csv_path, None).expect("inspect failed");
    assert_eq!(preview.total_rows, 2);
    assert_eq!(preview.suggested_mapping.name.as_deref(), Some("নাম"));
    assert_eq!(preview.suggested_mapping.voter_no.as_deref(), Some("ভোটার নং"));

    let voters = excel_parser::parse_spreadsheet(
        &csv_path,
        None,
        &preview.suggested_mapping,
        "proj-csv",
    )
    .expect("parse_spreadsheet failed");
    assert_eq!(voters.len(), 2);
    assert_eq!(voters[0].name, "রহিমা আক্তার");
    assert_eq!(voters[1].father_name, "রহিম উদ্দিন");

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_solid_background_removal() {
    use voterslip_studio_lib::bg_remove;

    let sym_bytes = std::fs::read("resources/assets/builtin-symbol.png").expect("read builtin-symbol.png");
    let out_png = bg_remove::remove_solid_background(&sym_bytes, 45, 16)
        .expect("remove_solid_background failed");

    // Verify valid PNG magic header
    assert_eq!(&out_png[0..8], b"\x89PNG\r\n\x1a\n");

    // Verify transparent corner pixel and opaque center foreground pixel
    let img = image::load_from_memory(&out_png).expect("decode output PNG").to_rgba8();
    assert_eq!(img.get_pixel(0, 0).0[3], 0, "Top-left corner should be transparent");
    let (w, h) = img.dimensions();
    let has_opaque = (0..h).any(|y| (0..w).any(|x| img.get_pixel(x, y).0[3] == 255));
    assert!(has_opaque, "Foreground pixels should remain opaque");

    // Save sample cutout to artifact dir for visual inspection
    let _ = std::fs::write(
        "/Users/macbookm2air/.gemini/antigravity/brain/6b16c35c-5c5a-4496-999b-a6431c21bbca/test_nobg_symbol.png",
        &out_png,
    );
}
