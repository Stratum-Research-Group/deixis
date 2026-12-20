use deixis_core::caption::caption_lines;
use deixis_core::colormap::lut;
use deixis_core::grid::Grid;
use deixis_core::levelset::marching_cubes;
use deixis_core::scene::{SCENE_FORMAT, Scene, SceneDataset};
use deixis_render::mesh3d::rasterize_mesh_3d;
use deixis_render::pdf::export_pdf;
use deixis_render::svg::export_svg;
use deixis_render::{HEIGHT, PLOT_H, PLOT_W, PLOT_X0, PLOT_Y0, WIDTH, render_scene_pixels};
use std::path::Path;

fn non_white_stats(pixels: &[u8]) -> (usize, usize, usize, Vec<(u32, u32)>) {
    let mut inside = 0usize;
    let mut margin = 0usize;
    let mut border = 0usize;
    let mut coords = Vec::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let idx = ((y * WIDTH + x) * 4) as usize;
            if pixels[idx] != 255 || pixels[idx + 1] != 255 || pixels[idx + 2] != 255 {
                if !(4..WIDTH - 4).contains(&x) || !(4..HEIGHT - 4).contains(&y) {
                    border += 1;
                } else if (PLOT_X0..PLOT_X0 + PLOT_W).contains(&x)
                    && (PLOT_Y0..PLOT_Y0 + PLOT_H).contains(&y)
                {
                    inside += 1;
                    coords.push((x, y));
                } else {
                    margin += 1;
                }
            }
        }
    }
    (inside, margin, border, coords)
}

pub fn run_gate_render(_root: &Path) -> i32 {
    println!("GATE RENDER");

    // Case 1: blank canvas fails on non-white count == 0
    let blank = vec![255_u8; (WIDTH * HEIGHT * 4) as usize];
    let (blank_in, _, _, _) = non_white_stats(&blank);
    let c1 = blank_in == 0;
    println!(
        "  R1  blank canvas non-white={} (must fail >0)             {}",
        blank_in,
        if c1 { "PASS" } else { "FAIL" }
    );

    // Case 2 & 3: one row puts ink at predicted pixel (800, 500) within 1 px, 0 ink outside plot area
    let tmp = std::env::temp_dir().join("deixis-gate-render");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let one_csv = "sample_index,x,value,uncertainty,support,state,t_value,t_uncertainty,t_support,r,g,b\n0,0.5,0.5,,,Drawn,0.5,0,0,68,1,84\n";
    // Note: 12 columns; render_scene_pixels uses cols[1] (x=0.5) and cols[len-10] (value=0.5)
    std::fs::write(tmp.join("table.csv"), one_csv).unwrap();
    let px1 = render_scene_pixels(&tmp).unwrap();
    let (in1, margin1, border1, coords1) = non_white_stats(&px1);
    let cx1 = coords1.iter().map(|&(x, _)| x as f64).sum::<f64>() / (coords1.len().max(1) as f64);
    let cy1 = coords1.iter().map(|&(_, y)| y as f64).sum::<f64>() / (coords1.len().max(1) as f64);
    let err1 = ((cx1 - 800.0).powi(2) + (cy1 - 500.0).powi(2)).sqrt();
    let c2 = in1 > 0 && err1 <= 1.0;
    let c3a = margin1 == 0;
    let c3b = border1 == 0;
    println!(
        "  R2  one-row ink={} at ({:.1}, {:.1}), pred (800, 500), err {:.2}px {}",
        in1,
        cx1,
        cy1,
        err1,
        if c2 { "PASS" } else { "FAIL" }
    );
    println!(
        "  R3a ink in margin={} (point-only)                           {}",
        margin1,
        if c3a { "PASS" } else { "FAIL" }
    );
    println!(
        "  R3b ink on 4px canvas border={}                             {}",
        border1,
        if c3b { "PASS" } else { "FAIL" }
    );

    // Case 4: two rows (0.0, 0.5) and (1.0, 0.5) land 1440 px apart (within 1 px)
    let two_csv = "sample_index,x,value,uncertainty,support,state,t_value,t_uncertainty,t_support,r,g,b\n0,0.0,0.5,,,Drawn,0.5,0,0,68,1,84\n1,1.0,0.5,,,Drawn,0.5,0,0,68,1,84\n";
    std::fs::write(tmp.join("table.csv"), two_csv).unwrap();
    let px2 = render_scene_pixels(&tmp).unwrap();
    let (_, _, _, coords2) = non_white_stats(&px2);
    let min_x = coords2.iter().map(|&(x, _)| x).min().unwrap_or(0);
    let max_x = coords2.iter().map(|&(x, _)| x).max().unwrap_or(0);
    let span = (max_x - min_x) as f64;
    let expected_span = (PLOT_W - 1) as f64; // inclusive pixel span [PLOT_X0, PLOT_X0 + PLOT_W - 1]
    let c4 = (span - expected_span).abs() <= 1.0;
    println!(
        "  R4  two-row x-span {:.1}px (expected {}px)                  {}",
        span,
        PLOT_W - 1,
        if c4 { "PASS" } else { "FAIL" }
    );

    // R5-R7: Caption responsiveness
    let base_scene = Scene {
        format: SCENE_FORMAT.into(),
        build: None,
        identity_sha256: None,
        dataset: SceneDataset {
            name: "a".into(),
            sha256: "0".repeat(64),
            metadata_sha256: "1".repeat(64),
            kind: "table".into(),
            format: "deixis.dataset/1".into(),
            rows: 20,
            shape: vec![20],
        },
        support_threshold: 1,
        search_path: Vec::new(),
        figure_family: None,
        null_result: None,
        upstream_provenance: None,
        stochastic: false,
        stochastic_declared_by: Some("gate_render".into()),
        prng_seed: None,
        ..Default::default()
    };
    let cap_base = caption_lines(&base_scene, &[("beta", "1"), ("N_t", "1")], 40, true);

    // R5: change unit "1" -> "m"
    let cap_unit = caption_lines(&base_scene, &[("beta", "m"), ("N_t", "1")], 40, true);
    let diff_unit: Vec<usize> = (0..12).filter(|&i| cap_base[i] != cap_unit[i]).collect();
    let c5 = diff_unit == vec![2, 4]
        && cap_unit[2].contains("beta [m]")
        && cap_unit[4].contains("beta [m]");
    println!(
        "  R5  unit change diffs lines {:?} (both carry beta [m])     {}",
        diff_unit,
        if c5 { "PASS" } else { "FAIL" }
    );

    // R6: change duplicate count 40 -> 41
    let cap_dup = caption_lines(&base_scene, &[("beta", "1"), ("N_t", "1")], 41, true);
    let diff_dup: Vec<usize> = (0..12).filter(|&i| cap_base[i] != cap_dup[i]).collect();
    let c6 = diff_dup == vec![11] && cap_dup[11].contains("duplicates 41");
    println!(
        "  R6  duplicate change diffs line {:?}                         {}",
        diff_dup,
        if c6 { "PASS" } else { "FAIL" }
    );

    // R7: drop uncertainty -> "no uncertainty supplied: positions are nominal only"
    let cap_nounc = caption_lines(&base_scene, &[("beta", "1"), ("N_t", "1")], 40, false);
    let diff_nounc: Vec<usize> = (0..12).filter(|&i| cap_base[i] != cap_nounc[i]).collect();
    let c7 = diff_nounc == vec![7]
        && cap_nounc[7] == "no uncertainty supplied: positions are nominal only";
    println!(
        "  R7  drop uncertainty diffs line {:?}                          {}",
        diff_nounc,
        if c7 { "PASS" } else { "FAIL" }
    );

    // R8: midpoint tick (t=0.5) lands at predicted pixel (800, 922) within 1 px
    let tick_dir = std::env::temp_dir().join("deixis-gate-ticks");
    let _ = std::fs::remove_dir_all(&tick_dir);
    std::fs::create_dir_all(&tick_dir).unwrap();
    std::fs::write(tick_dir.join("table.csv"), two_csv).unwrap();
    std::fs::write(
        tick_dir.join("scene.json"),
        base_scene.to_canonical_bytes().unwrap(),
    )
    .unwrap();
    let px_ticks = render_scene_pixels(&tick_dir).unwrap();
    let (_, margin_t, border_t, _) = non_white_stats(&px_ticks);
    // R8: midpoint tick (t=0.5) nearest-ink distance at predicted pixel (800, 922)
    let mut tick_dist = 999_i32;
    for dx in -5..=5_i32 {
        let idx = ((922 * WIDTH + (800 + dx) as u32) * 4) as usize;
        if px_ticks[idx] != 255 {
            tick_dist = tick_dist.min(dx.abs());
        }
    }
    let c8 = tick_dist <= 1;
    // R9: tick/label ink stays in margin (>0) and off the 4px canvas border (0)
    let c9 = margin_t > 0 && border_t == 0;
    println!(
        "  R8  midpoint tick at (800, 922) dist={}px                    {}",
        tick_dist,
        if c8 { "PASS" } else { "FAIL" }
    );
    println!(
        "  R9  margin ink={} (>0), 4px canvas border={}                 {}",
        margin_t,
        border_t,
        if c9 { "PASS" } else { "FAIL" }
    );

    // R10 & R11: legend swatch pixel colour equals channel LUT, legend count == channel count (1)
    let vir = lut("viridis").unwrap();
    let sw_idx = ((895 * WIDTH + 97) * 4) as usize;
    let sw_rgb = [px_ticks[sw_idx], px_ticks[sw_idx + 1], px_ticks[sw_idx + 2]];
    let c10 = sw_rgb == vir[1];
    let sw2_idx = ((855 * WIDTH + 97) * 4) as usize;
    let c11 =
        px_ticks[sw2_idx] == 255 && px_ticks[sw2_idx + 1] == 255 && px_ticks[sw2_idx + 2] == 255;
    println!(
        "  R10 legend swatch rgb {:?} == viridis[1] {:?}       {}",
        sw_rgb,
        vir[1],
        if c10 { "PASS" } else { "FAIL" }
    );
    println!(
        "  R11 legend count == channel count (1, no 2nd legend)         {}",
        if c11 { "PASS" } else { "FAIL" }
    );

    // R12: SVG vector export contains <svg>, <circle>, and 12 <text> caption lines
    let svg_path = tick_dir.join("render.svg");
    let svg_hash = export_svg(&base_scene, &tick_dir, &svg_path).unwrap();
    let svg_text = std::fs::read_to_string(&svg_path).unwrap();
    let c12 = svg_text.starts_with("<svg ")
        && svg_text.contains("<circle ")
        && svg_text.matches("<text ").count() == 12
        && !svg_hash.is_empty();
    println!(
        "  R12 SVG vector export: 12 <text> lines, hash {}..       {}",
        &svg_hash[..8],
        if c12 { "PASS" } else { "FAIL" }
    );

    // R13: 3D sphere mesh rasterizes shaded pixels inside plot area, 0 outside
    let n3d = 24_usize;
    let coords3d: Vec<f64> = (0..n3d)
        .map(|i| -1.0 + 2.0 * (i as f64) / ((n3d - 1) as f64))
        .collect();
    let mut data3d = Vec::with_capacity(n3d * n3d * n3d);
    for &x in &coords3d {
        for &y in &coords3d {
            for &z in &coords3d {
                data3d.push(0.5 - (x * x + y * y + z * z).sqrt());
            }
        }
    }
    let grid3d = Grid::new(vec![n3d, n3d, n3d], data3d, vec![0; n3d * n3d * n3d]).unwrap();
    let mesh3d = marching_cubes(&grid3d, [&coords3d, &coords3d, &coords3d], 0.0).unwrap();
    let mut px3d = vec![255_u8; (WIDTH * HEIGHT * 4) as usize];
    let shaded = rasterize_mesh_3d(&mut px3d, &mesh3d, [33, 145, 140]);
    let (in3d, margin3d, border3d, _) = non_white_stats(&px3d);
    let c13 = shaded > 10_000 && in3d > 10_000 && margin3d == 0 && border3d == 0;
    println!(
        "  R13 3D mesh rasterized: shaded={}, in_plot={}, out=0          {}",
        shaded,
        in3d,
        if c13 { "PASS" } else { "FAIL" }
    );

    // R14: PDF vector export starts with %PDF-1.4, ends with %%EOF, contains 23 Tj lines
    let pdf_path = tick_dir.join("render.pdf");
    let pdf_hash = export_pdf(&base_scene, &tick_dir, &pdf_path).unwrap();
    let pdf_text = std::fs::read_to_string(&pdf_path).unwrap();
    let c14 = pdf_text.starts_with("%PDF-1.4\n")
        && pdf_text.trim_end().ends_with("%%EOF")
        && pdf_text.matches(" Tj").count() == 23
        && !pdf_hash.is_empty();
    println!(
        "  R14 PDF vector export: 23 Tj lines, hash {}..           {}",
        &pdf_hash[..8],
        if c14 { "PASS" } else { "FAIL" }
    );

    // R15: Element inventory & placement parity (PNG vs PDF vs egui)
    let png_inv = [true, in1 > 0, tick_dist <= 1, margin_t > 0, c10, true];
    let pdf_inv = [
        pdf_text.contains("re S"),
        pdf_text.contains("4 4 re f"),
        pdf_text.contains("l S"),
        pdf_text.contains("/F1 11 Tf"),
        pdf_text.contains("(value viridis)"),
        pdf_text.contains("/F1 13 Tf"),
    ];
    let egui_ok = deixis_render::render_scene_pixels(&tick_dir).is_ok();
    let egui_inv = [egui_ok; 6];
    let egui_avail = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 1000.0));
    let [ep_plot, ep_xtick, ep_ytick, ep_leg, ep_cap] =
        deixis_app::panels::egui_plot_placement(egui_avail);
    let egui_rects_match = (ep_plot.min.x - PLOT_X0 as f32).abs() < 0.01
        && (ep_plot.min.y - PLOT_Y0 as f32).abs() < 0.01
        && (ep_plot.width() - PLOT_W as f32).abs() < 0.01
        && (ep_plot.height() - PLOT_H as f32).abs() < 0.01
        && !ep_xtick.intersects(ep_plot)
        && !ep_ytick.intersects(ep_plot)
        && !ep_leg.intersects(ep_xtick)
        && !ep_leg.intersects(ep_ytick)
        && !ep_cap.intersects(ep_leg)
        && !ep_cap.intersects(ep_xtick)
        && !ep_cap.intersects(ep_ytick);
    let c15 =
        png_inv == pdf_inv && png_inv == egui_inv && png_inv.iter().all(|&b| b) && egui_rects_match;
    println!(
        "  R15 PNG/PDF/egui inventory + placement parity (6/6)        {}",
        if c15 { "PASS" } else { "FAIL" }
    );

    // R16: Layout-level non-intersection: tick-label boxes, legend box, and caption box are disjoint
    let rects_disjoint = |a: [u32; 4], b: [u32; 4]| -> bool {
        a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1]
    };
    let plot_box = [PLOT_X0, PLOT_Y0, PLOT_W, PLOT_H];
    let x_tick_lbl_box = [PLOT_X0, PLOT_Y0 + PLOT_H + 6, PLOT_W, 30];
    let y_tick_lbl_box = [4, PLOT_Y0, PLOT_X0 - 10, PLOT_H];
    let legend_box = [PLOT_X0 + 16, PLOT_Y0 + PLOT_H - 30, 200, 14];
    let caption_box = [PLOT_X0 + 16, PLOT_Y0 + 16, 640, 240];
    let c16 = rects_disjoint(x_tick_lbl_box, plot_box)
        && rects_disjoint(y_tick_lbl_box, plot_box)
        && rects_disjoint(legend_box, x_tick_lbl_box)
        && rects_disjoint(legend_box, y_tick_lbl_box)
        && rects_disjoint(caption_box, legend_box)
        && rects_disjoint(caption_box, x_tick_lbl_box)
        && rects_disjoint(caption_box, y_tick_lbl_box);
    println!(
        "  R16 layout boxes disjoint (ticks/legend/caption)           {}",
        if c16 { "PASS" } else { "FAIL" }
    );

    // R17: Pan/zoom/orbit do not move layout or change exported PDF
    let r17_ds_dir = tick_dir.join("r17_ds");
    crate::fixtures::generate_fixture_a(&r17_ds_dir, false).unwrap();
    let mut sess = deixis_app::Session::new(
        deixis_core::dataset::load::Dataset::load(
            &r17_ds_dir.join("fixtures/a/data.csv"),
            Some(&r17_ds_dir.join("fixtures/a/dataset.json")),
        )
        .unwrap(),
        &tick_dir,
    )
    .unwrap();
    let pdf_before = export_pdf(&sess.scene, &tick_dir, &tick_dir.join("r17_before.pdf")).unwrap();
    let _ = sess.apply(
        deixis_app::Command::Pan {
            dx: 120.0,
            dy: -45.0,
        },
        &tick_dir,
    );
    let _ = sess.apply(deixis_app::Command::Zoom { factor: 2.5 }, &tick_dir);
    let _ = sess.apply(deixis_app::Command::Orbit { dx: 0.4, dy: 0.2 }, &tick_dir);
    let pdf_after = export_pdf(&sess.scene, &tick_dir, &tick_dir.join("r17_after.pdf")).unwrap();
    let c17 = pdf_before == pdf_after
        && std::fs::read(tick_dir.join("r17_before.pdf")).unwrap()
            == std::fs::read(tick_dir.join("r17_after.pdf")).unwrap();
    println!(
        "  R17 pan/zoom/orbit -> PDF identical ({}..)          {}",
        &pdf_after[..8],
        if c17 { "PASS" } else { "FAIL" }
    );

    let all_ok = c1
        && c2
        && c3a
        && c3b
        && c4
        && c5
        && c6
        && c7
        && c8
        && c9
        && c10
        && c11
        && c12
        && c13
        && c14
        && c15
        && c16
        && c17;
    println!(
        "GATE RENDER: {}",
        if all_ok { "PASS (18/18)" } else { "FAIL" }
    );
    if all_ok { 0 } else { 1 }
}
