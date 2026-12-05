use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Instant;

use serde::Serialize;

use crate::models::{Asset, ExportResult, Project, Template, Voter};

#[derive(Serialize)]
struct TypstJobData<'a> {
    template: &'a Template,
    project: &'a Project,
    voters: &'a [Voter],
    asset_paths: HashMap<String, String>,
}

const TYPST_RENDERER_TEMPLATE: &str = r##"
#let job = json("job.json")
#let tpl = job.template
#let pc = tpl.page_config
#let proj = job.project
#let meta = proj.meta
#let voters = job.voters
#let asset_paths = job.asset_paths

#let parse-color(hex, fallback: rgb("#000000")) = {
  if hex == none or hex == "" { return fallback }
  rgb(hex)
}

#let resolve-tokens(raw, v) = {
  if raw == none { return "" }
  let s = raw
  s = s.replace("{{serial}}", v.serial_no)
  s = s.replace("{{name}}", v.name)
  s = s.replace("{{voter_no}}", v.voter_no)
  s = s.replace("{{father_name}}", v.father_name)
  s = s.replace("{{mother_name}}", v.mother_name)
  s = s.replace("{{occupation}}", v.occupation)
  s = s.replace("{{dob}}", v.dob)
  s = s.replace("{{address}}", v.address)
  s = s.replace("{{district}}", meta.district)
  s = s.replace("{{upazila}}", meta.upazila)
  s = s.replace("{{ward}}", meta.union_ward)
  s = s.replace("{{voter_area}}", meta.voter_area)
  s = s.replace("{{voter_area_code}}", meta.voter_area_code)
  s = s.replace("{{center_name}}", meta.center_name)
  s = s.replace("{{serial_range}}", meta.serial_range)
  s = s.replace("{{publish_date}}", meta.publish_date)
  s
}

#set page(
  width: pc.page_width_mm * 1mm,
  height: pc.page_height_mm * 1mm,
  margin: 0mm,
)
#set text(font: "Noto Sans Bengali", lang: "bn")

#let cols = calc.max(1, pc.columns)
#let rows = calc.max(1, pc.rows)
#let per_page = cols * rows
#let avail_w = pc.page_width_mm - pc.margin_left_mm - pc.margin_right_mm - (cols - 1) * pc.gap_x_mm
#let avail_h = pc.page_height_mm - pc.margin_top_mm - pc.margin_bottom_mm - (rows - 1) * pc.gap_y_mm
#let slip_w = avail_w / cols
#let slip_h = avail_h / rows

#let render-crop-marks(sx, sy, sw, sh) = {
  let len = 3.5mm
  let off = 1.0mm
  let st = 0.25pt + rgb("#475569")
  // Top-left
  place(top + left, dx: sx - off - len, dy: sy, line(length: len, stroke: st))
  place(top + left, dx: sx, dy: sy - off - len, line(angle: 90deg, length: len, stroke: st))
  // Top-right
  place(top + left, dx: sx + sw + off, dy: sy, line(length: len, stroke: st))
  place(top + left, dx: sx + sw, dy: sy - off - len, line(angle: 90deg, length: len, stroke: st))
  // Bottom-left
  place(top + left, dx: sx - off - len, dy: sy + sh, line(length: len, stroke: st))
  place(top + left, dx: sx, dy: sy + sh + off, line(angle: 90deg, length: len, stroke: st))
  // Bottom-right
  place(top + left, dx: sx + sw + off, dy: sy + sh, line(length: len, stroke: st))
  place(top + left, dx: sx + sw, dy: sy + sh + off, line(angle: 90deg, length: len, stroke: st))
}

#let render-element(el, v) = {
  if not el.visible { return }
  let x = el.x_mm * 1mm
  let y = el.y_mm * 1mm
  let w = el.width_mm * 1mm
  let h = el.height_mm * 1mm

  let has_fill = el.fill != none and el.fill != ""
  let has_stroke = el.stroke != none and el.stroke != ""
  let stroke_w = if el.stroke_width_mm != none { el.stroke_width_mm * 1mm } else { 0.3mm }
  let stroke_val = if has_stroke {
    if el.dashed == true { (paint: parse-color(el.stroke), thickness: stroke_w, dash: "dashed") }
    else { (paint: parse-color(el.stroke), thickness: stroke_w) }
  } else { none }
  let radius = if el.corner_radius_mm != none { el.corner_radius_mm * 1mm } else { 0mm }
  let pad_val = if el.padding_mm != none { el.padding_mm * 1mm } else { 0mm }

  let body = if el.kind == "rect" {
    box(
      width: w,
      height: h,
      fill: if has_fill { parse-color(el.fill) } else { none },
      stroke: stroke_val,
      radius: radius,
      inset: pad_val,
      if el.text != none and el.text != "" {
        let fsize = if el.font_size_pt != none { el.font_size_pt * 1pt } else { 8pt }
        let ffamily = if el.font_family != none { el.font_family } else { "Noto Sans Bengali" }
        let fweight = if el.font_weight == "bold" { "bold" } else { "regular" }
        let tcolor = parse-color(el.color, fallback: rgb("#111827"))
        align(center + horizon, text(font: ffamily, size: fsize, weight: fweight, fill: tcolor)[#resolve-tokens(el.text, v)])
      }
    )
  } else if el.kind == "line" {
    let st = if has_stroke { stroke_val } else { (paint: rgb("#111827"), thickness: stroke_w) }
    line(length: w, stroke: st)
  } else if el.kind == "cut_line" {
    let st = if has_stroke {
      (paint: parse-color(el.stroke), thickness: stroke_w, dash: "dashed")
    } else {
      (paint: rgb("#111827"), thickness: 0.3mm, dash: "dashed")
    }
    box(width: w, height: h, {
      place(left + horizon, dx: 4.5mm, line(length: calc.max(1mm, w - 4.5mm), stroke: st))
      place(left + horizon, text(size: 10pt, fill: parse-color(el.color, fallback: rgb("#111827")))[✂])
    })
  } else if el.kind == "image" {
    let aid = el.asset_id
    let bw_aid = if aid != none { aid + "__bw" } else { none }
    let use_bw = el.at("grayscale", default: false) == true
    let rel_path = if use_bw and bw_aid != none and bw_aid in asset_paths {
      asset_paths.at(bw_aid)
    } else if aid != none and aid in asset_paths {
      asset_paths.at(aid)
    } else {
      none
    }
    let img_inset = if has_stroke and el.image_fit == "contain" { 1.0mm } else { 0mm }
    box(
      width: w,
      height: h,
      clip: true,
      fill: if has_fill { parse-color(el.fill) } else if has_stroke { rgb("#ffffff") } else { none },
      radius: radius,
      stroke: stroke_val,
      inset: img_inset,
      if rel_path != none {
        let fit_mode = if el.image_fit == "contain" { "contain" } else if el.image_fit == "stretch" { "stretch" } else { "cover" }
        image(rel_path, width: 100%, height: 100%, fit: fit_mode)
      }
    )
  } else {
    // text or dynamic_text
    let content_str = resolve-tokens(el.text, v)
    let ffamily = if el.font_family != none and el.font_family != "" { el.font_family } else { "Noto Sans Bengali" }
    let fsize = if el.font_size_pt != none { el.font_size_pt * 1pt } else { 8.5pt }
    let fweight = if el.font_weight == "bold" { "bold" } else { "regular" }
    let fstyle = if el.font_style == "italic" { "italic" } else { "normal" }
    let tcolor = parse-color(el.color, fallback: rgb("#111827"))
    let lh = if el.line_height != none { (el.line_height - 1.0) * fsize + 0.3em } else { 0.45em }
    let halign = if el.text_align == "center" { center } else if el.text_align == "right" { right } else { left }
    box(
      width: w,
      height: h,
      clip: true,
      fill: if has_fill { parse-color(el.fill) } else { none },
      stroke: stroke_val,
      radius: radius,
      inset: pad_val,
      {
        set par(leading: lh)
        set text(font: ffamily, size: fsize, weight: fweight, style: fstyle, fill: tcolor)
        if has_fill and el.text_align == "center" {
          align(halign + horizon, content_str)
        } else {
          align(halign, content_str)
        }
      }
    )
  }

  if el.rotation != 0.0 {
    place(top + left, dx: x, dy: y, rotate(el.rotation * 1deg, origin: top + left, body))
  } else {
    place(top + left, dx: x, dy: y, body)
  }
}

#let total_pages = calc.ceil(voters.len() / per_page)
#for p in range(total_pages) {
  if p > 0 { pagebreak() }
  for slot in range(per_page) {
    let idx = p * per_page + slot
    if idx < voters.len() {
      let v = voters.at(idx)
      let c = calc.rem(slot, cols)
      let r = calc.quo(slot, cols)
      let sx = (pc.margin_left_mm + c * (slip_w + pc.gap_x_mm)) * 1mm
      let sy = (pc.margin_top_mm + r * (slip_h + pc.gap_y_mm)) * 1mm
      if pc.show_crop_marks {
        render-crop-marks(sx, sy, slip_w * 1mm, slip_h * 1mm)
      }
      place(top + left, dx: sx, dy: sy,
        box(width: slip_w * 1mm, height: slip_h * 1mm, clip: true, {
          for el in tpl.elements {
            render-element(el, v)
          }
        })
      )
    }
  }
}
"##;

static BUNDLED_TYPST: OnceLock<PathBuf> = OnceLock::new();

/// Records the typst binary shipped inside the app's resources (set once at startup).
pub fn set_bundled_typst(path: PathBuf) {
    let _ = BUNDLED_TYPST.set(path);
}

pub fn find_typst_binary() -> PathBuf {
    if let Some(p) = BUNDLED_TYPST.get() {
        if p.exists() {
            return p.clone();
        }
    }
    for candidate in [
        "/opt/homebrew/bin/typst",
        "/usr/local/bin/typst",
        "typst",
    ] {
        let p = PathBuf::from(candidate);
        if p.is_absolute() && p.exists() {
            return p;
        }
    }
    PathBuf::from("typst")
}

pub fn export_slips(
    template: &Template,
    project: &Project,
    voters: &[Voter],
    assets: &[Asset],
    font_dirs: &[PathBuf],
    output_path: &Path,
    format: &str,
    chunk_pages: Option<usize>,
    work_root: &Path,
) -> Result<ExportResult, String> {
    if voters.is_empty() {
        return Err("No voters selected for export".into());
    }

    let started = Instant::now();
    std::fs::create_dir_all(work_root).map_err(|e| e.to_string())?;
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let job_dir = work_root.join(format!("job-{}", uuid::Uuid::new_v4()));
    let assets_dir = job_dir.join("assets");
    std::fs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;

    // Copy referenced image assets into job_dir/assets/ so Typst can read them cleanly relative to job.typ
    let needs_bw: std::collections::HashSet<String> = template
        .elements
        .iter()
        .filter(|el| el.kind == "image" && el.grayscale.unwrap_or(false))
        .filter_map(|el| el.asset_id.clone())
        .collect();

    let mut asset_paths = HashMap::new();
    for a in assets {
        if a.kind == "image" {
            let src = Path::new(&a.file_path);
            if src.exists() {
                let ext = src.extension().and_then(|s| s.to_str()).unwrap_or("png");
                let rel = format!("assets/{}.{}", a.id, ext);
                let dst = job_dir.join(&rel);
                if std::fs::copy(src, &dst).is_ok() {
                    asset_paths.insert(a.id.clone(), rel);
                }
                if needs_bw.contains(&a.id) {
                    if let Ok(dyn_img) = image::open(src) {
                        let bw_img = dyn_img.grayscale();
                        let bw_rel = format!("assets/{}_bw.png", a.id);
                        let bw_dst = job_dir.join(&bw_rel);
                        if bw_img.save_with_format(&bw_dst, image::ImageFormat::Png).is_ok() {
                            asset_paths.insert(format!("{}__bw", a.id), bw_rel);
                        }
                    }
                }
            }
        }
    }

    let typ_file = job_dir.join("render.typ");
    std::fs::write(&typ_file, TYPST_RENDERER_TEMPLATE).map_err(|e| e.to_string())?;

    let per_page = (template.page_config.columns.max(1) * template.page_config.rows.max(1)) as usize;
    let total_pages = voters.len().div_ceil(per_page);

    let chunk_size_voters = chunk_pages
        .filter(|&p| p > 0 && format == "pdf")
        .map(|p| p * per_page)
        .unwrap_or(voters.len());

    let typst_bin = find_typst_binary();
    let mut output_paths = Vec::new();

    for (chunk_idx, voter_chunk) in voters.chunks(chunk_size_voters).enumerate() {
        let job_json = job_dir.join("job.json");
        let payload = TypstJobData {
            template,
            project,
            voters: voter_chunk,
            asset_paths: asset_paths.clone(),
        };
        let json_str = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        std::fs::write(&job_json, json_str).map_err(|e| e.to_string())?;

        let target_out = if voters.len() > chunk_size_voters {
            let stem = output_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("voterslips");
            let ext = output_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("pdf");
            output_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(format!("{}_part{}.{}", stem, chunk_idx + 1, ext))
        } else {
            output_path.to_path_buf()
        };

        let mut cmd = Command::new(&typst_bin);
        cmd.arg("compile");
        for fd in font_dirs {
            if fd.exists() {
                cmd.arg("--font-path").arg(fd);
            }
        }
        if format == "png" {
            cmd.arg("--format").arg("png").arg("--ppi").arg("200");
        }
        cmd.arg(&typ_file).arg(&target_out);

        let out = cmd.output().map_err(|e| {
            format!(
                "Failed to execute Typst ({}): {e}. Ensure Typst is installed.",
                typst_bin.display()
            )
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!("Typst compile failed: {stderr}"));
        }
        output_paths.push(target_out.to_string_lossy().to_string());
    }

    let _ = std::fs::remove_dir_all(&job_dir);

    Ok(ExportResult {
        output_paths,
        voter_count: voters.len(),
        page_count: total_pages,
        elapsed_ms: started.elapsed().as_millis(),
    })
}
