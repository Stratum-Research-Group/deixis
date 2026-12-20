use crate::{HEIGHT, PLOT_H, PLOT_W, PLOT_X0, PLOT_Y0, WIDTH};
use deixis_core::caption::caption_lines;
use deixis_core::colormap::{lut, map_value};
use deixis_core::error::{Error, ErrorCode, Result};
use deixis_core::hash::sha256_hex;
use deixis_core::scene::Scene;
use std::fmt::Write as _;
use std::path::Path;

fn pdf_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

/// Deterministic PDF 1.4 vector export (no external PDF crate required).
pub fn export_pdf(scene: &Scene, scene_dir: &Path, out_pdf: &Path) -> Result<String> {
    let mut stream = String::new();
    // Plot-area border
    let py0 = HEIGHT - PLOT_Y0 - PLOT_H;
    let _ = writeln!(
        stream,
        "0.75 0.75 0.75 RG 1 w {PLOT_X0} {py0} {PLOT_W} {PLOT_H} re S"
    );

    let mut x_axis_name = "x".to_string();
    let mut x_bounds = (0.0_f64, 1.0_f64);
    let mut y_bounds = (0.0_f64, 1.0_f64);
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
                let py = py0 as f64 + ty * (PLOT_H as f64);
                let (rgb, _, _) = map_value(y, (y_min, y_max), &vir)?;
                let _ = writeln!(
                    stream,
                    "{:.3} {:.3} {:.3} rg {:.2} {:.2} 4 4 re f",
                    rgb[0] as f64 / 255.0,
                    rgb[1] as f64 / 255.0,
                    rgb[2] as f64 / 255.0,
                    px - 2.0,
                    py - 2.0
                );
            }
        }
    }

    // Ticks and numeric labels in margin (matching PNG placement)
    let _ = writeln!(stream, "0.06 0.06 0.06 RG 1 w");
    for k in 0..=4 {
        let t = (k as f64) / 4.0;
        let tx_px = PLOT_X0 as f64 + t * ((PLOT_W - 1) as f64);
        let _ = writeln!(stream, "{tx_px:.2} {py0} m {tx_px:.2} {} l S", py0 - 6);
        let x_val = x_bounds.0 + t * (x_bounds.1 - x_bounds.0);
        let _ = writeln!(
            stream,
            "BT /F1 11 Tf 0.06 0.06 0.06 rg 1 0 0 1 {:.2} {} Tm ({:.2}) Tj ET",
            tx_px - 12.0,
            py0 - 22,
            x_val
        );

        let ty_px = py0 as f64 + t * ((PLOT_H - 1) as f64);
        let _ = writeln!(
            stream,
            "{PLOT_X0} {ty_px:.2} m {} {ty_px:.2} l S",
            PLOT_X0 - 6
        );
        let y_val = y_bounds.0 + t * (y_bounds.1 - y_bounds.0);
        let _ = writeln!(
            stream,
            "BT /F1 11 Tf 0.06 0.06 0.06 rg 1 0 0 1 16 {:.2} Tm ({:.2}) Tj ET",
            ty_px - 4.0,
            y_val
        );
    }

    // Legend bar (bottom-left inside plot area, matching PNG)
    let leg_x = PLOT_X0 + 16;
    let leg_y = py0 + 16;
    let vir = lut("viridis")?;
    for dx in 0..200 {
        let idx = ((dx as f64 / 199.0) * 255.0).round() as usize;
        let rgb = vir[idx];
        let _ = writeln!(
            stream,
            "{:.3} {:.3} {:.3} rg {} {leg_y} 1 14 re f",
            rgb[0] as f64 / 255.0,
            rgb[1] as f64 / 255.0,
            rgb[2] as f64 / 255.0,
            leg_x + dx
        );
    }
    let _ = writeln!(stream, "0.06 0.06 0.06 RG 1 w {leg_x} {leg_y} 200 14 re S");
    let _ = writeln!(
        stream,
        "BT /F1 11 Tf 0.06 0.06 0.06 rg 1 0 0 1 {leg_x} {} Tm (value viridis) Tj ET",
        leg_y + 18
    );

    let lines = caption_lines(scene, &[(&x_axis_name, "1")], 0, false);
    let tx = PLOT_X0 + 28;
    let _ = writeln!(stream, "BT /F1 13 Tf 0.06 0.06 0.06 rg");
    for (i, line) in lines.iter().enumerate() {
        let ty = HEIGHT - PLOT_Y0 - 32 - (i as u32) * 18;
        let _ = writeln!(stream, "1 0 0 1 {tx} {ty} Tm ({}) Tj", pdf_escape(line));
    }
    let _ = writeln!(stream, "ET");

    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    let objs = [
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
        "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string(),
        format!(
            "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {WIDTH} {HEIGHT}] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n"
        ),
        "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>\nendobj\n".to_string(),
        format!(
            "5 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
            stream.len(),
            stream
        ),
    ];
    for obj in &objs {
        offsets.push(pdf.len());
        pdf.push_str(obj);
    }
    let xref_off = pdf.len();
    let _ = writeln!(pdf, "xref\n0 {}", objs.len() + 1);
    let _ = writeln!(pdf, "0000000000 65535 f ");
    for off in offsets {
        let _ = writeln!(pdf, "{off:010} 00000 n ");
    }
    let _ = writeln!(
        pdf,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_off}\n%%EOF",
        objs.len() + 1
    );

    let pdf_hash = sha256_hex(pdf.as_bytes());
    std::fs::write(out_pdf, pdf.as_bytes())
        .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to write PDF: {e}")))?;
    Ok(pdf_hash)
}
