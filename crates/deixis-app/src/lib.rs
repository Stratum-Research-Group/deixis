pub mod panels;

use deixis_core::dataset::load::Dataset;
use deixis_core::error::Result;
use deixis_core::export::ingest_to_scene;
use deixis_core::project::Operator;
use deixis_core::scene::{ChosenBy, Scene, SelectionStep};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Figure,
    Slice,
    Project,
    Levelset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewTab {
    Figure,
    Inspector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiTheme {
    Dark,
    Light,
    HighContrast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalPreset {
    Custom,
    Nature,
    Ieee,
    Aps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScale {
    Linear,
    Log,
    Symlog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CvdPreview {
    None,
    Deuteranopia,
    Protanopia,
    Tritanopia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordTransform {
    Identity,
    Log10,
    Polar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Svg,
    Pdf,
    PgfPlots,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraState {
    pub pan: [f32; 2],
    pub zoom: f32,
    pub orbit: [f32; 2],
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            pan: [0.0, 0.0],
            zoom: 1.0,
            orbit: [0.0, 0.0],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Hold {
        axis: usize,
        value: f64,
    },
    Tolerance {
        axis: usize,
        tolerance: f64,
    },
    Show {
        axes: Vec<usize>,
    },
    Project {
        axis: usize,
        operator: Operator,
        q: Option<f64>,
    },
    Isovalue {
        value: f64,
    },
    Support {
        threshold: u32,
    },
    Orbit {
        dx: f64,
        dy: f64,
    },
    Zoom {
        factor: f64,
    },
    Pan {
        dx: f64,
        dy: f64,
    },
    Export {
        out: PathBuf,
    },
    Load {
        data_path: PathBuf,
        meta_path: Option<PathBuf>,
    },
    Reset,
    Quit,
}

pub struct Session {
    pub dataset: Dataset,
    pub scene: Scene,
    pub mode: Mode,
    pub dirty: bool,
    pub holds: Vec<(String, f64)>,
    pub camera: CameraState,
    pub export_format: ExportFormat,
    pub operator: Operator,
    pub isovalue: f64,
    pub support: u32,
    pub channel_idx: usize,
    pub status_message: Option<String>,
    pub hover_coords: Option<[f64; 2]>,
    pub dataset_path_input: String,
    pub metadata_path_input: String,
    pub levelset_mesh: Option<deixis_core::levelset::Mesh>,
    pub x_axis: usize,
    pub y_axis: usize,
    pub chosen_by: ChosenBy,
    pub search_path: Vec<SelectionStep>,
    pub view_tab: ViewTab,
    pub vmin: f64,
    pub vmax: f64,
    pub grayscale_preview: bool,
    pub ui_theme: UiTheme,
    pub undo_stack: Vec<Vec<(String, f64)>>,
    pub redo_stack: Vec<Vec<(String, f64)>>,
    pub palette_open: bool,
    pub wireframe_3d: bool,
    pub journal_preset: JournalPreset,
    pub line_profile: Option<[[f64; 2]; 2]>,
    pub axis_filter: String,
    pub split_axis: bool,
    pub gate_modal_open: bool,
    pub vsup_enabled: bool,
    pub split_compare: bool,
    pub trellis_axis: Option<usize>,
    pub color_scale: ColorScale,
    pub show_gizmo_3d: bool,
    pub cvd_preview: CvdPreview,
    pub show_uncertainty_band: bool,
    pub oit_shells: bool,
    pub export_dpi: u32,
    pub pdfa_compliant: bool,
    pub bivariate_mix: bool,
    pub stipple_uncertainty: bool,
    pub embed_png_metadata: bool,
    pub auto_reload: bool,
    pub flag_missing_only: bool,
    pub mask_outliers: bool,
    pub review_mode_lan: bool,
    pub unit_scale: f64,
    pub coord_transform: CoordTransform,
    pub show_histogram: bool,
    pub save_as_path: String,
    pub streaming_csv: bool,
    pub use_mmap: bool,
    pub parallel_raster: bool,
    pub incremental_levelset: bool,
    pub about_open: bool,
    pub settings_open: bool,
}

impl Session {
    pub fn new(dataset: Dataset, out_dir: &std::path::Path) -> Result<Self> {
        let scene = ingest_to_scene(&dataset, &[], out_dir)?;
        Ok(Self {
            dataset,
            scene,
            mode: Mode::Figure,
            dirty: false,
            holds: Vec::new(),
            camera: CameraState::default(),
            export_format: ExportFormat::Png,
            operator: Operator::Mean,
            isovalue: 0.0,
            support: 1,
            channel_idx: 0,
            status_message: None,
            hover_coords: None,
            dataset_path_input: String::new(),
            metadata_path_input: String::new(),
            levelset_mesh: None,
            x_axis: 0,
            y_axis: 1,
            chosen_by: ChosenBy::Hand,
            search_path: Vec::new(),
            view_tab: ViewTab::Figure,
            vmin: 0.0,
            vmax: 1.0,
            grayscale_preview: false,
            ui_theme: UiTheme::Dark,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            palette_open: false,
            wireframe_3d: false,
            journal_preset: JournalPreset::Custom,
            line_profile: None,
            axis_filter: String::new(),
            split_axis: false,
            gate_modal_open: false,
            vsup_enabled: false,
            split_compare: false,
            trellis_axis: None,
            color_scale: ColorScale::Linear,
            show_gizmo_3d: false,
            cvd_preview: CvdPreview::None,
            show_uncertainty_band: false,
            oit_shells: false,
            export_dpi: 300,
            pdfa_compliant: false,
            bivariate_mix: false,
            stipple_uncertainty: false,
            embed_png_metadata: true,
            auto_reload: false,
            flag_missing_only: true,
            mask_outliers: false,
            review_mode_lan: false,
            unit_scale: 1.0,
            coord_transform: CoordTransform::Identity,
            show_histogram: false,
            save_as_path: String::new(),
            streaming_csv: false,
            use_mmap: false,
            parallel_raster: true,
            incremental_levelset: true,
            about_open: false,
            settings_open: false,
        })
    }

    pub fn rebuild_levelset_mesh(&mut self) {
        if let deixis_core::dataset::load::Store::Grid(ref g) = self.dataset.store
            && g.shape.len() == 3
        {
            let cx: Vec<f64> = (0..g.shape[0]).map(|i| i as f64).collect();
            let cy: Vec<f64> = (0..g.shape[1]).map(|i| i as f64).collect();
            let cz: Vec<f64> = (0..g.shape[2]).map(|i| i as f64).collect();
            match deixis_core::levelset::marching_cubes(g, [&cx, &cy, &cz], self.isovalue) {
                Ok(m) => self.levelset_mesh = Some(m),
                Err(e) => self.status_message = Some(format!("levelset: {e}")),
            }
        }
    }

    pub fn apply(&mut self, cmd: Command, out_dir: &std::path::Path) -> Result<()> {
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out_dir.join("session.deixis.jsonl"))
        {
            use std::io::Write;
            let _ = writeln!(f, "{cmd:?}");
        }
        match cmd {
            Command::Hold { axis, value } => {
                self.undo_stack.push(self.holds.clone());
                self.redo_stack.clear();
                let name = self.dataset.axes.axes[axis].name.clone();
                self.holds.retain(|(n, _)| n != &name);
                self.holds.push((name, value));
                self.search_path.push(SelectionStep {
                    holds: self.holds.clone(),
                    isovalue: Some(self.isovalue),
                    chosen_by: self.chosen_by,
                });
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = true;
            }
            Command::Pan { dx, dy } => {
                self.camera.pan[0] += dx as f32;
                self.camera.pan[1] += dy as f32;
            }
            Command::Zoom { factor } => {
                self.camera.zoom = (self.camera.zoom * factor as f32).clamp(0.1, 20.0);
            }
            Command::Orbit { dx, dy } => {
                self.camera.orbit[0] += dx as f32;
                self.camera.orbit[1] += dy as f32;
            }
            Command::Project { operator, .. } => {
                self.operator = operator;
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = true;
            }
            Command::Isovalue { value } => {
                self.isovalue = value;
                self.rebuild_levelset_mesh();
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = true;
            }
            Command::Show { axes } => {
                if let Some(&x) = axes.first() {
                    self.x_axis = x;
                }
                if let Some(&y) = axes.get(1) {
                    self.y_axis = y;
                }
                self.dirty = true;
            }
            Command::Support { threshold } => {
                self.support = threshold;
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = true;
            }
            Command::Export { out } => {
                let _ = std::fs::create_dir_all(&out);
                let msg = match self.export_format {
                    ExportFormat::Png => {
                        let p = out.join("render.png");
                        match deixis_render::export_png(&self.scene, &p) {
                            Ok(h) => format!("exported PNG ({}..)", &h[..8.min(h.len())]),
                            Err(e) => format!("export PNG failed: {e}"),
                        }
                    }
                    ExportFormat::Svg => {
                        let p = out.join("render.svg");
                        match deixis_render::svg::export_svg(&self.scene, &out, &p) {
                            Ok(h) => format!("exported SVG ({}..)", &h[..8.min(h.len())]),
                            Err(e) => format!("export SVG failed: {e}"),
                        }
                    }
                    ExportFormat::Pdf => {
                        let p = out.join("render.pdf");
                        match deixis_render::pdf::export_pdf(&self.scene, &out, &p) {
                            Ok(h) => format!("exported PDF ({}..)", &h[..8.min(h.len())]),
                            Err(e) => format!("export PDF failed: {e}"),
                        }
                    }
                    ExportFormat::PgfPlots => {
                        let p = out.join("render.tex");
                        let tex = format!(
                            "% Deixis PGFPlots\n\\begin{{tikzpicture}}\n\\begin{{axis}}[title={{{}}}]\n\\end{{axis}}\n\\end{{tikzpicture}}\n",
                            self.scene.dataset.name
                        );
                        match std::fs::write(&p, tex) {
                            Ok(()) => "exported PGFPlots (render.tex)".to_string(),
                            Err(e) => format!("export PGFPlots failed: {e}"),
                        }
                    }
                };
                self.status_message = Some(msg);
            }
            Command::Load {
                data_path,
                meta_path,
            } => match Dataset::load(&data_path, meta_path.as_deref()) {
                Ok(ds) => {
                    self.holds.clear();
                    self.camera = CameraState::default();
                    self.scene = ingest_to_scene(&ds, &[], out_dir)?;
                    self.dataset = ds;
                    self.dirty = false;
                    self.status_message = Some(format!("loaded {}", data_path.display()));
                }
                Err(e) => {
                    self.status_message = Some(format!("load failed: {e}"));
                }
            },
            Command::Reset => {
                self.holds.clear();
                self.camera = CameraState::default();
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = false;
                self.status_message = Some("reset".to_string());
            }
            _ => {}
        }
        Ok(())
    }

    pub fn undo(&mut self, out_dir: &std::path::Path) -> Result<()> {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.holds.clone());
            self.holds = prev;
            self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
            self.status_message = Some("undo".to_string());
        }
        Ok(())
    }

    pub fn redo(&mut self, out_dir: &std::path::Path) -> Result<()> {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.holds.clone());
            self.holds = next;
            self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
            self.status_message = Some("redo".to_string());
        }
        Ok(())
    }
}

/// Launch a native winit + wgpu + egui window displaying `sess` (15.1–15.4).
pub fn run_window(sess: Session, out_dir: PathBuf) -> std::result::Result<(), String> {
    use egui_wgpu::wgpu;
    use std::sync::Arc;
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::window::{Window, WindowId};

    struct App {
        sess: Session,
        out_dir: PathBuf,
        window: Option<Arc<Window>>,
        surface: Option<wgpu::Surface<'static>>,
        device: Option<wgpu::Device>,
        queue: Option<wgpu::Queue>,
        config: Option<wgpu::SurfaceConfiguration>,
        egui_ctx: egui::Context,
        egui_state: Option<egui_winit::State>,
        egui_renderer: Option<egui_wgpu::Renderer>,
    }

    impl ApplicationHandler for App {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            if self.window.is_some() {
                return;
            }
            let attrs = Window::default_attributes()
                .with_title("Deixis")
                .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 1000.0));
            let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
            let instance = wgpu::Instance::default();
            let surface = instance
                .create_surface(window.clone())
                .expect("create surface");
            let adapter =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::default(),
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                    ..Default::default()
                }))
                .expect("request adapter");
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request device");
            let size = window.inner_size();
            let config = surface
                .get_default_config(&adapter, size.width.max(1), size.height.max(1))
                .expect("surface config");
            let format = config.format;
            surface.configure(&device, &config);

            let egui_state = egui_winit::State::new(
                self.egui_ctx.clone(),
                egui::ViewportId::ROOT,
                &window,
                Some(window.scale_factor() as f32),
                None,
                None,
            );
            let egui_renderer =
                egui_wgpu::Renderer::new(&device, format, egui_wgpu::RendererOptions::default());

            self.window = Some(window);
            self.surface = Some(surface);
            self.device = Some(device);
            self.queue = Some(queue);
            self.config = Some(config);
            self.egui_state = Some(egui_state);
            self.egui_renderer = Some(egui_renderer);
        }

        fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            _window_id: WindowId,
            event: WindowEvent,
        ) {
            if let (Some(window), Some(egui_state)) = (&self.window, &mut self.egui_state) {
                let resp = egui_state.on_window_event(window, &event);
                if resp.repaint {
                    window.request_redraw();
                }
            }
            match event {
                WindowEvent::CloseRequested => event_loop.exit(),
                WindowEvent::Resized(new_size) => {
                    if let (Some(surface), Some(device), Some(config)) =
                        (&self.surface, &self.device, &mut self.config)
                    {
                        config.width = new_size.width.max(1);
                        config.height = new_size.height.max(1);
                        surface.configure(device, config);
                    }
                }
                WindowEvent::RedrawRequested => {
                    let (
                        Some(window),
                        Some(surface),
                        Some(device),
                        Some(queue),
                        Some(config),
                        Some(egui_state),
                        Some(egui_renderer),
                    ) = (
                        &self.window,
                        &self.surface,
                        &self.device,
                        &self.queue,
                        &self.config,
                        &mut self.egui_state,
                        &mut self.egui_renderer,
                    )
                    else {
                        return;
                    };
                    let raw_input = egui_state.take_egui_input(window);
                    let mut full_output = self.egui_ctx.run_ui(raw_input, |ui| {
                        crate::panels::draw_ui(ui, &mut self.sess, &self.out_dir);
                    });
                    egui_state.handle_platform_output(window, full_output.platform_output);
                    let tris = self
                        .egui_ctx
                        .tessellate(full_output.shapes, full_output.pixels_per_point);
                    for (id, deltas) in &full_output.textures_delta.set {
                        for delta in deltas {
                            egui_renderer.update_texture(device, queue, *id, delta);
                        }
                    }
                    let screen_desc = egui_wgpu::ScreenDescriptor {
                        size_in_pixels: [config.width, config.height],
                        pixels_per_point: full_output.pixels_per_point,
                    };
                    let frame = match surface.get_current_texture() {
                        wgpu::CurrentSurfaceTexture::Success(f) => f,
                        _ => {
                            full_output.textures_delta.clear();
                            return;
                        }
                    };
                    let view = frame
                        .texture
                        .create_view(&wgpu::TextureViewDescriptor::default());
                    let mut encoder =
                        device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
                    egui_renderer.update_buffers(device, queue, &mut encoder, &tris, &screen_desc);
                    {
                        let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("egui"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                depth_slice: None,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                            multiview_mask: None,
                        });
                        let mut rpass = rpass.forget_lifetime();
                        egui_renderer.render(&mut rpass, &tris, &screen_desc);
                    }
                    queue.submit(Some(encoder.finish()));
                    queue.present(frame);
                    for id in &full_output.textures_delta.free {
                        egui_renderer.free_texture(id);
                    }
                    full_output.textures_delta.clear();
                }
                _ => {}
            }
        }
    }

    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    let egui_ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    for path in [
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "system_sans".to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "system_sans".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "system_sans".to_owned());
            break;
        }
    }
    egui_ctx.set_fonts(fonts);
    let mut app = App {
        sess,
        out_dir,
        window: None,
        surface: None,
        device: None,
        queue: None,
        config: None,
        egui_ctx,
        egui_state: None,
        egui_renderer: None,
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())
}
