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
