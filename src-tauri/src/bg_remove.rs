use std::collections::VecDeque;
use std::io::Cursor;

use image::{ImageFormat, RgbaImage};

fn color_dist(a: [u8; 3], b: [u8; 3]) -> f32 {
    let dr = a[0] as f32 - b[0] as f32;
    let dg = a[1] as f32 - b[1] as f32;
    let db = a[2] as f32 - b[2] as f32;
    (dr * dr + dg * dg + db * db).sqrt()
}

fn sample_border_bg(img: &RgbaImage) -> [u8; 3] {
    let (w, h) = img.dimensions();
    let mut rs = Vec::new();
    let mut gs = Vec::new();
    let mut bs = Vec::new();

    let step_x = (w / 16).max(1);
    let step_y = (h / 16).max(1);

    for x in (0..w).step_by(step_x as usize) {
        for y in [0, h.saturating_sub(1)] {
            let p = img.get_pixel(x, y).0;
            if p[3] > 20 {
                rs.push(p[0]);
                gs.push(p[1]);
                bs.push(p[2]);
            }
        }
    }
    for y in (0..h).step_by(step_y as usize) {
        for x in [0, w.saturating_sub(1)] {
            let p = img.get_pixel(x, y).0;
            if p[3] > 20 {
                rs.push(p[0]);
                gs.push(p[1]);
                bs.push(p[2]);
            }
        }
    }

    if rs.is_empty() {
        return [255, 255, 255];
    }
    rs.sort_unstable();
    gs.sort_unstable();
    bs.sort_unstable();
    let mid = rs.len() / 2;
    [rs[mid], gs[mid], bs[mid]]
}

/// Fast offline edge-connected solid background remover with soft alpha feathering.
/// Works on both dark studio backgrounds and white/light symbol backgrounds.
pub fn remove_solid_background(
    input_bytes: &[u8],
    tolerance: u8,
    feather: u8,
) -> Result<Vec<u8>, String> {
    let dyn_img =
        image::load_from_memory(input_bytes).map_err(|e| format!("Failed to decode image: {e}"))?;
    let mut rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return Err("Empty image".into());
    }

    let bg = sample_border_bg(&rgba);
    let tol = tolerance as f32;
    let total = (w * h) as usize;
    let mut visited = vec![false; total];
    let mut is_bg = vec![false; total];
    let mut queue = VecDeque::new();

    let mut try_seed = |x: u32, y: u32| {
        let idx = (y * w + x) as usize;
        if visited[idx] {
            return;
        }
        let p = rgba.get_pixel(x, y).0;
        let d = color_dist([p[0], p[1], p[2]], bg);
        if p[3] == 0 || d <= tol * 1.15 {
            visited[idx] = true;
            is_bg[idx] = true;
            queue.push_back((x, y));
        }
    };

    for x in 0..w {
        try_seed(x, 0);
        try_seed(x, h - 1);
    }
    for y in 0..h {
        try_seed(0, y);
        try_seed(w - 1, y);
    }

    // BFS flood-fill from edges
    while let Some((cx, cy)) = queue.pop_front() {
        let cp = rgba.get_pixel(cx, cy).0;
        let neighbors = [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ];
        for (nx, ny) in neighbors {
            if nx >= w || ny >= h {
                continue;
            }
            let nidx = (ny * w + nx) as usize;
            if visited[nidx] {
                continue;
            }
            visited[nidx] = true;
            let np = rgba.get_pixel(nx, ny).0;
            let d_bg = color_dist([np[0], np[1], np[2]], bg);
            let d_local = color_dist([np[0], np[1], np[2]], [cp[0], cp[1], cp[2]]);
            if np[3] == 0 || d_bg <= tol || (d_bg <= tol * 1.45 && d_local <= tol * 0.45) {
                is_bg[nidx] = true;
                queue.push_back((nx, ny));
            }
        }
    }

    let feather_f = feather.max(1) as f32;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            if is_bg[idx] {
                rgba.get_pixel_mut(x, y).0[3] = 0;
            } else {
                // Check if adjacent to a removed background pixel for soft edge feathering
                let has_bg_neighbor = [
                    (x.wrapping_sub(1), y),
                    (x + 1, y),
                    (x, y.wrapping_sub(1)),
                    (x, y + 1),
                ]
                .iter()
                .any(|&(nx, ny)| nx < w && ny < h && is_bg[(ny * w + nx) as usize]);

                if has_bg_neighbor {
                    let p = rgba.get_pixel_mut(x, y);
                    let d = color_dist([p.0[0], p.0[1], p.0[2]], bg);
                    if d < tol + feather_f {
                        let ratio = ((d - tol * 0.85) / feather_f).clamp(0.0, 1.0);
                        p.0[3] = (p.0[3] as f32 * ratio) as u8;
                    }
                }
            }
        }
    }

    let mut out = Cursor::new(Vec::new());
    rgba.write_to(&mut out, ImageFormat::Png)
        .map_err(|e| format!("Failed to encode PNG: {e}"))?;
    Ok(out.into_inner())
}
