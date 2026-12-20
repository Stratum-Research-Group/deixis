use crate::{Command, Mode, Session};
use std::path::Path;

/// Compute the fixed 1600x1000 letterboxed plot rectangle inside `avail` (H5, 15.4).
pub fn letterboxed_plot_rect(avail: egui::Rect) -> egui::Rect {
    let scale = (avail.width() / 1600.0).min(avail.height() / 1000.0);
    let fig_w = 1600.0 * scale;
    let fig_h = 1000.0 * scale;
    let ox = avail.min.x + (avail.width() - fig_w) * 0.5;
    let oy = avail.min.y + (avail.height() - fig_h) * 0.5;
    egui::Rect::from_min_size(
        egui::pos2(ox + 80.0 * scale, oy + 80.0 * scale),
        egui::vec2(1440.0 * scale, 840.0 * scale),
    )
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
        .show(ui, |_ui| {});

    if let Some(cmd) = pending {
        let _ = sess.apply(cmd, out_dir);
    }
}
