use crate::{HEIGHT, PLOT_H, PLOT_W, PLOT_X0, PLOT_Y0, WIDTH};
use deixis_core::caption::caption_lines;
use deixis_core::colormap::{lut, map_value};
use deixis_core::error::{Error, ErrorCode, Result};
use deixis_core::hash::sha256_hex;
use deixis_core::scene::Scene;
use std::fmt::Write as _;
use std::path::Path;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn export_svg(scene: &Scene, scene_dir: &Path, out_svg: &Path) -> Result<String> {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{HEIGHT}\" viewBox=\"0 0 {WIDTH} {HEIGHT}\">\n"
    );
    let _ = writeln!(
        svg,
        "  <rect x=\"0\" y=\"0\" width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"#ffffff\"/>"
    );
    let _ = writeln!(
        svg,
        "  <rect x=\"{PLOT_X0}\" y=\"{PLOT_Y0}\" width=\"{PLOT_W}\" height=\"{PLOT_H}\" fill=\"none\" stroke=\"#bfbfbf\" stroke-width=\"1\"/>"
    );
    let id = scene.identity_sha256.as_deref().unwrap_or("none");
    let title_esc = scene
        .dataset
        .name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let _ = writeln!(
        svg,
        "  <metadata><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><rdf:Description><dc:title>{title_esc}</dc:title><dc:identifier>sha256:{id}</dc:identifier></rdf:Description></rdf:RDF></metadata>"
    );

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
            let vir = lut("viridis")?;
            for (x, y) in pts {
                let tx = (x - x_min) / (x_max - x_min);
                let ty = (y - y_min) / (y_max - y_min);
                let px = PLOT_X0 as f64 + tx * (PLOT_W as f64);
                let py = (PLOT_Y0 + PLOT_H) as f64 - ty * (PLOT_H as f64);
                let (rgb, _, _) = map_value(y, (y_min, y_max), &vir)?;
                let _ = writeln!(
                    svg,
                    "  <circle cx=\"{px:.2}\" cy=\"{py:.2}\" r=\"2\" fill=\"#{:02x}{:02x}{:02x}\"/>",
                    rgb[0], rgb[1], rgb[2]
                );
            }
        }
    }

    let lines = caption_lines(scene, &[(&x_axis_name, "1")], 0, false);
    let plate_x = PLOT_X0 + 16;
    let plate_y = PLOT_Y0 + 16;
    let plate_h = 24 + lines.len() * 18;
    let _ = writeln!(
        svg,
        "  <rect x=\"{plate_x}\" y=\"{plate_y}\" width=\"640\" height=\"{plate_h}\" fill=\"#fcfcfc\" fill-opacity=\"0.96\" stroke=\"#bfbfbf\" stroke-width=\"1\"/>"
    );
    for (i, line) in lines.iter().enumerate() {
        let ty = plate_y + 12 + (i as u32 + 1) * 18 - 4;
        let _ = writeln!(
            svg,
            "  <text x=\"{}\" y=\"{ty}\" font-family=\"monospace\" font-size=\"13\" fill=\"#101010\">{}</text>",
            plate_x + 12,
            xml_escape(line)
        );
    }
    svg.push_str("</svg>\n");

    let svg_hash = sha256_hex(svg.as_bytes());
    std::fs::write(out_svg, svg.as_bytes())
        .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to write SVG: {e}")))?;
    Ok(svg_hash)
}
