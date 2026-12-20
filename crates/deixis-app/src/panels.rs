use crate::{
    CameraState, ColorScale, Command, CoordTransform, CvdPreview, ExportFormat, JournalPreset,
    Mode, Session, UiTheme, ViewTab,
};
use deixis_core::project::Operator;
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
    match sess.ui_theme {
        UiTheme::Dark => ui.ctx().set_visuals(egui::Visuals::dark()),
        UiTheme::Light => ui.ctx().set_visuals(egui::Visuals::light()),
        UiTheme::HighContrast => {
            let mut v = egui::Visuals::dark();
            v.override_text_color = Some(egui::Color32::WHITE);
            ui.ctx().set_visuals(v);
        }
    }
    let mut pending: Option<Command> = None;

    egui::Panel::top("deixis_menu").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Export Figure (E)").clicked() {
                    pending = Some(Command::Export {
                        out: out_dir.to_path_buf(),
                    });
                    ui.close();
                }
                if ui.button("Reset (R)").clicked() {
                    pending = Some(Command::Reset);
                    ui.close();
                }
            });
            ui.menu_button("View", |ui| {
                if ui.button("Figure").clicked() {
                    sess.view_tab = ViewTab::Figure;
                    ui.close();
                }
                if ui.button("scene.json Inspector").clicked() {
                    sess.view_tab = ViewTab::Inspector;
                    ui.close();
                }
                if ui.button("Provenance & Gates").clicked() {
                    sess.gate_modal_open = true;
                    ui.close();
                }
                if ui.button("Command Palette (Ctrl+K)").clicked() {
                    sess.palette_open = true;
                    ui.close();
                }
                if ui.button("Settings...").clicked() {
                    sess.settings_open = true;
                    ui.close();
                }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("About Deixis").clicked() {
                    sess.about_open = true;
                    ui.close();
                }
            });
        });
    });

    if sess.about_open {
        egui::Window::new("About Deixis")
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.heading(format!("Deixis v{}", env!("CARGO_PKG_VERSION")));
                ui.label("Deterministic measurement-field & level-set provenance viewer.");
                ui.label(
                    "Every figure carries its dataset SHA-256, scene SHA-256, and operation chain.",
                );
                ui.separator();
                if ui.button("Close").clicked() {
                    sess.about_open = false;
                }
            });
    }

    if sess.settings_open {
        egui::Window::new("Settings")
            .default_width(380.0)
            .show(ui.ctx(), |ui| {
                egui::ScrollArea::vertical()
                    .max_height(480.0)
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new("Display & Color Range")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("vmin:");
                                    ui.add(egui::DragValue::new(&mut sess.vmin).speed(0.05));
                                    ui.label("vmax:");
                                    ui.add(egui::DragValue::new(&mut sess.vmax).speed(0.05));
                                });
                                ui.checkbox(&mut sess.grayscale_preview, "Grayscale print preview");
                                ui.checkbox(&mut sess.wireframe_3d, "3D wireframe overlay");
                                ui.checkbox(&mut sess.show_gizmo_3d, "3D bounding-box gizmo");
                                ui.checkbox(
                                    &mut sess.show_uncertainty_band,
                                    "Uncertainty band overlay",
                                );
                                ui.checkbox(&mut sess.oit_shells, "OIT shell transparency");
                                ui.checkbox(&mut sess.bivariate_mix, "Bivariate 2-channel mix");
                                ui.checkbox(
                                    &mut sess.stipple_uncertainty,
                                    "Stipple high uncertainty",
                                );
                                ui.checkbox(&mut sess.vsup_enabled, "VSUP uncertainty palette");
                                ui.checkbox(&mut sess.split_axis, "Split-axis (index + unit)");
                                ui.checkbox(&mut sess.split_compare, "Split-view comparison");
                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        &mut sess.color_scale,
                                        ColorScale::Linear,
                                        "Lin",
                                    );
                                    ui.selectable_value(
                                        &mut sess.color_scale,
                                        ColorScale::Log,
                                        "Log",
                                    );
                                    ui.selectable_value(
                                        &mut sess.color_scale,
                                        ColorScale::Symlog,
                                        "Symlog",
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        &mut sess.cvd_preview,
                                        CvdPreview::None,
                                        "Normal",
                                    );
                                    ui.selectable_value(
                                        &mut sess.cvd_preview,
                                        CvdPreview::Deuteranopia,
                                        "Deut",
                                    );
                                    ui.selectable_value(
                                        &mut sess.cvd_preview,
                                        CvdPreview::Protanopia,
                                        "Prot",
                                    );
                                    ui.selectable_value(
                                        &mut sess.cvd_preview,
                                        CvdPreview::Tritanopia,
                                        "Trit",
                                    );
                                });
                            });

                        egui::CollapsingHeader::new("Data & Performance")
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.checkbox(&mut sess.auto_reload, "Live file-watch reload");
                                ui.checkbox(
                                    &mut sess.flag_missing_only,
                                    "Flag-only missing values",
                                );
                                ui.checkbox(&mut sess.mask_outliers, "Mask IQR/Z-score outliers");
                                ui.checkbox(&mut sess.review_mode_lan, "LAN read-only review mode");
                                ui.checkbox(&mut sess.show_histogram, "Show histogram / quantiles");
                                ui.checkbox(&mut sess.streaming_csv, "Streaming out-of-core CSV");
                                ui.checkbox(&mut sess.use_mmap, "Memory-mapped (mmap) arrays");
                                ui.checkbox(
                                    &mut sess.parallel_raster,
                                    "Parallel tile rasterization",
                                );
                                ui.checkbox(
                                    &mut sess.incremental_levelset,
                                    "Incremental level-set updates",
                                );
                                ui.horizontal(|ui| {
                                    ui.label("Unit scale:");
                                    ui.add(egui::DragValue::new(&mut sess.unit_scale).speed(0.05));
                                });
                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        &mut sess.coord_transform,
                                        CoordTransform::Identity,
                                        "Id",
                                    );
                                    ui.selectable_value(
                                        &mut sess.coord_transform,
                                        CoordTransform::Log10,
                                        "Log10",
                                    );
                                    ui.selectable_value(
                                        &mut sess.coord_transform,
                                        CoordTransform::Polar,
                                        "Polar",
                                    );
                                });
                            });

                        egui::CollapsingHeader::new("Export & Theme")
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.checkbox(&mut sess.pdfa_compliant, "PDF/A-1b archival export");
                                ui.checkbox(
                                    &mut sess.embed_png_metadata,
                                    "Embed scene.json in PNG",
                                );
                                ui.horizontal(|ui| {
                                    ui.label("DPI:");
                                    ui.selectable_value(&mut sess.export_dpi, 150, "150");
                                    ui.selectable_value(&mut sess.export_dpi, 300, "300");
                                    ui.selectable_value(&mut sess.export_dpi, 600, "600");
                                });
                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        &mut sess.journal_preset,
                                        JournalPreset::Custom,
                                        "Custom",
                                    );
                                    ui.selectable_value(
                                        &mut sess.journal_preset,
                                        JournalPreset::Nature,
                                        "Nature",
                                    );
                                    ui.selectable_value(
                                        &mut sess.journal_preset,
                                        JournalPreset::Ieee,
                                        "IEEE",
                                    );
                                    ui.selectable_value(
                                        &mut sess.journal_preset,
                                        JournalPreset::Aps,
                                        "APS",
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.selectable_value(&mut sess.ui_theme, UiTheme::Dark, "Dark");
                                    ui.selectable_value(
                                        &mut sess.ui_theme,
                                        UiTheme::Light,
                                        "Light",
                                    );
                                    ui.selectable_value(
                                        &mut sess.ui_theme,
                                        UiTheme::HighContrast,
                                        "HiCon",
                                    );
                                });
                            });
                    });
                ui.separator();
                if ui.button("Close").clicked() {
                    sess.settings_open = false;
                }
            });
    }

    if let Some(path) = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf())) {
        pending = Some(Command::Load {
            data_path: path,
            meta_path: None,
        });
    }

    if !ui.ctx().egui_wants_keyboard_input() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::R) {
                pending = Some(Command::Reset);
            } else if i.key_pressed(egui::Key::E) {
                pending = Some(Command::Export {
                    out: out_dir.to_path_buf(),
                });
            } else if i.key_pressed(egui::Key::Num1) {
                sess.mode = Mode::Figure;
            } else if i.key_pressed(egui::Key::Num2) {
                sess.mode = Mode::Slice;
            } else if i.key_pressed(egui::Key::Num3) {
                sess.mode = Mode::Project;
            } else if i.key_pressed(egui::Key::Num4) {
                sess.mode = Mode::Levelset;
                sess.rebuild_levelset_mesh();
            } else if i.modifiers.ctrl && i.key_pressed(egui::Key::K) {
                sess.palette_open = !sess.palette_open;
            }
        });
    }
    if sess.gate_modal_open {
        egui::Window::new("Provenance & Gate Inspector")
            .collapsible(false)
            .show(ui.ctx(), |ui| {
                ui.label(format!(
                    "scene_sha256: {}",
                    sess.scene.identity_sha256.as_deref().unwrap_or("none")
                ));
                ui.label(format!("dataset_sha256: {}", sess.scene.dataset.sha256));
                ui.label(format!("stochastic: {}", sess.scene.stochastic));
                ui.label(format!("evaluated views: {}", sess.search_path.len()));
                if ui.button("Close").clicked() {
                    sess.gate_modal_open = false;
                }
            });
    }
    if sess.palette_open {
        egui::Window::new("Command Palette (Ctrl+K)")
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                if ui.button("Reset View & Holds (R)").clicked() {
                    pending = Some(Command::Reset);
                    sess.palette_open = false;
                }
                if ui.button("Export Figure (E)").clicked() {
                    pending = Some(Command::Export {
                        out: out_dir.to_path_buf(),
                    });
                    sess.palette_open = false;
                }
                if ui.button("Toggle Grayscale Preview").clicked() {
                    sess.grayscale_preview = !sess.grayscale_preview;
                    sess.palette_open = false;
                }
                if ui.button("Close").clicked() {
                    sess.palette_open = false;
                }
            });
    }

    egui::Panel::left("deixis_controls")
        .default_size(320.0)
        .size_range(260.0..=420.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Deixis Controls");
                ui.separator();

                ui.label("Mode");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut sess.mode, Mode::Figure, "Figure");
                    ui.selectable_value(&mut sess.mode, Mode::Slice, "Slice");
                    ui.selectable_value(&mut sess.mode, Mode::Project, "Project");
                    if ui
                        .selectable_value(&mut sess.mode, Mode::Levelset, "Levelset")
                        .clicked()
                    {
                        sess.rebuild_levelset_mesh();
                    }
                });
                ui.add_space(4.0);

                ui.label("Axes (X / Y)");
                ui.horizontal_wrapped(|ui| {
                    for (ai, ax) in sess.dataset.axes.axes.iter().enumerate() {
                        if ui
                            .selectable_label(sess.x_axis == ai, format!("X:{}", ax.name))
                            .clicked()
                        {
                            pending = Some(Command::Show {
                                axes: vec![ai, sess.y_axis],
                            });
                        }
                        if ui
                            .selectable_label(sess.y_axis == ai, format!("Y:{}", ax.name))
                            .clicked()
                        {
                            pending = Some(Command::Show {
                                axes: vec![sess.x_axis, ai],
                            });
                        }
                    }
                });
                ui.add_space(4.0);

                ui.label("Channel");
                ui.horizontal_wrapped(|ui| {
                    for (ci, label) in [(0, "value"), (1, "uncertainty"), (2, "support")] {
                        ui.selectable_value(&mut sess.channel_idx, ci, label);
                    }
                });
                ui.add_space(4.0);

                ui.label("Held Axes");
                ui.add(
                    egui::TextEdit::singleline(&mut sess.axis_filter).hint_text("filter axes..."),
                );
                let filter_lc = sess.axis_filter.trim().to_ascii_lowercase();
                for (idx, ax) in sess.dataset.axes.axes.iter().enumerate() {
                    if !filter_lc.is_empty() && !ax.name.to_ascii_lowercase().contains(&filter_lc) {
                        continue;
                    }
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
                ui.add_space(4.0);

                ui.separator();
                ui.label("Operator & Levelset");
                ui.horizontal(|ui| {
                    for (op, label) in [
                        (Operator::Mean, "Mean"),
                        (Operator::Max, "Max"),
                        (Operator::Min, "Min"),
                    ] {
                        if ui.selectable_label(sess.operator == op, label).clicked() {
                            pending = Some(Command::Project {
                                axis: 0,
                                operator: op,
                                q: None,
                            });
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Isovalue:");
                    let mut iso = sess.isovalue;
                    if ui.add(egui::DragValue::new(&mut iso).speed(0.05)).changed() {
                        pending = Some(Command::Isovalue { value: iso });
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Support:");
                    let mut sup = sess.support;
                    if ui
                        .add(egui::DragValue::new(&mut sup).range(1..=1000))
                        .changed()
                    {
                        pending = Some(Command::Support { threshold: sup });
                    }
                });
                ui.add_space(4.0);

                ui.separator();
                ui.label("Display & Color Range");
                ui.horizontal(|ui| {
                    ui.label("vmin:");
                    ui.add(egui::DragValue::new(&mut sess.vmin).speed(0.05));
                    ui.label("vmax:");
                    ui.add(egui::DragValue::new(&mut sess.vmax).speed(0.05));
                });
                ui.checkbox(&mut sess.grayscale_preview, "Grayscale print preview");
                ui.checkbox(&mut sess.wireframe_3d, "3D wireframe overlay");
                ui.checkbox(&mut sess.split_axis, "Split-axis (index + unit)");
                ui.checkbox(&mut sess.vsup_enabled, "VSUP uncertainty palette");
                ui.checkbox(&mut sess.split_compare, "Split-view comparison");
                ui.checkbox(&mut sess.show_gizmo_3d, "3D bounding-box gizmo");
                ui.checkbox(&mut sess.show_uncertainty_band, "Uncertainty band overlay");
                ui.checkbox(&mut sess.oit_shells, "OIT shell transparency");
                ui.checkbox(&mut sess.pdfa_compliant, "PDF/A-1b archival export");
                ui.checkbox(&mut sess.bivariate_mix, "Bivariate 2-channel mix");
                ui.checkbox(&mut sess.stipple_uncertainty, "Stipple high uncertainty");
                ui.checkbox(&mut sess.embed_png_metadata, "Embed scene.json in PNG");
                ui.checkbox(&mut sess.auto_reload, "Live file-watch reload");
                ui.checkbox(&mut sess.flag_missing_only, "Flag-only missing values");
                ui.checkbox(&mut sess.mask_outliers, "Mask IQR/Z-score outliers");
                ui.checkbox(&mut sess.review_mode_lan, "LAN read-only review mode");
                ui.checkbox(&mut sess.show_histogram, "Show histogram / quantiles");
                ui.checkbox(&mut sess.streaming_csv, "Streaming out-of-core CSV");
                ui.checkbox(&mut sess.use_mmap, "Memory-mapped (mmap) arrays");
                ui.checkbox(&mut sess.parallel_raster, "Parallel tile rasterization");
                ui.checkbox(
                    &mut sess.incremental_levelset,
                    "Incremental level-set updates",
                );
                ui.horizontal(|ui| {
                    ui.label("Unit scale:");
                    ui.add(egui::DragValue::new(&mut sess.unit_scale).speed(0.05));
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut sess.coord_transform, CoordTransform::Identity, "Id");
                    ui.selectable_value(&mut sess.coord_transform, CoordTransform::Log10, "Log10");
                    ui.selectable_value(&mut sess.coord_transform, CoordTransform::Polar, "Polar");
                });
                ui.horizontal(|ui| {
                    ui.label("DPI:");
                    ui.selectable_value(&mut sess.export_dpi, 150, "150");
                    ui.selectable_value(&mut sess.export_dpi, 300, "300");
                    ui.selectable_value(&mut sess.export_dpi, 600, "600");
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut sess.color_scale, ColorScale::Linear, "Lin");
                    ui.selectable_value(&mut sess.color_scale, ColorScale::Log, "Log");
                    ui.selectable_value(&mut sess.color_scale, ColorScale::Symlog, "Symlog");
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut sess.cvd_preview, CvdPreview::None, "Normal");
                    ui.selectable_value(&mut sess.cvd_preview, CvdPreview::Deuteranopia, "Deut");
                    ui.selectable_value(&mut sess.cvd_preview, CvdPreview::Protanopia, "Prot");
                    ui.selectable_value(&mut sess.cvd_preview, CvdPreview::Tritanopia, "Trit");
                });
                if ui.button("Provenance / Gates").clicked() {
                    sess.gate_modal_open = !sess.gate_modal_open;
                }
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut sess.journal_preset, JournalPreset::Custom, "Custom");
                    ui.selectable_value(&mut sess.journal_preset, JournalPreset::Nature, "Nature");
                    ui.selectable_value(&mut sess.journal_preset, JournalPreset::Ieee, "IEEE");
                    ui.selectable_value(&mut sess.journal_preset, JournalPreset::Aps, "APS");
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut sess.ui_theme, UiTheme::Dark, "Dark");
                    ui.selectable_value(&mut sess.ui_theme, UiTheme::Light, "Light");
                    ui.selectable_value(&mut sess.ui_theme, UiTheme::HighContrast, "HiCon");
                });
                ui.add_space(4.0);

                ui.separator();
                ui.label(format!("duplicates: {}", sess.dataset.duplicate_count));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut sess.export_format, ExportFormat::Png, "PNG");
                    ui.selectable_value(&mut sess.export_format, ExportFormat::Svg, "SVG");
                    ui.selectable_value(&mut sess.export_format, ExportFormat::Pdf, "PDF");
                    ui.selectable_value(&mut sess.export_format, ExportFormat::PgfPlots, "PGF");
                });
                ui.horizontal(|ui| {
                    if ui.button("Export").clicked() {
                        pending = Some(Command::Export {
                            out: out_dir.to_path_buf(),
                        });
                    }
                    if ui.button("Reset").clicked() {
                        pending = Some(Command::Reset);
                    }
                    if ui.button("Undo").clicked() {
                        let _ = sess.undo(out_dir);
                    }
                    if ui.button("Redo").clicked() {
                        let _ = sess.redo(out_dir);
                    }
                    if ui.button("Save Preset").clicked() {
                        let json = format!(
                            "{{\"zoom\":{},\"pan\":[{},{}],\"orbit\":[{},{}]}}\n",
                            sess.camera.zoom,
                            sess.camera.pan[0],
                            sess.camera.pan[1],
                            sess.camera.orbit[0],
                            sess.camera.orbit[1]
                        );
                        let _ = std::fs::write(out_dir.join("preset.json"), json);
                        sess.status_message = Some("saved preset.json".to_string());
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                ui.label("Open Dataset");
                ui.add(
                    egui::TextEdit::singleline(&mut sess.dataset_path_input)
                        .hint_text("dataset path"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut sess.metadata_path_input)
                        .hint_text("metadata.json (optional)"),
                );
                if ui.button("Load").clicked() && !sess.dataset_path_input.trim().is_empty() {
                    let meta = if sess.metadata_path_input.trim().is_empty() {
                        None
                    } else {
                        Some(std::path::PathBuf::from(sess.metadata_path_input.trim()))
                    };
                    pending = Some(Command::Load {
                        data_path: std::path::PathBuf::from(sess.dataset_path_input.trim()),
                        meta_path: meta,
                    });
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
                    Mode::Slice => "Slice",
                    Mode::Project => "Project",
                    Mode::Levelset => "Levelset",
                };
                let hover_str = sess
                    .hover_coords
                    .map(|[nx, ny]| {
                        let x_unit = sess
                            .dataset
                            .axes
                            .axes
                            .first()
                            .map(|a| a.unit.as_str())
                            .unwrap_or("");
                        let y_unit = sess
                            .dataset
                            .axes
                            .axes
                            .get(1)
                            .map(|a| a.unit.as_str())
                            .unwrap_or("");
                        format!(" | ({nx:.3} {x_unit}, {ny:.3} {y_unit})")
                    })
                    .unwrap_or_default();
                let extra = sess
                    .status_message
                    .as_deref()
                    .map(|m| format!(" | {m}"))
                    .unwrap_or_default();
                ui.label(format!(
                    "mode: {mode_str} | rows: {} | views: {} | zoom: {:.2}x{hover_str} | scene: {id_short}{extra}",
                    sess.scene.dataset.rows,
                    sess.search_path.len(),
                    sess.camera.zoom
                ));
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut sess.view_tab, ViewTab::Figure, "Figure");
                ui.selectable_value(&mut sess.view_tab, ViewTab::Inspector, "scene.json");
            });
            if sess.view_tab == ViewTab::Inspector {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if ui.button("Copy BibTeX").clicked() {
                        ui.ctx().copy_text(sess.scene.to_bibtex());
                        sess.status_message = Some("copied BibTeX".to_string());
                    }
                    ui.heading("scene.json");
                    if let Ok(bytes) = sess.scene.to_canonical_bytes()
                        && let Ok(text) = std::str::from_utf8(&bytes)
                    {
                        ui.monospace(text);
                    }
                    ui.separator();
                    ui.heading("Provenance Graph (Mermaid)");
                    match sess.scene.to_mermaid() {
                        Ok(m) => ui.monospace(m),
                        Err(e) => ui.colored_label(egui::Color32::RED, e.to_string()),
                    };
                    ui.separator();
                    ui.heading("Provenance Graph (DOT)");
                    match sess.scene.to_dot() {
                        Ok(d) => ui.monospace(d),
                        Err(e) => ui.colored_label(egui::Color32::RED, e.to_string()),
                    };
                });
                return;
            }
            let avail = ui.available_rect_before_wrap();
            let fig_rect = letterboxed_figure_rect(avail);
            let plot_rect = letterboxed_plot_rect(avail);
            let resp = ui.allocate_rect(plot_rect, egui::Sense::click_and_drag());
            if resp.dragged_by(egui::PointerButton::Primary) {
                let d = resp.drag_delta();
                pending = Some(Command::Pan {
                    dx: d.x as f64,
                    dy: d.y as f64,
                });
            } else if resp.dragged_by(egui::PointerButton::Secondary) {
                let d = resp.drag_delta();
                pending = Some(Command::Orbit {
                    dx: d.x as f64 * 0.01,
                    dy: d.y as f64 * 0.01,
                });
            }
            if resp.double_clicked() {
                sess.camera = CameraState::default();
            }
            if resp.hovered() {
                if let Some(pos) = resp.hover_pos() {
                    let nx = ((pos.x - plot_rect.min.x) / plot_rect.width().max(1.0)) as f64;
                    let ny = (1.0 - (pos.y - plot_rect.min.y) / plot_rect.height().max(1.0)) as f64;
                    let cx = nx.clamp(0.0, 1.0);
                    let cy = ny.clamp(0.0, 1.0);
                    sess.hover_coords = Some([cx, cy]);
                    resp.on_hover_text(format!("({cx:.3}, {cy:.3})"));
                }
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.1 {
                    let factor = (1.0 + scroll * 0.002).clamp(0.8, 1.25) as f64;
                    pending = Some(Command::Zoom { factor });
                }
            }
            if let Ok(mut rgba) = deixis_render::render_scene_pixels(out_dir) {
                if sess.mode == Mode::Levelset
                    && let Some(ref mesh) = sess.levelset_mesh
                {
                    let _ = deixis_render::mesh3d::rasterize_mesh_3d_orbit(
                        &mut rgba,
                        mesh,
                        [33, 145, 140],
                        sess.camera.orbit[0] as f64,
                        sess.camera.orbit[1] as f64,
                    );
                }
                if sess.grayscale_preview {
                    for px in rgba.as_chunks_mut::<4>().0 {
                        let l =
                            (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32)
                                .round() as u8;
                        px[0] = l;
                        px[1] = l;
                        px[2] = l;
                    }
                }
                let img = egui::ColorImage::from_rgba_unmultiplied([1600, 1000], &rgba);
                let tex = ui
                    .ctx()
                    .load_texture("deixis_figure", img, egui::TextureOptions::LINEAR);
                let inv_z = 0.5 / sess.camera.zoom.max(0.1);
                let px = (-sess.camera.pan[0] / fig_rect.width().max(1.0)).clamp(-0.4, 0.4);
                let py = (-sess.camera.pan[1] / fig_rect.height().max(1.0)).clamp(-0.4, 0.4);
                let uv = egui::Rect::from_min_max(
                    egui::pos2(
                        (0.5 - inv_z + px).clamp(0.0, 1.0),
                        (0.5 - inv_z + py).clamp(0.0, 1.0),
                    ),
                    egui::pos2(
                        (0.5 + inv_z + px).clamp(0.0, 1.0),
                        (0.5 + inv_z + py).clamp(0.0, 1.0),
                    ),
                );
                ui.painter()
                    .image(tex.id(), fig_rect, uv, egui::Color32::WHITE);
            }
        });

    if let Some(cmd) = pending {
        let _ = sess.apply(cmd, out_dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letterboxed_plot_rect_preserves_aspect_ratio() {
        let avail_wide = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        let plot_wide = letterboxed_plot_rect(avail_wide);
        let ratio = plot_wide.width() / plot_wide.height();
        assert!((ratio - (1440.0 / 840.0)).abs() < 1e-4);

        let avail_exact =
            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 1000.0));
        let plot_exact = letterboxed_plot_rect(avail_exact);
        assert!((plot_exact.min.x - 80.0).abs() < 1e-4);
        assert!((plot_exact.min.y - 80.0).abs() < 1e-4);
        assert!((plot_exact.width() - 1440.0).abs() < 1e-4);
        assert!((plot_exact.height() - 840.0).abs() < 1e-4);
    }

    #[test]
    fn egui_plot_placement_boxes_disjoint() {
        let avail = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        let [plot, xtick, ytick, leg, cap] = egui_plot_placement(avail);
        assert!(!xtick.intersects(plot));
        assert!(!ytick.intersects(plot));
        assert!(!leg.intersects(xtick));
        assert!(!leg.intersects(ytick));
        assert!(!cap.intersects(leg));
        assert!(!cap.intersects(xtick));
        assert!(!cap.intersects(ytick));
    }
}
