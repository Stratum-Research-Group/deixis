pub mod mesh3d;
pub mod pdf;
pub mod svg;

use deixis_core::caption::caption_lines;
use deixis_core::colormap::{lut, map_value};
use deixis_core::error::{Error, ErrorCode, Result};
use deixis_core::hash::sha256_hex;
use deixis_core::scene::Scene;
use fontdue::{Font, FontSettings};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub const WIDTH: u32 = 1600;
pub const HEIGHT: u32 = 1000;
pub const PLOT_X0: u32 = 80;
pub const PLOT_Y0: u32 = 80;
pub const PLOT_W: u32 = 1440;
pub const PLOT_H: u32 = 840;

const FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/SpaceGrotesk-Regular.ttf");

#[inline]
fn set_px(pixels: &mut [u8], x: i32, y: i32, rgb: [u8; 3]) {
    if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
        return;
    }
    let idx = ((y as u32 * WIDTH + x as u32) * 4) as usize;
    pixels[idx] = rgb[0];
    pixels[idx + 1] = rgb[1];
    pixels[idx + 2] = rgb[2];
    pixels[idx + 3] = 255;
}

#[inline]
fn blend_px(pixels: &mut [u8], x: i32, y: i32, rgb: [u8; 3], alpha: f64) {
    if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
        return;
    }
    let idx = ((y as u32 * WIDTH + x as u32) * 4) as usize;
    let inv = 1.0 - alpha;
    pixels[idx] = (rgb[0] as f64 * alpha + pixels[idx] as f64 * inv).round() as u8;
    pixels[idx + 1] = (rgb[1] as f64 * alpha + pixels[idx + 1] as f64 * inv).round() as u8;
    pixels[idx + 2] = (rgb[2] as f64 * alpha + pixels[idx + 2] as f64 * inv).round() as u8;
    pixels[idx + 3] = 255;
}

fn draw_rect_border(pixels: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, rgb: [u8; 3]) {
    for x in x0..(x0 + w) {
        set_px(pixels, x, y0, rgb);
        set_px(pixels, x, y0 + h - 1, rgb);
    }
    for y in y0..(y0 + h) {
        set_px(pixels, x0, y, rgb);
        set_px(pixels, x0 + w - 1, y, rgb);
    }
}

fn draw_disc(pixels: &mut [u8], cx: f64, cy: f64, radius: f64, rgb: [u8; 3]) {
    let r_ceil = radius.ceil() as i32;
    let ix = cx.round() as i32;
    let iy = cy.round() as i32;
    for dy in -r_ceil..=r_ceil {
        for dx in -r_ceil..=r_ceil {
            if ((dx * dx + dy * dy) as f64) <= radius * radius {
                let px = ix + dx;
                let py = iy + dy;
                if px >= PLOT_X0 as i32
                    && px < (PLOT_X0 + PLOT_W) as i32
                    && py >= PLOT_Y0 as i32
                    && py < (PLOT_Y0 + PLOT_H) as i32
                {
                    set_px(pixels, px, py, rgb);
                }
            }
        }
    }
}

fn draw_text(pixels: &mut [u8], font: &Font, text: &str, x: i32, baseline_y: i32, size_px: f32) {
    let mut cursor_x = x as f32;
    for ch in text.chars() {
        let (metrics, bitmap) = font.rasterize(ch, size_px);
        let gx = cursor_x.round() as i32 + metrics.xmin;
        let gy = baseline_y - metrics.height as i32 - metrics.ymin;
        for row in 0..metrics.height {
            for col in 0..metrics.width {
                let cov = bitmap[row * metrics.width + col];
                if cov > 0 {
                    blend_px(
                        pixels,
                        gx + col as i32,
                        gy + row as i32,
                        [0x10, 0x10, 0x10],
                        cov as f64 / 255.0,
                    );
                }
            }
        }
        cursor_x += metrics.advance_width;
    }
}

fn draw_ticks_and_labels(pixels: &mut [u8], x_range: (f64, f64), y_range: (f64, f64)) {
    let Ok(font) = Font::from_bytes(FONT_BYTES, FontSettings::default()) else {
        return;
    };
    let tick_rgb = [0x10, 0x10, 0x10];
    for k in 0..=4 {
        let t = (k as f64) / 4.0;
        // X-axis tick in bottom margin: y in [PLOT_Y0 + PLOT_H, PLOT_Y0 + PLOT_H + 6)
        let tx = (PLOT_X0 as f64 + t * ((PLOT_W - 1) as f64)).round() as i32;
        for dy in 0..6 {
            set_px(pixels, tx, (PLOT_Y0 + PLOT_H) as i32 + dy, tick_rgb);
        }
        let x_val = x_range.0 + t * (x_range.1 - x_range.0);
        let x_lbl = format!("{x_val:.2}");
        draw_text(
            pixels,
            &font,
            &x_lbl,
            tx - 12,
            (PLOT_Y0 + PLOT_H + 22) as i32,
            11.0,
        );

        // Y-axis tick in left margin: x in [PLOT_X0 - 6, PLOT_X0)
        let ty = ((PLOT_Y0 + PLOT_H - 1) as f64 - t * ((PLOT_H - 1) as f64)).round() as i32;
        for dx in 1..=6 {
            set_px(pixels, PLOT_X0 as i32 - dx, ty, tick_rgb);
        }
        let y_val = y_range.0 + t * (y_range.1 - y_range.0);
        let y_lbl = format!("{y_val:.2}");
        draw_text(pixels, &font, &y_lbl, 16, ty + 4, 11.0);
    }
}

fn draw_legends(pixels: &mut [u8], channels: &[(&str, &str)]) {
    let Ok(font) = Font::from_bytes(FONT_BYTES, FontSettings::default()) else {
        return;
    };
    let strip_w = 200_i32;
    let strip_h = 14_i32;
    let x0 = (PLOT_X0 + 16) as i32;
    let mut y_bot = (PLOT_Y0 + PLOT_H - 16) as i32;

    for &(ch_name, map_name) in channels {
        let Ok(table) = lut(map_name) else {
            continue;
        };
        let y0 = y_bot - strip_h;
        for dx in 0..strip_w {
            let idx = ((dx as f64 / (strip_w - 1) as f64) * 255.0).round() as usize;
            let rgb = table[idx];
            for dy in 0..strip_h {
                set_px(pixels, x0 + dx, y0 + dy, rgb);
            }
        }
        draw_rect_border(pixels, x0, y0, strip_w, strip_h, [0x10, 0x10, 0x10]);
        draw_text(
            pixels,
            &font,
            &format!("{ch_name} {map_name}"),
            x0,
            y0 - 4,
            11.0,
        );
        y_bot = y0 - 24;
    }
}

fn draw_caption_overlay(pixels: &mut [u8], lines: &[String]) {
    let Ok(font) = Font::from_bytes(FONT_BYTES, FontSettings::default()) else {
        return;
    };
    let plate_x = (PLOT_X0 + 16) as i32;
    let plate_y = (PLOT_Y0 + 16) as i32;
    let plate_w = 640_i32;
    let line_h = 18_i32;
    let pad = 12_i32;
    let plate_h = pad * 2 + (lines.len() as i32) * line_h;

    for y in plate_y..(plate_y + plate_h) {
        for x in plate_x..(plate_x + plate_w) {
            blend_px(pixels, x, y, [0xFC, 0xFC, 0xFC], 0.96);
        }
    }
    draw_rect_border(
        pixels,
        plate_x,
        plate_y,
        plate_w,
        plate_h,
        [0xBF, 0xBF, 0xBF],
    );

    let size_px = 13.0_f32;
    for (li, line) in lines.iter().enumerate() {
        let mut cursor_x = (plate_x + pad) as f32;
        let baseline_y = plate_y + pad + ((li as i32) + 1) * line_h - 4;
        for ch in line.chars() {
            let (metrics, bitmap) = font.rasterize(ch, size_px);
            let gx = cursor_x.round() as i32 + metrics.xmin;
            let gy = baseline_y - metrics.height as i32 - metrics.ymin;
            for row in 0..metrics.height {
                for col in 0..metrics.width {
                    let cov = bitmap[row * metrics.width + col];
                    if cov > 0 {
                        blend_px(
                            pixels,
                            gx + col as i32,
                            gy + row as i32,
                            [0x10, 0x10, 0x10],
                            cov as f64 / 255.0,
                        );
                    }
                }
            }
            cursor_x += metrics.advance_width;
        }
    }
}

/// Rasterize points from `table.csv` into the plot area and, when `scene.json` is present,
/// draw the plot-area frame and 12-line caption overlay.
pub fn render_scene_pixels(scene_dir: &Path) -> Result<Vec<u8>> {
    let mut pixels = vec![255_u8; (WIDTH * HEIGHT * 4) as usize];
    let mut x_bounds = (0.0_f64, 1.0_f64);
    let mut y_bounds = (0.0_f64, 1.0_f64);
    let mut x_axis_name = "x".to_string();
    let csv_path = scene_dir.join("table.csv");
    if csv_path.exists() {
        let text = std::fs::read_to_string(&csv_path)
            .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to read table.csv: {e}")))?;
        let mut lines_iter = text.lines();
        let header: Vec<&str> = lines_iter
            .next()
            .map(|h| h.split(',').collect())
            .unwrap_or_default();
        let rows: Vec<Vec<&str>> = lines_iter
            .map(|l| l.split(',').collect())
            .filter(|c: &Vec<&str>| c.len() >= 12)
            .collect();
        if !rows.is_empty() {
            let n_axes = rows[0].len() - 11;
            let mut x_col = 1_usize;
            for c in 1..=n_axes {
                let first: f64 = rows[0][c].parse().unwrap_or(0.0);
                if rows.iter().any(|r| {
                    let v: f64 = r[c].parse().unwrap_or(0.0);
                    (v - first).abs() > 1e-12
                }) {
                    x_col = c;
                    break;
                }
            }
            if let Some(name) = header.get(x_col) {
                x_axis_name = (*name).to_string();
            }
            let mut pts: Vec<(f64, f64)> = Vec::with_capacity(rows.len());
            for cols in &rows {
                let x: f64 = cols[x_col].parse().unwrap_or(0.0);
                let y: f64 = cols[cols.len() - 10].parse().unwrap_or(0.0);
                pts.push((x, y));
            }
            let mut x_min = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
            let mut x_max = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
            let mut y_min = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
            let mut y_max = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
            if (x_max - x_min).abs() < 1e-12 {
                x_min -= 0.5;
                x_max += 0.5;
            }
            if (y_max - y_min).abs() < 1e-12 {
                y_min -= 0.5;
                y_max += 0.5;
            }
            x_bounds = (x_min, x_max);
            y_bounds = (y_min, y_max);
            let vir = lut("viridis")?;
            for (x, y) in pts {
                let tx = (x - x_min) / (x_max - x_min);
                let ty = (y - y_min) / (y_max - y_min);
                let px = PLOT_X0 as f64 + tx * (PLOT_W as f64);
                let py = (PLOT_Y0 + PLOT_H) as f64 - ty * (PLOT_H as f64);
                let (rgb, _, _) = map_value(y, y_bounds, &vir)?;
                draw_disc(&mut pixels, px, py, 2.0, rgb);
            }
        }
    }

    let scene_path = scene_dir.join("scene.json");
    if scene_path.exists()
        && let Ok(bytes) = std::fs::read(&scene_path)
        && let Ok(scene) = Scene::from_bytes(&bytes)
    {
        draw_rect_border(
            &mut pixels,
            PLOT_X0 as i32,
            PLOT_Y0 as i32,
            PLOT_W as i32,
            PLOT_H as i32,
            [0xBF, 0xBF, 0xBF],
        );
        draw_ticks_and_labels(&mut pixels, x_bounds, y_bounds);
        draw_legends(&mut pixels, &[("value", "viridis")]);
        let lines = caption_lines(&scene, &[(&x_axis_name, "1")], 0, false);
        draw_caption_overlay(&mut pixels, &lines);
    }

    Ok(pixels)
}

pub fn export_png(scene: &Scene, out_png: &Path) -> Result<String> {
    let scene_dir = out_png.parent().unwrap_or_else(|| Path::new("."));
    let pixels = render_scene_pixels(scene_dir)?;
    let render_hash = sha256_hex(&pixels);

    let file = File::create(out_png).map_err(|e| {
        Error::new(ErrorCode::EIo, format!("failed to create PNG: {e}"))
            .with_field("path", out_png.display().to_string())
    })?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_filter(png::Filter::NoFilter);

    let scene_hash = scene.identity_sha256.as_deref().unwrap_or("");
    encoder
        .add_text_chunk("deixis.scene".to_string(), scene_hash.to_string())
        .map_err(|e| Error::new(ErrorCode::ERenderFailed, format!("tEXt error: {e}")))?;
    encoder
        .add_text_chunk("deixis.dataset".to_string(), scene.dataset.sha256.clone())
        .map_err(|e| Error::new(ErrorCode::ERenderFailed, format!("tEXt error: {e}")))?;
    encoder
        .add_text_chunk("deixis.render".to_string(), render_hash.clone())
        .map_err(|e| Error::new(ErrorCode::ERenderFailed, format!("tEXt error: {e}")))?;

    let mut writer = encoder
        .write_header()
        .map_err(|e| Error::new(ErrorCode::ERenderFailed, format!("PNG header error: {e}")))?;
    writer
        .write_image_data(&pixels)
        .map_err(|e| Error::new(ErrorCode::ERenderFailed, format!("PNG data error: {e}")))?;
    Ok(render_hash)
}
