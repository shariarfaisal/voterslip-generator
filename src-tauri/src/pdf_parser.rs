use std::collections::{HashMap, HashSet};
use std::path::Path;

use lopdf::{Document, Object, ObjectId};
use regex::Regex;
use uuid::Uuid;

use crate::ec_bangla::{decode_ec_gids, parse_bn_or_ascii_int, parse_tounicode_cmap};
use crate::models::{ProjectMeta, Voter, VoterStatus};

#[derive(Debug, Clone)]
struct TextSpan {
    x: f64,
    y: f64,
    font_size: f64,
    text: String,
}

#[derive(Debug, Clone)]
struct CellRect {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

fn as_f64(obj: &Object) -> Option<f64> {
    match obj {
        Object::Real(v) => Some(*v as f64),
        Object::Integer(v) => Some(*v as f64),
        _ => None,
    }
}

fn mul_matrix(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

fn collect_font_info(
    doc: &Document,
    page_id: ObjectId,
) -> (HashMap<Vec<u8>, HashMap<u16, String>>, HashSet<Vec<u8>>) {
    let mut cmaps = HashMap::new();
    let mut cid_fonts = HashSet::new();

    if let Ok((res_opt, _)) = doc.get_page_resources(page_id) {
        if let Some(res) = res_opt {
            if let Ok(fonts_obj) = res.get(b"Font") {
                if let Ok(fonts_dict) = fonts_obj.as_dict().or_else(|_| {
                    fonts_obj
                        .as_reference()
                        .and_then(|id| doc.get_object(id))
                        .and_then(|o| o.as_dict())
                }) {
                    for (name, val) in fonts_dict.iter() {
                        let font_dict = match val {
                            Object::Reference(id) => doc.get_object(*id).and_then(|o| o.as_dict()),
                            Object::Dictionary(d) => Ok(d),
                            _ => continue,
                        };
                        if let Ok(fd) = font_dict {
                            let is_cid = fd
                                .get(b"Subtype")
                                .and_then(|o| o.as_name())
                                .map(|n| n == b"Type0")
                                .unwrap_or(false)
                                || fd
                                    .get(b"Encoding")
                                    .and_then(|o| o.as_name())
                                    .map(|n| n == b"Identity-H")
                                    .unwrap_or(false);
                            if is_cid {
                                cid_fonts.insert(name.clone());
                            }
                            if let Ok(Object::Reference(tu_id)) = fd.get(b"ToUnicode") {
                                if let Ok(Object::Stream(stream)) = doc.get_object(*tu_id) {
                                    let bytes = stream
                                        .decompressed_content()
                                        .unwrap_or_else(|_| stream.content.clone());
                                    cmaps.insert(name.clone(), parse_tounicode_cmap(&bytes));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    (cmaps, cid_fonts)
}

fn decode_pdf_bytes(
    bytes: &[u8],
    font_name: &[u8],
    cmaps: &HashMap<Vec<u8>, HashMap<u16, String>>,
    cid_fonts: &HashSet<Vec<u8>>,
) -> String {
    if cid_fonts.contains(font_name) || bytes.len() >= 2 && bytes[0] == 0 {
        let mut gids = Vec::with_capacity(bytes.len() / 2);
        for chunk in bytes.chunks_exact(2) {
            gids.push(u16::from_be_bytes([chunk[0], chunk[1]]));
        }
        let empty = HashMap::new();
        let cmap = cmaps.get(font_name).unwrap_or(&empty);
        decode_ec_gids(&gids, cmap)
    } else {
        String::from_utf8_lossy(bytes).to_string()
    }
}

fn extract_page_elements(
    doc: &Document,
    page_id: ObjectId,
) -> Result<(Vec<TextSpan>, Vec<CellRect>), String> {
    let (cmaps, cid_fonts) = collect_font_info(doc, page_id);
    let content_bytes = doc
        .get_page_content(page_id)
        .map_err(|e| format!("Failed to read page content: {e}"))?;
    let content = lopdf::content::Content::decode(&content_bytes)
        .map_err(|e| format!("Failed to decode page content: {e}"))?;

    let mut ctm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut stack: Vec<[f64; 6]> = Vec::new();
    let mut tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut tlm = tm;
    let mut font_size = 10.0;
    let mut font_name: Vec<u8> = Vec::new();
    let mut leading = 12.0;

    let mut spans = Vec::new();
    let mut rects = Vec::new();
    let mut h_lines: Vec<(f64, f64, f64)> = Vec::new(); // (y, x1, x2)
    let mut v_lines: Vec<(f64, f64, f64)> = Vec::new(); // (x, y1, y2)
    let mut cur_pt: Option<(f64, f64)> = None;

    for op in &content.operations {
        match op.operator.as_str() {
            "q" => stack.push(ctm),
            "Q" => {
                if let Some(prev) = stack.pop() {
                    ctm = prev;
                }
            }
            "cm" if op.operands.len() == 6 => {
                if let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (
                    as_f64(&op.operands[0]),
                    as_f64(&op.operands[1]),
                    as_f64(&op.operands[2]),
                    as_f64(&op.operands[3]),
                    as_f64(&op.operands[4]),
                    as_f64(&op.operands[5]),
                ) {
                    ctm = mul_matrix([a, b, c, d, e, f], ctm);
                }
            }
            "BT" => {
                tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
                tlm = tm;
            }
            "Tf" if op.operands.len() >= 2 => {
                if let Ok(n) = op.operands[0].as_name() {
                    font_name = n.to_vec();
                }
                if let Some(sz) = as_f64(&op.operands[1]) {
                    font_size = sz;
                }
            }
            "TL" if !op.operands.is_empty() => {
                if let Some(l) = as_f64(&op.operands[0]) {
                    leading = l;
                }
            }
            "Td" if op.operands.len() >= 2 => {
                if let (Some(tx), Some(ty)) = (as_f64(&op.operands[0]), as_f64(&op.operands[1])) {
                    tlm = mul_matrix([1.0, 0.0, 0.0, 1.0, tx, ty], tlm);
                    tm = tlm;
                }
            }
            "TD" if op.operands.len() >= 2 => {
                if let (Some(tx), Some(ty)) = (as_f64(&op.operands[0]), as_f64(&op.operands[1])) {
                    leading = -ty;
                    tlm = mul_matrix([1.0, 0.0, 0.0, 1.0, tx, ty], tlm);
                    tm = tlm;
                }
            }
            "Tm" if op.operands.len() == 6 => {
                if let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (
                    as_f64(&op.operands[0]),
                    as_f64(&op.operands[1]),
                    as_f64(&op.operands[2]),
                    as_f64(&op.operands[3]),
                    as_f64(&op.operands[4]),
                    as_f64(&op.operands[5]),
                ) {
                    tm = [a, b, c, d, e, f];
                    tlm = tm;
                }
            }
            "T*" => {
                tlm = mul_matrix([1.0, 0.0, 0.0, 1.0, 0.0, -leading], tlm);
                tm = tlm;
            }
            "Tj" if !op.operands.is_empty() => {
                let m = mul_matrix(tm, ctm);
                let is_rotated = m[1].abs() > 0.05 || m[2].abs() > 0.05;
                let eff_size = font_size * (m[0] * m[0] + m[1] * m[1]).sqrt();
                if !is_rotated && eff_size < 20.0 {
                    if let Object::String(bytes, _) = &op.operands[0] {
                        let text = decode_pdf_bytes(bytes, &font_name, &cmaps, &cid_fonts);
                        if !text.trim().is_empty() {
                            spans.push(TextSpan {
                                x: m[4],
                                y: m[5],
                                font_size: eff_size,
                                text,
                            });
                        }
                    }
                }
            }
            "TJ" if !op.operands.is_empty() => {
                let m = mul_matrix(tm, ctm);
                let is_rotated = m[1].abs() > 0.05 || m[2].abs() > 0.05;
                let eff_size = font_size * (m[0] * m[0] + m[1] * m[1]).sqrt();
                if !is_rotated && eff_size < 20.0 {
                    if let Object::Array(items) = &op.operands[0] {
                        let mut combined = String::new();
                        for item in items {
                            if let Object::String(bytes, _) = item {
                                combined.push_str(&decode_pdf_bytes(
                                    bytes,
                                    &font_name,
                                    &cmaps,
                                    &cid_fonts,
                                ));
                            }
                        }
                        if !combined.trim().is_empty() {
                            spans.push(TextSpan {
                                x: m[4],
                                y: m[5],
                                font_size: eff_size,
                                text: combined,
                            });
                        }
                    }
                }
            }
            "re" if op.operands.len() == 4 => {
                if let (Some(x), Some(y), Some(w), Some(h)) = (
                    as_f64(&op.operands[0]),
                    as_f64(&op.operands[1]),
                    as_f64(&op.operands[2]),
                    as_f64(&op.operands[3]),
                ) {
                    let x1 = ctm[0] * x + ctm[4];
                    let y1 = ctm[3] * y + ctm[5];
                    let x2 = ctm[0] * (x + w) + ctm[4];
                    let y2 = ctm[3] * (y + h) + ctm[5];
                    let (min_x, max_x) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
                    let (min_y, max_y) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
                    if (max_x - min_x) > 150.0
                        && (max_x - min_x) < 350.0
                        && (max_y - min_y) > 40.0
                        && (max_y - min_y) < 160.0
                    {
                        rects.push(CellRect {
                            x1: min_x,
                            y1: min_y,
                            x2: max_x,
                            y2: max_y,
                        });
                    }
                }
            }
            "m" if op.operands.len() == 2 => {
                if let (Some(x), Some(y)) = (as_f64(&op.operands[0]), as_f64(&op.operands[1])) {
                    cur_pt = Some((ctm[0] * x + ctm[4], ctm[3] * y + ctm[5]));
                }
            }
            "l" if op.operands.len() == 2 => {
                if let (Some((px, py)), Some(x), Some(y)) = (
                    cur_pt,
                    as_f64(&op.operands[0]),
                    as_f64(&op.operands[1]),
                ) {
                    let nx = ctm[0] * x + ctm[4];
                    let ny = ctm[3] * y + ctm[5];
                    if (py - ny).abs() < 0.8 && (px - nx).abs() > 150.0 {
                        h_lines.push((py, px.min(nx), px.max(nx)));
                    } else if (px - nx).abs() < 0.8 && (py - ny).abs() > 40.0 {
                        v_lines.push((px, py.min(ny), py.max(ny)));
                    }
                    cur_pt = Some((nx, ny));
                }
            }
            _ => {}
        }
    }

    if rects.is_empty() && h_lines.len() >= 2 && v_lines.len() >= 2 {
        rects = build_grid_from_lines(&h_lines, &v_lines);
    }

    // Deduplicate and sort top-to-bottom (descending y), left-to-right (ascending x)
    rects.sort_by(|a, b| {
        if (a.y2 - b.y2).abs() > 5.0 {
            b.y2.partial_cmp(&a.y2).unwrap()
        } else {
            a.x1.partial_cmp(&b.x1).unwrap()
        }
    });

    let mut deduped: Vec<CellRect> = Vec::new();
    for r in rects {
        let dup = deduped.iter().any(|d| {
            (d.x1 - r.x1).abs() < 2.0
                && (d.y1 - r.y1).abs() < 2.0
                && (d.x2 - r.x2).abs() < 2.0
                && (d.y2 - r.y2).abs() < 2.0
        });
        if !dup {
            deduped.push(r);
        }
    }

    Ok((spans, deduped))
}

fn build_grid_from_lines(h_lines: &[(f64, f64, f64)], v_lines: &[(f64, f64, f64)]) -> Vec<CellRect> {
    let mut ys: Vec<f64> = h_lines.iter().map(|h| h.0).collect();
    ys.sort_by(|a, b| b.partial_cmp(a).unwrap());
    ys.dedup_by(|a, b| (*a - *b).abs() < 3.0);

    let mut xs: Vec<f64> = v_lines.iter().map(|v| v.0).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xs.dedup_by(|a, b| (*a - *b).abs() < 3.0);

    let mut out = Vec::new();
    if xs.len() < 4 || ys.len() < 2 {
        return out;
    }

    // Standard EC table has 3 columns (4 vertical grid lines)
    for row in 0..(ys.len() - 1) {
        let y_top = ys[row];
        let y_bot = ys[row + 1];
        let h = y_top - y_bot;
        if !(45.0..=150.0).contains(&h) {
            continue;
        }
        for col in 0..(xs.len() - 1) {
            let x1 = xs[col];
            let x2 = xs[col + 1];
            let w = x2 - x1;
            if (150.0..=320.0).contains(&w) {
                out.push(CellRect {
                    x1,
                    y1: y_bot,
                    x2,
                    y2: y_top,
                });
            }
        }
    }
    out
}

fn spans_to_lines(mut spans: Vec<TextSpan>) -> Vec<String> {
    spans.sort_by(|a, b| {
        if (a.y - b.y).abs() > 2.5 {
            b.y.partial_cmp(&a.y).unwrap()
        } else {
            a.x.partial_cmp(&b.x).unwrap()
        }
    });

    let mut lines: Vec<(f64, Vec<TextSpan>)> = Vec::new();
    for sp in spans {
        if let Some(last) = lines.last_mut() {
            if (last.0 - sp.y).abs() <= 2.5 {
                last.1.push(sp);
                continue;
            }
        }
        lines.push((sp.y, vec![sp]));
    }

    lines
        .into_iter()
        .map(|(_, mut row)| {
            row.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
            let mut joined = String::new();
            let mut prev_x: Option<f64> = None;
            for sp in row {
                let t = sp.text.trim();
                if t.is_empty() {
                    continue;
                }
                if let Some(px) = prev_x {
                    if sp.x - px > 4.0 && !joined.ends_with(' ') {
                        joined.push(' ');
                    }
                }
                joined.push_str(t);
                prev_x = Some(sp.x + (t.chars().count() as f64) * sp.font_size * 0.35);
            }
            joined.trim().to_string()
        })
        .filter(|l| !l.is_empty())
        .collect()
}

fn parse_cover_meta(spans: Vec<TextSpan>) -> ProjectMeta {
    let mut meta = ProjectMeta::default();
    // Group spans by y
    let mut rows: Vec<(f64, Vec<TextSpan>)> = Vec::new();
    let mut sorted = spans;
    sorted.sort_by(|a, b| b.y.partial_cmp(&a.y).unwrap());
    for sp in sorted {
        if let Some(last) = rows.last_mut() {
            if (last.0 - sp.y).abs() <= 3.0 {
                last.1.push(sp);
                continue;
            }
        }
        rows.push((sp.y, vec![sp]));
    }

    for (_, mut row) in rows {
        row.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
        let line: String = row
            .iter()
            .map(|s| s.text.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let clean = line.trim();
        if let Some(rest) = clean.strip_prefix("জেলা:") {
            meta.district = rest.trim().to_string();
        }
        if clean.contains("ভোটার তালিকা প্রকাশের তারিখ:") {
            if let Some((_, val)) = clean.split_once(':') {
                meta.publish_date = val.trim().to_string();
            }
        }

        let left_label: String = row
            .iter()
            .filter(|s| s.x < 160.0)
            .map(|s| s.text.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let left_val: String = row
            .iter()
            .filter(|s| s.x >= 160.0 && s.x < 400.0)
            .map(|s| s.text.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let right_label: String = row
            .iter()
            .filter(|s| s.x >= 400.0 && s.x < 600.0)
            .map(|s| s.text.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let right_val: String = row
            .iter()
            .filter(|s| s.x >= 600.0)
            .map(|s| s.text.trim())
            .collect::<Vec<_>>()
            .join(" ");

        if left_label.contains("উপজেলা") && !left_val.is_empty() {
            meta.upazila = left_val;
        } else if (left_label.contains("ইউনিয়ন") || left_label.contains("ক্যান্টনমেন্ট"))
            && !left_val.is_empty()
        {
            meta.union_ward = left_val;
        } else if left_label.contains("ভোটার এলাকার নম্বর") && !left_val.is_empty() {
            meta.voter_area_code = left_val;
        } else if left_label.contains("ভোটার এলাকা") && !left_val.is_empty() {
            meta.voter_area = left_val;
        }

        if right_label.contains("সিটি কর্পোরেশন") && !right_val.is_empty() {
            meta.municipality = right_val;
        } else if right_label.contains("সর্বমোট ভোটার") && !right_val.is_empty() {
            meta.total_voters = right_val;
        } else if right_label.contains("মোট") && right_label.contains("ভোটার") && !right_val.is_empty() {
            meta.category_voters = right_val;
        }
    }
    meta
}

fn enrich_meta_from_page3(meta: &mut ProjectMeta, spans: &[TextSpan]) {
    let lines = spans_to_lines(spans.to_vec());
    for line in lines {
        if line.contains("ডাকঘর") {
            if let Some(pos) = line.find("ডাকঘর") {
                let after = &line[pos..];
                if let Some((_, val)) = after.split_once(':') {
                    let v = val.split("পোস্টকোড").next().unwrap_or("").trim();
                    if meta.post_office.is_empty() && !v.is_empty() {
                        meta.post_office = v.to_string();
                    }
                }
            }
        }
        if line.contains("পোস্টকোড") {
            if let Some(pos) = line.find("পোস্টকোড") {
                if let Some((_, val)) = line[pos..].split_once(':') {
                    if meta.post_code.is_empty() {
                        meta.post_code = val.trim().to_string();
                    }
                }
            }
        }
        if meta.union_ward.is_empty() && (line.contains("ইউনিয়ন") || line.contains("ইউনিয়ন")) {
            let key = if line.contains("ইউনিয়ন") { "ইউনিয়ন" } else { "ইউনিয়ন" };
            if let Some(pos) = line.find(key) {
                if let Some((_, val)) = line[pos..].split_once(':') {
                    let v = val.split("ডাকঘর").next().unwrap_or("").trim();
                    if !v.is_empty() {
                        meta.union_ward = v.to_string();
                    }
                }
            }
        }
        if meta.district.is_empty() && line.contains("জেলা:") {
            if let Some(pos) = line.find("জেলা:") {
                let after = &line[pos + "জেলা:".len()..];
                let val = after.split("উপজেলা").next().unwrap_or("").trim();
                if !val.is_empty() {
                    meta.district = val.to_string();
                }
            }
        }
    }
}

fn parse_cell_to_voter(lines: &[String], project_id: &str) -> Option<Voter> {
    if lines.is_empty() {
        return None;
    }

    let joined = lines.join("\n");
    let serial_re = Regex::new(r"^([০-৯0-9]+)\.\s*(.*)$").unwrap();

    let mut serial_no = String::new();
    let mut name = String::new();
    let mut voter_no = String::new();
    let mut father_name = String::new();
    let mut mother_name = String::new();
    let mut occupation = String::new();
    let mut dob = String::new();
    let mut address_parts: Vec<String> = Vec::new();
    let mut in_address = false;

    let status = if joined.contains("কর্তন") {
        VoterStatus::Deleted
    } else if joined.contains("মাইগ্রেট") {
        VoterStatus::Migrated
    } else {
        VoterStatus::Active
    };

    for (idx, line) in lines.iter().enumerate() {
        let l = line.trim();
        if idx == 0 {
            if let Some(caps) = serial_re.captures(l) {
                serial_no = caps[1].to_string();
                let rest = caps[2].trim();
                if let Some(n) = rest.strip_prefix("নাম:") {
                    name = n.trim().to_string();
                } else if let Some(n) = rest.strip_prefix("নাম :") {
                    name = n.trim().to_string();
                }
                continue;
            }
        }

        if l.starts_with("নাম:") || l.starts_with("নাম :") {
            name = l.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
            in_address = false;
        } else if l.starts_with("ভোটার নং:") {
            voter_no = l.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
            in_address = false;
        } else if l.starts_with("পিতা:") || l.starts_with("স্বামী:") {
            father_name = l.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
            in_address = false;
        } else if l.starts_with("মাতা:") {
            mother_name = l.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
            in_address = false;
        } else if l.starts_with("পেশা:") {
            in_address = false;
            let after = l.strip_prefix("পেশা:").unwrap_or("").trim();
            if let Some((occ_part, dob_part)) = after.split_once("জন্ম তারিখ:") {
                occupation = occ_part.trim().trim_end_matches(',').trim().to_string();
                dob = dob_part.trim().to_string();
            } else {
                occupation = after.to_string();
            }
        } else if l.starts_with("ঠিকানা:") {
            let addr = l.split_once(':').map(|x| x.1.trim()).unwrap_or("");
            if !addr.is_empty() {
                address_parts.push(addr.to_string());
            }
            in_address = true;
        } else if in_address && !l.contains("কর্তন করা") && !l.contains("মাইগ্রেট") {
            address_parts.push(l.to_string());
        }
    }

    if serial_no.is_empty() && name.is_empty() && status == VoterStatus::Active {
        return None;
    }

    if status == VoterStatus::Deleted && name.is_empty() {
        name = "কর্তন করা হয়েছে".to_string();
    } else if status == VoterStatus::Migrated && name.is_empty() {
        name = "মাইগ্রেট হয়েছে".to_string();
    }

    let serial_num = parse_bn_or_ascii_int(&serial_no);
    let is_selected = status == VoterStatus::Active;

    Some(Voter {
        id: Uuid::new_v4().to_string(),
        project_id: project_id.to_string(),
        serial_no,
        serial_num,
        name,
        voter_no,
        father_name,
        mother_name,
        occupation,
        dob,
        address: address_parts.join(" "),
        status,
        is_selected,
    })
}

pub fn parse_ec_pdf(path: &Path, project_id: &str) -> Result<(ProjectMeta, Vec<Voter>), String> {
    let doc = Document::load(path).map_err(|e| format!("Could not open PDF: {e}"))?;
    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err("PDF has no pages".into());
    }

    let mut page_nums: Vec<u32> = pages.keys().copied().collect();
    page_nums.sort();

    let mut meta = ProjectMeta::default();
    let mut voters = Vec::new();

    for pnum in page_nums {
        let page_id = pages[&pnum];
        let (spans, rects) = extract_page_elements(&doc, page_id)?;
        if spans.is_empty() {
            continue;
        }

        if pnum == 1 && rects.is_empty() {
            meta = parse_cover_meta(spans);
            continue;
        }

        if pnum == 3 || pnum == 4 {
            let header_spans: Vec<TextSpan> =
                spans.iter().filter(|s| s.y > 460.0).cloned().collect();
            enrich_meta_from_page3(&mut meta, &header_spans);
        }

        if rects.is_empty() {
            continue;
        }

        for rect in rects {
            let cell_spans: Vec<TextSpan> = spans
                .iter()
                .filter(|s| {
                    s.x >= rect.x1 - 2.0
                        && s.x <= rect.x2 + 2.0
                        && s.y >= rect.y1 - 2.0
                        && s.y <= rect.y2 + 2.0
                })
                .cloned()
                .collect();
            let lines = spans_to_lines(cell_spans);
            if let Some(voter) = parse_cell_to_voter(&lines, project_id) {
                voters.push(voter);
            }
        }
    }

    if voters.is_empty() {
        return Err("No voter records found in PDF. If this is a scanned image PDF, please export/convert to Excel or CSV first.".into());
    }

    if let (Some(first), Some(last)) = (voters.first(), voters.last()) {
        if meta.serial_range.is_empty() {
            meta.serial_range = format!("{}-{}", first.serial_no, last.serial_no);
        }
    }

    Ok((meta, voters))
}
