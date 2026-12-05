use std::collections::HashMap;
use std::path::Path;

use calamine::{open_workbook_auto, Data, Reader};
use uuid::Uuid;

use crate::ec_bangla::parse_bn_or_ascii_int;
use crate::models::{ColumnMapping, SpreadsheetPreview, Voter, VoterStatus};

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if (f.fract()).abs() < 1e-9 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("{e:?}"),
    }
}

fn suggest_mapping(headers: &[String]) -> ColumnMapping {
    let find = |needles: &[&str]| -> Option<String> {
        headers
            .iter()
            .find(|h| {
                let low = h.to_lowercase();
                needles.iter().any(|n| low.contains(&n.to_lowercase()))
            })
            .cloned()
    };

    ColumnMapping {
        serial_no: find(&["ক্রমিক", "serial", "sl", "no."]),
        name: find(&["নাম", "voter name", "name"]),
        voter_no: find(&["ভোটার নং", "ভোটার নম্বর", "voter_no", "voter no", "nid"]),
        father_name: find(&["পিতা", "স্বামী", "father", "husband"]),
        mother_name: find(&["মাতা", "mother"]),
        occupation: find(&["পেশা", "occupation", "job"]),
        dob: find(&["জন্ম", "dob", "birth"]),
        address: find(&["ঠিকানা", "address", "গ্রাম", "বাড়ি"]),
        status: find(&["অবস্থা", "status"]),
    }
}

pub fn inspect_spreadsheet(
    path: &Path,
    sheet_name: Option<&str>,
) -> Result<SpreadsheetPreview, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "csv" {
        let mut rdr = csv::Reader::from_path(path).map_err(|e| format!("CSV open error: {e}"))?;
        let headers: Vec<String> = rdr
            .headers()
            .map_err(|e| format!("CSV header error: {e}"))?
            .iter()
            .map(|s| s.trim().to_string())
            .collect();
        let mut sample_rows = Vec::new();
        let mut total_rows = 0usize;
        for rec in rdr.records() {
            let r = rec.map_err(|e| format!("CSV row error: {e}"))?;
            total_rows += 1;
            if sample_rows.len() < 8 {
                sample_rows.push(r.iter().map(|s| s.trim().to_string()).collect());
            }
        }
        let suggested = suggest_mapping(&headers);
        return Ok(SpreadsheetPreview {
            sheets: vec!["CSV".into()],
            active_sheet: "CSV".into(),
            headers,
            sample_rows,
            total_rows,
            suggested_mapping: suggested,
        });
    }

    let mut wb = open_workbook_auto(path).map_err(|e| format!("Excel open error: {e}"))?;
    let sheets = wb.sheet_names().to_vec();
    if sheets.is_empty() {
        return Err("Workbook contains no sheets".into());
    }
    let active_sheet = sheet_name
        .filter(|s| sheets.iter().any(|x| x == *s))
        .map(|s| s.to_string())
        .unwrap_or_else(|| sheets[0].clone());

    let range = wb
        .worksheet_range(&active_sheet)
        .map_err(|e| format!("Sheet read error: {e}"))?;

    let mut rows_iter = range.rows();
    let headers: Vec<String> = rows_iter
        .next()
        .map(|r| r.iter().map(cell_to_string).collect())
        .unwrap_or_default();

    let mut sample_rows = Vec::new();
    let mut total_rows = 0usize;
    for r in rows_iter {
        if r.iter().all(|c| matches!(c, Data::Empty)) {
            continue;
        }
        total_rows += 1;
        if sample_rows.len() < 8 {
            sample_rows.push(r.iter().map(cell_to_string).collect());
        }
    }

    let suggested = suggest_mapping(&headers);
    Ok(SpreadsheetPreview {
        sheets,
        active_sheet,
        headers,
        sample_rows,
        total_rows,
        suggested_mapping: suggested,
    })
}

pub fn parse_spreadsheet(
    path: &Path,
    sheet_name: Option<&str>,
    mapping: &ColumnMapping,
    project_id: &str,
) -> Result<Vec<Voter>, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    let headers: Vec<String>;

    if ext == "csv" {
        let mut rdr = csv::Reader::from_path(path).map_err(|e| format!("CSV open error: {e}"))?;
        headers = rdr
            .headers()
            .map_err(|e| format!("CSV header error: {e}"))?
            .iter()
            .map(|s| s.trim().to_string())
            .collect();
        for rec in rdr.records() {
            let r = rec.map_err(|e| format!("CSV row error: {e}"))?;
            all_rows.push(r.iter().map(|s| s.trim().to_string()).collect());
        }
    } else {
        let mut wb = open_workbook_auto(path).map_err(|e| format!("Excel open error: {e}"))?;
        let sheets = wb.sheet_names().to_vec();
        let active_sheet = sheet_name
            .filter(|s| sheets.iter().any(|x| x == *s))
            .map(|s| s.to_string())
            .or_else(|| sheets.into_iter().next())
            .ok_or_else(|| "Workbook has no sheets".to_string())?;
        let range = wb
            .worksheet_range(&active_sheet)
            .map_err(|e| format!("Sheet read error: {e}"))?;
        let mut iter = range.rows();
        headers = iter
            .next()
            .map(|r| r.iter().map(cell_to_string).collect())
            .unwrap_or_default();
        for r in iter {
            if r.iter().all(|c| matches!(c, Data::Empty)) {
                continue;
            }
            all_rows.push(r.iter().map(cell_to_string).collect());
        }
    }

    let idx_map: HashMap<&str, usize> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| (h.as_str(), i))
        .collect();

    let get_col = |row: &[String], col: &Option<String>| -> String {
        col.as_deref()
            .and_then(|name| idx_map.get(name))
            .and_then(|&idx| row.get(idx))
            .cloned()
            .unwrap_or_default()
    };

    let mut voters = Vec::with_capacity(all_rows.len());
    for (idx, row) in all_rows.iter().enumerate() {
        let name = get_col(row, &mapping.name);
        let voter_no = get_col(row, &mapping.voter_no);
        if name.is_empty() && voter_no.is_empty() {
            continue;
        }
        let mut serial_no = get_col(row, &mapping.serial_no);
        if serial_no.is_empty() {
            serial_no = format!("{:03}", idx + 1);
        }
        let serial_num = {
            let n = parse_bn_or_ascii_int(&serial_no);
            if n > 0 {
                n
            } else {
                (idx + 1) as i64
            }
        };
        let status_raw = get_col(row, &mapping.status);
        let status = if status_raw.contains("কর্তন") || status_raw.eq_ignore_ascii_case("deleted") {
            VoterStatus::Deleted
        } else if status_raw.contains("মাইগ্রেট")
            || status_raw.eq_ignore_ascii_case("migrated")
        {
            VoterStatus::Migrated
        } else {
            VoterStatus::Active
        };

        voters.push(Voter {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_string(),
            serial_no,
            serial_num,
            name,
            voter_no,
            father_name: get_col(row, &mapping.father_name),
            mother_name: get_col(row, &mapping.mother_name),
            occupation: get_col(row, &mapping.occupation),
            dob: get_col(row, &mapping.dob),
            address: get_col(row, &mapping.address),
            is_selected: status == VoterStatus::Active,
            status,
        });
    }

    Ok(voters)
}
