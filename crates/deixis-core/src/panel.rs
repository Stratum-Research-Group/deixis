use crate::dataset::load::Dataset;
use crate::error::{Error, ErrorCode, Result};
use crate::project::{ProjectArgs, ProjectView, project};
use crate::slice::Hold;

#[derive(Debug, Clone, PartialEq)]
pub struct PanelSpec {
    pub axis: usize,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct Panel {
    pub value: f64,
    pub view: ProjectView,
    pub strip: String,
    pub n: u32,
    pub box_px: [u32; 4],
    pub w_panel_empty: bool,
}

pub fn panels(ds: &Dataset, spec: &PanelSpec, base: &ProjectArgs) -> Result<Vec<Panel>> {
    if spec.values.len() > 16 {
        return Err(Error::new(
            ErrorCode::EBudgetPanels,
            "at most 16 panels allowed",
        ));
    }
    if spec.axis == base.reduce.axis || base.show.contains(&spec.axis) {
        return Err(Error::new(
            ErrorCode::EPanelAxisHeld,
            "swept panel axis must not also be shown or reduced",
        ));
    }
    let ax = &ds.axes.axes[spec.axis];
    let k = spec.values.len();
    let rows = (k as f64).sqrt().ceil() as usize;
    let cols = (k + rows - 1) / rows.max(1);
    let cell_w = (1600 / cols.max(1)) as u32;
    let cell_h = (1000 / rows.max(1)) as u32;

    let mut out = Vec::with_capacity(k);
    for (idx, &val) in spec.values.iter().enumerate() {
        let mut p_args = base.clone();
        p_args.holds.push(Hold {
            axis: spec.axis,
            value: val,
            tolerance: 0.0,
        });
        let view = project(ds, &p_args)?;
        let n: u32 = view.counts.iter().sum();
        let strip = format!("{} = {} {}   n = {}", ax.name, val, ax.unit, n);
        let r = idx / cols.max(1);
        let c = idx % cols.max(1);
        let box_px = [c as u32 * cell_w, r as u32 * cell_h, cell_w, 22];
        out.push(Panel {
            value: val,
            view,
            strip,
            n,
            box_px,
            w_panel_empty: n == 0,
        });
    }
    Ok(out)
}
