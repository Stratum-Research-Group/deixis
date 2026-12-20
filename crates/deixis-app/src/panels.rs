use crate::{Command, Mode, Session};
use std::path::Path;

/// Compute the fixed 1600x1000 letterboxed figure rectangle inside `avail` (H5, 15.4).
pub fn letterboxed_figure_rect(avail: egui::Rect) -> egui::Rect {
    let scale = (avail.width() / 1600.0).min(avail.height() / 1000.0);
    let fig_w = 1600.0 * scale;
    let fig_h = 1000.0 * scale;
    let ox = avail.min.x + (avail.width() - fig_w) * 0.5;
    let oy = avail.min.y + (avail.height() - fig_h) * 0.5;
    egui::Rect::from_min_size(egui::pos2(ox, oy), egui::vec2(fig_w, fig_h))
}

/// Compute the fixed 1600x1000 letterboxed plot rectangle inside `avail` (H5, 15.4).
pub fn letterboxed_plot_rect(avail: egui::Rect) -> egui::Rect {
    let fig = letterboxed_figure_rect(avail);
    let scale = fig.width() / 1600.0;
    egui::Rect::from_min_size(
        egui::pos2(fig.min.x + 80.0 * scale, fig.min.y + 80.0 * scale),
        egui::vec2(1440.0 * scale, 840.0 * scale),
    )
}

/// Return `[plot_rect, x_tick_lbl_rect, y_tick_lbl_rect, legend_rect, caption_rect]`
/// in `avail` coordinates for R15 placement parity.
pub fn egui_plot_placement(avail: egui::Rect) -> [egui::Rect; 5] {
    let fig = letterboxed_figure_rect(avail);
    let scale = fig.width() / 1600.0;
    let rect = |x: f32, y: f32, w: f32, h: f32| {
        egui::Rect::from_min_size(
            egui::pos2(fig.min.x + x * scale, fig.min.y + y * scale),
            egui::vec2(w * scale, h * scale),
        )
    };
    [
        rect(80.0, 80.0, 1440.0, 840.0),
        rect(80.0, 926.0, 1440.0, 30.0),
        rect(4.0, 80.0, 70.0, 840.0),
        rect(96.0, 890.0, 200.0, 14.0),
        rect(96.0, 96.0, 640.0, 240.0),
    ]
}

/// Draw the egui left Panel (320 wide, 260..=420), bottom StatusPanel (24 high),
/// and empty CentralPanel reserving the plot-area rectangle (15.1, 15.2).
pub fn draw_ui(ui: &mut egui::Ui, sess: &mut Session, out_dir: &Path) {
    let mut pending: Option<Command> = None;

    egui::Panel::left("deixis_controls")
        .default_size(320.0)
        .size_range(260.0..=420.0)
        .show(ui, |ui| {
            ui.heading("Deixis Controls");
            ui.separator();

            for (idx, ax) in sess.dataset.axes.axes.iter().enumerate() {
                let held_val = sess
                    .holds
                    .iter()
                    .find(|(n, _)| n == &ax.name)
                    .map(|(_, v)| *v)
                    .unwrap_or(0.0);
                ui.label(format!("held fixed at {} {}", held_val, ax.unit));
                let mut val = held_val;
                if ui.add(egui::DragValue::new(&mut val).speed(0.1)).changed() {
                    pending = Some(Command::Hold {
                        axis: idx,
                        value: val,
                    });
                }
            }

            ui.separator();
            ui.label(format!("duplicates: {}", sess.dataset.duplicate_count));
            ui.horizontal(|ui| {
                if ui.button("Export").clicked() {
                    pending = Some(Command::Export {
                        out: out_dir.to_path_buf(),
                    });
                }
                if ui.button("Reset").clicked() {
                    pending = Some(Command::Reset);
                }
            });
        });

    egui::Panel::bottom("deixis_status")
        .exact_size(24.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let id_short = sess
                    .scene
                    .identity_sha256
                    .as_deref()
                    .map(|s| &s[..12.min(s.len())])
                    .unwrap_or("-");
                let mode_str = match sess.mode {
                    Mode::Figure => "Figure",
                };
                ui.label(format!(
                    "mode: {mode_str} | rows: {} | scene: {id_short}",
                    sess.scene.dataset.rows
                ));
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let avail = ui.available_rect_before_wrap();
            let fig_rect = letterboxed_figure_rect(avail);
            let _plot_rect = letterboxed_plot_rect(avail);
            if let Ok(rgba) = deixis_render::render_scene_pixels(out_dir) {
                let img = egui::ColorImage::from_rgba_unmultiplied([1600, 1000], &rgba);
                let tex = ui
                    .ctx()
                    .load_texture("deixis_figure", img, egui::TextureOptions::LINEAR);
                ui.painter().image(
                    tex.id(),
                    fig_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }
        });

    if let Some(cmd) = pending {
        let _ = sess.apply(cmd, out_dir);
    }
}
