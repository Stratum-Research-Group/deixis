use crate::cell::CellState;
use crate::dataset::load::Dataset;
use crate::error::{Error, ErrorCode, Result};
use crate::normal::normal_from_u32;
use crate::rng::Rng;
use crate::slice::{Dedupe, Hold};
use crate::state::SampleState;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Mean,
    Sum,
    Max,
    Min,
    Quantile,
}

impl Operator {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mean => "mean",
            Self::Sum => "sum",
            Self::Max => "max",
            Self::Min => "min",
            Self::Quantile => "quantile",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReduceSpec {
    pub axis: usize,
    pub operator: Operator,
    pub q: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    None,
    Linear,
    MonteCarlo,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UncArgs {
    pub method: Method,
    pub draws: u32,
    pub seed: u64,
    pub interval: (f64, f64),
}

#[derive(Debug, Clone)]
pub struct ProjectArgs {
    pub holds: Vec<Hold>,
    pub reduce: ReduceSpec,
    pub show: Vec<usize>,
    pub dedupe: Dedupe,
    pub uncertainty: UncArgs,
    pub support_threshold: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellCounts {
    pub min: u32,
    pub median: f64,
    pub max: u32,
    pub zero_cells: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
    pub half_width: f64,
}

#[derive(Debug, Clone)]
pub struct ProjectView {
    pub cells: Vec<f64>,
    pub counts: Vec<u32>,
    pub states: Vec<CellState>,
    pub summary: CellCounts,
    pub intervals: Vec<Option<Interval>>,
    pub legend_title: String,
    pub caption_lines: Vec<String>,
}

/// Exact linear percentile (19.6), matching numpy's default linear method.
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    let h = (n - 1) as f64 * p;
    let lo = h.floor() as usize;
    let frac = h - (lo as f64);
    if lo + 1 < n {
        sorted[lo] + frac * (sorted[lo + 1] - sorted[lo])
    } else {
        sorted[lo]
    }
}

fn apply_op(vals: &[f64], op: Operator, q: Option<f64>) -> Result<f64> {
    match op {
        Operator::Mean => Ok(vals.iter().sum::<f64>() / (vals.len() as f64)),
        Operator::Sum => Ok(vals.iter().sum::<f64>()),
        Operator::Max => Ok(vals.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        Operator::Min => Ok(vals.iter().copied().fold(f64::INFINITY, f64::min)),
        Operator::Quantile => {
            let qv = q.ok_or_else(|| {
                Error::new(
                    ErrorCode::EProjectQuantile,
                    "quantile requires --q in (0, 1)",
                )
            })?;
            let mut s = vals.to_vec();
            s.sort_by(f64::total_cmp);
            Ok(percentile(&s, qv))
        }
    }
}

fn norm_bits(x: f64) -> u64 {
    if x == 0.0 {
        0.0_f64.to_bits()
    } else {
        x.to_bits()
    }
}

pub fn project(ds: &Dataset, args: &ProjectArgs) -> Result<ProjectView> {
    if args.holds.iter().any(|h| h.axis == args.reduce.axis) {
        return Err(Error::new(
            ErrorCode::EProjectAxisHeld,
            "reduced axis cannot also be held",
        ));
    }
    if args.uncertainty.method != Method::None && ds.meta.channels.uncertainty.is_none() {
        return Err(Error::new(
            ErrorCode::EUncertaintyNotSupplied,
            "dataset declares no uncertainty column",
        ));
    }
    if args.uncertainty.method == Method::Linear
        && !matches!(args.reduce.operator, Operator::Mean | Operator::Sum)
    {
        return Err(Error::new(
            ErrorCode::EUncertaintyNonlinearOperator,
            "linear propagation only applies to mean and sum; use monte-carlo",
        ));
    }

    let mut groups: BTreeMap<Vec<u64>, Vec<usize>> = BTreeMap::new();
    for i in 0..ds.rows() {
        if ds.states[i] != SampleState::Drawn {
            continue;
        }
        let held_ok = args
            .holds
            .iter()
            .all(|h| (ds.coord(i, h.axis) - h.value).abs() <= h.tolerance);
        if !held_ok {
            continue;
        }
        let key: Vec<u64> = args
            .show
            .iter()
            .map(|&ax| norm_bits(ds.coord(i, ax)))
            .collect();
        groups.entry(key).or_default().push(i);
    }

    let mut cells = Vec::with_capacity(groups.len());
    let mut counts = Vec::with_capacity(groups.len());
    let mut states = Vec::with_capacity(groups.len());
    let mut intervals = Vec::with_capacity(groups.len());

    for (cell_idx, (_, idxs)) in groups.into_iter().enumerate() {
        let n = idxs.len() as u32;
        counts.push(n);
        if n == 0 {
            cells.push(f64::NAN);
            states.push(CellState::Empty);
            intervals.push(None);
            continue;
        }
        let vals: Vec<f64> = idxs.iter().map(|&i| ds.value(i)).collect();
        let reduced = apply_op(&vals, args.reduce.operator, args.reduce.q)?;
        cells.push(reduced);
        if n < args.support_threshold {
            states.push(CellState::Suppressed);
        } else {
            states.push(CellState::Drawn);
        }

        let iv = match args.uncertainty.method {
            Method::None => None,
            Method::Linear => {
                let sum_sq: f64 = idxs
                    .iter()
                    .map(|&i| {
                        let s = ds.sigma(i).unwrap_or(0.0);
                        s * s
                    })
                    .sum();
                let sig = match args.reduce.operator {
                    Operator::Mean => sum_sq.sqrt() / (n as f64),
                    Operator::Sum => sum_sq.sqrt(),
                    _ => unreachable!(),
                };
                let hw = 1.6448536269514722 * sig;
                Some(Interval {
                    lo: reduced - hw,
                    hi: reduced + hw,
                    half_width: hw,
                })
            }
            Method::MonteCarlo => {
                let sigs: Vec<f64> = idxs.iter().map(|&i| ds.sigma(i).unwrap_or(0.0)).collect();
                let mut rng = Rng::for_cell(args.uncertainty.seed, cell_idx as u64);
                let mut draws_out = Vec::with_capacity(args.uncertainty.draws as usize);
                let mut buf = vec![0.0_f64; idxs.len()];
                for _ in 0..args.uncertainty.draws {
                    for (k, (&v, &s)) in vals.iter().zip(sigs.iter()).enumerate() {
                        let z = normal_from_u32(rng.next_u32());
                        buf[k] = v + s * z;
                    }
                    draws_out.push(apply_op(&buf, args.reduce.operator, args.reduce.q)?);
                }
                draws_out.sort_by(f64::total_cmp);
                let lo = percentile(&draws_out, args.uncertainty.interval.0 / 100.0);
                let hi = percentile(&draws_out, args.uncertainty.interval.1 / 100.0);
                Some(Interval {
                    lo,
                    hi,
                    half_width: 0.5 * (hi - lo),
                })
            }
        };
        intervals.push(iv);
    }

    let mut sorted_counts = counts.clone();
    sorted_counts.sort_unstable();
    let min_c = *sorted_counts.first().unwrap_or(&0);
    let max_c = *sorted_counts.last().unwrap_or(&0);
    let median_c = if sorted_counts.is_empty() {
        0.0
    } else {
        let mid = sorted_counts.len() / 2;
        if sorted_counts.len() % 2 == 1 {
            sorted_counts[mid] as f64
        } else {
            0.5 * ((sorted_counts[mid - 1] + sorted_counts[mid]) as f64)
        }
    };
    let summary = CellCounts {
        min: min_c,
        median: median_c,
        max: max_c,
        zero_cells: counts.iter().filter(|&&c| c == 0).count() as u32,
    };

    let red_axis = &ds.axes.axes[args.reduce.axis].name;
    let val_col = &ds.meta.channels.value.column;
    let legend_title = format!(
        "{} of {} over {} (n = {}..{})",
        args.reduce.operator.as_str(),
        val_col,
        red_axis,
        summary.min,
        summary.max
    );
    let caption_lines = vec![
        format!(
            "projection: {} reduced by {} over {} cells",
            red_axis,
            args.reduce.operator.as_str(),
            cells.len()
        ),
        format!(
            "per-cell samples: min {}, median {}, max {}",
            summary.min, summary.median, summary.max
        ),
        format!("colour bar: {legend_title}"),
    ];

    Ok(ProjectView {
        cells,
        counts,
        states,
        summary,
        intervals,
        legend_title,
        caption_lines,
    })
}
