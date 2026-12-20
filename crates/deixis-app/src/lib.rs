pub mod panels;

use deixis_core::dataset::load::Dataset;
use deixis_core::error::Result;
use deixis_core::export::ingest_to_scene;
use deixis_core::project::Operator;
use deixis_core::scene::Scene;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Figure,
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
    Reset,
    Quit,
}

pub struct Session {
    pub dataset: Dataset,
    pub scene: Scene,
    pub mode: Mode,
    pub dirty: bool,
    pub holds: Vec<(String, f64)>,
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
        })
    }

    pub fn apply(&mut self, cmd: Command, out_dir: &std::path::Path) -> Result<()> {
        match cmd {
            Command::Hold { axis, value } => {
                let name = self.dataset.axes.axes[axis].name.clone();
                self.holds.retain(|(n, _)| n != &name);
                self.holds.push((name, value));
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = true;
            }
            Command::Reset => {
                self.holds.clear();
                self.scene = ingest_to_scene(&self.dataset, &self.holds, out_dir)?;
                self.dirty = false;
            }
            _ => {}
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
    let mut app = App {
        sess,
        out_dir,
        window: None,
        surface: None,
        device: None,
        queue: None,
        config: None,
        egui_ctx: egui::Context::default(),
        egui_state: None,
        egui_renderer: None,
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())
}
