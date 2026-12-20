use crate::dataset::load::Dataset;
use crate::error::{Error, ErrorCode, Result};
use crate::state::SampleState;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Hold {
    pub axis: usize,
    pub value: f64,
    pub tolerance: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kernel {
    Nearest,
    Linear,
    Gaussian { sigma: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dedupe {
    None,
    First,
    Last,
    Mean,
}

#[derive(Debug, Clone)]
pub struct SliceArgs {
    pub holds: Vec<Hold>,
    pub show: Vec<usize>,
    pub interpolate: Option<Kernel>,
    pub dedupe: Dedupe,
}

#[derive(Debug, Clone)]
pub struct SliceView {
    pub selected: Vec<u32>,
    pub values: Vec<f64>,
    pub contrib: Vec<u32>,
    pub interpolated: bool,
    pub kernel: Option<Kernel>,
    pub empty: bool,
    pub w_empty: bool,
    pub caption_lines: Vec<String>,
}

fn norm_bits(x: f64) -> u64 {
    if x == 0.0 {
        0.0_f64.to_bits()
    } else {
        x.to_bits()
    }
}

pub fn slice(ds: &Dataset, args: &SliceArgs) -> Result<SliceView> {
    if args.holds.is_empty() {
        return Err(Error::new(
            ErrorCode::EUnspecifiedUsage,
            "slice requires at least one --hold",
        ));
    }

    let mut matched: Vec<usize> = Vec::new();
    for i in 0..ds.rows() {
        if ds.states[i] != SampleState::Drawn {
            continue;
        }
        let ok = args
            .holds
            .iter()
            .all(|h| (ds.coord(i, h.axis) - h.value).abs() <= h.tolerance);
        if ok {
            matched.push(i);
        }
    }

    let mut selected = Vec::new();
    let mut values = Vec::new();

    match args.dedupe {
        Dedupe::None => {
            for i in matched {
                selected.push(i as u32);
                values.push(ds.value(i));
            }
        }
        Dedupe::First | Dedupe::Last | Dedupe::Mean => {
            let mut groups: BTreeMap<Vec<u64>, Vec<usize>> = BTreeMap::new();
            for i in matched {
                let key: Vec<u64> = (0..ds.axes.axes.len())
                    .map(|ax| norm_bits(ds.coord(i, ax)))
                    .collect();
                groups.entry(key).or_default().push(i);
            }
            for (_, idxs) in groups {
                match args.dedupe {
                    Dedupe::First => {
                        let i = idxs[0];
                        selected.push(i as u32);
                        values.push(ds.value(i));
                    }
                    Dedupe::Last => {
                        let i = *idxs.last().unwrap();
                        selected.push(i as u32);
                        values.push(ds.value(i));
                    }
                    Dedupe::Mean => {
                        let i = idxs[0];
                        selected.push(i as u32);
                        if idxs.len() == 1 {
                            values.push(ds.value(i));
                        } else {
                            let sum: f64 = idxs.iter().map(|&j| ds.value(j)).sum();
                            values.push(sum / (idxs.len() as f64));
                        }
                    }
                    Dedupe::None => unreachable!(),
                }
            }
        }
    }

    let empty = selected.is_empty();
    let mut caption_lines = Vec::new();
    if empty {
        let h = &args.holds[0];
        let ax = &ds.axes.axes[h.axis];
        caption_lines.push(format!(
            "EMPTY: no samples at {} = {} (tolerance {})",
            ax.name, h.value, h.tolerance
        ));
    } else {
        for h in &args.holds {
            let ax = &ds.axes.axes[h.axis];
            caption_lines.push(format!(
                "held fixed: {} = {} {} (tolerance {}, {} rows)",
                ax.name,
                h.value,
                ax.unit,
                h.tolerance,
                selected.len()
            ));
        }
        if let Some(k) = args.interpolate {
            let kname = match k {
                Kernel::Nearest => "nearest",
                Kernel::Linear => "linear",
                Kernel::Gaussian { .. } => "gaussian",
            };
            caption_lines.push(format!(
                "interpolated slice: {kname}, {} contributing samples",
                selected.len()
            ));
        }
    }

    Ok(SliceView {
        contrib: selected.clone(),
        selected,
        values,
        interpolated: args.interpolate.is_some(),
        kernel: args.interpolate,
        empty,
        w_empty: empty,
        caption_lines,
    })
}
