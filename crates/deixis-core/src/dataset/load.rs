use crate::axes::{Axis, AxisRole, AxisSet};
use crate::dataset::meta::{DatasetKind, DatasetMeta, MissingMeta};
use crate::error::{Error, ErrorCode, Result};
use crate::grid::Grid;
use crate::hash::sha256_hex;
use crate::state::SampleState;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::Path;

pub trait Samples {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn shape(&self) -> &[usize];
    fn coord(&self, i: usize, axis: usize) -> f64;
    fn value(&self, i: usize) -> f64;
    fn sigma(&self, i: usize) -> Option<f64>;
    fn support(&self, i: usize) -> Option<f64>;
    fn state(&self, i: usize) -> SampleState;
}

#[derive(Debug, Clone)]
pub struct ColumnStore {
    pub rows: usize,
    pub shape: Vec<usize>,
    pub coords: Vec<Vec<f64>>,
    pub value: Vec<f64>,
    pub sigma: Option<Vec<f64>>,
    pub support: Option<Vec<f64>>,
}

#[derive(Debug, Clone)]
pub enum Store {
    Columns(ColumnStore),
    Grid(Grid),
}

pub trait DatasetLoader {
    fn format_name(&self) -> &'static str;
    fn load_dataset(&self, input: &Path, meta: Option<&Path>) -> Result<Dataset>;
}

#[derive(Debug, Clone)]
pub struct Dataset {
    pub meta: DatasetMeta,
    pub store: Store,
    pub axes: AxisSet,
    pub states: Vec<SampleState>,
    pub duplicate_count: u64,
    pub extra_columns: usize,
    pub metadata_sha256: String,
}

fn parse_cell(tok: &str, missing: &MissingMeta, row: usize, col: &str) -> Result<f64> {
    if missing.markers.iter().any(|m| m == tok) {
        return Ok(f64::NAN);
    }
    tok.parse::<f64>().map_err(|_| {
        Error::new(
            ErrorCode::EDatasetUnparsable,
            format!("unparsable float at row {row}, column {col}: '{tok}'"),
        )
        .with_field("row", row.to_string())
        .with_field("column", col.to_string())
    })
}

fn classify_sample(coords: &[f64], val: f64, below: Option<(f64, &str)>) -> SampleState {
    if coords.iter().any(|c| c.is_nan()) {
        return SampleState::Missing;
    }
    if coords.iter().any(|c| c.is_infinite()) {
        return SampleState::NonFinite;
    }
    if val.is_nan() {
        return SampleState::Missing;
    }
    if val.is_infinite() {
        return SampleState::NonFinite;
    }
    if let Some((thresh, rule)) = below {
        let is_bd = match rule {
            "lt" => val < thresh,
            "le" => val <= thresh,
            _ => false,
        };
        if is_bd {
            return SampleState::BelowDetection;
        }
    }
    SampleState::Drawn
}

fn norm_bits(x: f64) -> u64 {
    if x == 0.0 {
        0.0_f64.to_bits()
    } else {
        x.to_bits()
    }
}

impl Dataset {
    pub fn load(input: &Path, meta_override: Option<&Path>) -> Result<Self> {
        let (meta_path, base_dir) = if input.is_dir() {
            if meta_override.is_some() {
                return Err(Error::new(
                    ErrorCode::EUnspecifiedUsage,
                    "--metadata is forbidden when <INPUT> is a directory",
                ));
            }
            (input.join("dataset.json"), input.to_path_buf())
        } else {
            let mp = meta_override.ok_or_else(|| {
                Error::new(
                    ErrorCode::EMetadataMissing,
                    "--metadata is required when <INPUT> is a file",
                )
            })?;
            let dir = input
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf();
            (mp.to_path_buf(), dir)
        };

        let meta_bytes = std::fs::read(&meta_path).map_err(|e| {
            Error::new(
                ErrorCode::EMetadataMissing,
                format!("failed to read metadata: {e}"),
            )
            .with_field("path", meta_path.display().to_string())
        })?;
        let metadata_sha256 = sha256_hex(&meta_bytes);
        let meta = DatasetMeta::load(&meta_path)?;
        let data_path = if input.is_dir() {
            base_dir.join(&meta.data_file)
        } else {
            input.to_path_buf()
        };
        meta.validate(&data_path)?;

        let data_bytes = std::fs::read(&data_path).map_err(|e| {
            Error::new(
                ErrorCode::EDatasetUnreadable,
                format!("failed to read data: {e}"),
            )
            .with_field("path", data_path.display().to_string())
        })?;
        let actual_sha = sha256_hex(&data_bytes);
        if actual_sha != meta.sha256 {
            return Err(Error::new(
                ErrorCode::EDatasetHashMismatch,
                format!(
                    "dataset sha256 mismatch: expected {}, got {actual_sha}",
                    meta.sha256
                ),
            )
            .with_field("path", data_path.display().to_string()));
        }

        match meta.kind {
            DatasetKind::Table | DatasetKind::Points => {
                let ext = data_path.extension().and_then(|s| s.to_str());
                if ext == Some("parquet") {
                    Self::load_parquet(meta, metadata_sha256, &data_path)
                } else if ext == Some("ply") {
                    Self::load_ply(meta, metadata_sha256, &data_path)
                } else {
                    Self::load_csv(meta, metadata_sha256, &data_path)
                }
            }
            DatasetKind::Tensor => Self::load_npy(meta, metadata_sha256, &data_path),
        }
    }

    fn load_csv(meta: DatasetMeta, metadata_sha256: String, data_path: &Path) -> Result<Self> {
        let file = File::open(data_path)
            .map_err(|e| Error::new(ErrorCode::EDatasetUnreadable, format!("open failed: {e}")))?;
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .from_reader(file);
        let headers: Vec<String> = rdr
            .headers()
            .map_err(|e| Error::new(ErrorCode::EDatasetUnparsable, format!("header error: {e}")))?
            .iter()
            .map(|s| s.to_string())
            .collect();

        let col_idx = |name: &str| -> Result<usize> {
            headers.iter().position(|h| h == name).ok_or_else(|| {
                Error::new(
                    ErrorCode::EMetadataFieldsMissing,
                    format!("declared column '{name}' not found in CSV"),
                )
                .with_field("column", name.to_string())
            })
        };

        let mut axis_cols = Vec::with_capacity(meta.axes.len());
        let mut used_cols = std::collections::BTreeSet::new();
        for ax in &meta.axes {
            let c = ax.column.as_deref().unwrap_or("");
            let idx = col_idx(c)?;
            axis_cols.push((idx, c.to_string()));
            used_cols.insert(idx);
        }
        let val_idx = col_idx(&meta.channels.value.column)?;
        used_cols.insert(val_idx);
        let unc_idx = match &meta.channels.uncertainty {
            Some(u) => {
                let idx = col_idx(&u.column)?;
                used_cols.insert(idx);
                Some((idx, u.column.clone()))
            }
            None => None,
        };
        let sup_idx = match &meta.channels.support {
            Some(s) => {
                let idx = col_idx(&s.column)?;
                used_cols.insert(idx);
                Some((idx, s.column.clone()))
            }
            None => None,
        };
        let extra_columns = headers.len().saturating_sub(used_cols.len());

        let missing = meta.missing.clone().unwrap_or_default();
        let mut coords: Vec<Vec<f64>> = vec![Vec::new(); meta.axes.len()];
        let mut values = Vec::new();
        let mut sigmas: Option<Vec<f64>> = unc_idx.as_ref().map(|_| Vec::new());
        let mut supports: Option<Vec<f64>> = sup_idx.as_ref().map(|_| Vec::new());
        let mut states = Vec::new();
        let mut dup_map: BTreeMap<Vec<u64>, u64> = BTreeMap::new();

        for (row_idx, rec) in rdr.records().enumerate() {
            let rec = rec.map_err(|e| {
                Error::new(
                    ErrorCode::EDatasetUnparsable,
                    format!("CSV row {row_idx}: {e}"),
                )
            })?;
            let mut row_coords = Vec::with_capacity(axis_cols.len());
            for (a_i, (c_i, c_name)) in axis_cols.iter().enumerate() {
                let v = parse_cell(rec.get(*c_i).unwrap_or(""), &missing, row_idx, c_name)?;
                coords[a_i].push(v);
                row_coords.push(v);
            }
            let val = parse_cell(
                rec.get(val_idx).unwrap_or(""),
                &missing,
                row_idx,
                &meta.channels.value.column,
            )?;
            values.push(val);

            if let (Some((u_i, u_name)), Some(sv)) = (&unc_idx, &mut sigmas) {
                let u = parse_cell(rec.get(*u_i).unwrap_or(""), &missing, row_idx, u_name)?;
                sv.push(u);
            }
            if let (Some((s_i, s_name)), Some(sp)) = (&sup_idx, &mut supports) {
                let s = parse_cell(rec.get(*s_i).unwrap_or(""), &missing, row_idx, s_name)?;
                sp.push(s);
            }

            let below = meta
                .below_detection
                .as_ref()
                .map(|b| (b.threshold, b.rule.as_str()));
            let st = classify_sample(&row_coords, val, below);
            states.push(st);

            let key: Vec<u64> = row_coords.iter().map(|&c| norm_bits(c)).collect();
            *dup_map.entry(key).or_insert(0) += 1;
        }

        let duplicate_count: u64 = dup_map.values().map(|&c| c.saturating_sub(1)).sum();
        let rows = values.len();
        let axes = AxisSet {
            axes: meta
                .axes
                .iter()
                .map(|a| Axis {
                    name: a.name.clone(),
                    unit: a.unit.clone(),
                    role: AxisRole::Unused,
                })
                .collect(),
        };

        Ok(Self {
            meta,
            store: Store::Columns(ColumnStore {
                rows,
                shape: vec![rows],
                coords,
                value: values,
                sigma: sigmas,
                support: supports,
            }),
            axes,
            states,
            duplicate_count,
            extra_columns,
            metadata_sha256,
        })
    }

    fn load_parquet(meta: DatasetMeta, metadata_sha256: String, data_path: &Path) -> Result<Self> {
        use parquet::file::reader::{FileReader, SerializedFileReader};
        use parquet::record::Field;

        let file = File::open(data_path)
            .map_err(|e| Error::new(ErrorCode::EDatasetUnreadable, format!("open failed: {e}")))?;
        let reader = SerializedFileReader::new(file).map_err(|e| {
            Error::new(ErrorCode::EDatasetUnparsable, format!("parquet error: {e}"))
        })?;
        let schema = reader.metadata().file_metadata().schema_descr();
        let headers: Vec<String> = (0..schema.num_columns())
            .map(|i| schema.column(i).name().to_string())
            .collect();

        let col_idx = |name: &str| -> Result<usize> {
            headers.iter().position(|h| h == name).ok_or_else(|| {
                Error::new(
                    ErrorCode::EMetadataFieldsMissing,
                    format!("declared column '{name}' not found in Parquet"),
                )
                .with_field("column", name.to_string())
            })
        };

        let mut axis_cols = Vec::with_capacity(meta.axes.len());
        let mut used_cols = std::collections::BTreeSet::new();
        for ax in &meta.axes {
            let c = ax.column.as_deref().unwrap_or("");
            let idx = col_idx(c)?;
            axis_cols.push((idx, c.to_string()));
            used_cols.insert(idx);
        }
        let val_idx = col_idx(&meta.channels.value.column)?;
        used_cols.insert(val_idx);
        let unc_idx = match &meta.channels.uncertainty {
            Some(u) => {
                let idx = col_idx(&u.column)?;
                used_cols.insert(idx);
                Some(idx)
            }
            None => None,
        };
        let sup_idx = match &meta.channels.support {
            Some(s) => {
                let idx = col_idx(&s.column)?;
                used_cols.insert(idx);
                Some(idx)
            }
            None => None,
        };
        let extra_columns = headers.len().saturating_sub(used_cols.len());

        let field_to_f64 = |f: &Field, col: &str| -> Result<f64> {
            match f {
                Field::Double(v) => Ok(*v),
                Field::Float(v) => Ok(*v as f64),
                Field::Long(v) => Ok(*v as f64),
                Field::Int(v) => Ok(*v as f64),
                Field::UInt(v) => Ok(*v as f64),
                Field::UShort(v) => Ok(*v as f64),
                Field::Null => Ok(f64::NAN),
                _ => Err(Error::new(
                    ErrorCode::EDatasetUnsupportedSubset,
                    format!("non-numeric Parquet type in column '{col}'"),
                )),
            }
        };

        let mut coords: Vec<Vec<f64>> = vec![Vec::new(); meta.axes.len()];
        let mut values = Vec::new();
        let mut sigmas: Option<Vec<f64>> = unc_idx.map(|_| Vec::new());
        let mut supports: Option<Vec<f64>> = sup_idx.map(|_| Vec::new());
        let mut states = Vec::new();
        let mut dup_map: BTreeMap<Vec<u64>, u64> = BTreeMap::new();

        let iter = reader.get_row_iter(None).map_err(|e| {
            Error::new(
                ErrorCode::EDatasetUnparsable,
                format!("parquet row iter: {e}"),
            )
        })?;
        for rec_res in iter {
            let rec = rec_res.map_err(|e| {
                Error::new(ErrorCode::EDatasetUnparsable, format!("parquet row: {e}"))
            })?;
            let fields: Vec<(&String, &Field)> = rec.get_column_iter().collect();
            let mut row_coords = Vec::with_capacity(axis_cols.len());
            for (a_i, (c_i, c_name)) in axis_cols.iter().enumerate() {
                let v = field_to_f64(fields[*c_i].1, c_name)?;
                coords[a_i].push(v);
                row_coords.push(v);
            }
            let val = field_to_f64(fields[val_idx].1, &meta.channels.value.column)?;
            values.push(val);
            if let (Some(u_i), Some(sv)) = (unc_idx, &mut sigmas) {
                sv.push(field_to_f64(fields[u_i].1, "uncertainty")?);
            }
            if let (Some(s_i), Some(sp)) = (sup_idx, &mut supports) {
                sp.push(field_to_f64(fields[s_i].1, "support")?);
            }
            let below = meta
                .below_detection
                .as_ref()
                .map(|b| (b.threshold, b.rule.as_str()));
            states.push(classify_sample(&row_coords, val, below));
            let key: Vec<u64> = row_coords.iter().map(|&c| norm_bits(c)).collect();
            *dup_map.entry(key).or_insert(0) += 1;
        }

        let duplicate_count: u64 = dup_map.values().map(|&c| c.saturating_sub(1)).sum();
        let rows = values.len();
        let axes = AxisSet {
            axes: meta
                .axes
                .iter()
                .map(|a| Axis {
                    name: a.name.clone(),
                    unit: a.unit.clone(),
                    role: AxisRole::Unused,
                })
                .collect(),
        };

        Ok(Self {
            meta,
            store: Store::Columns(ColumnStore {
                rows,
                shape: vec![rows],
                coords,
                value: values,
                sigma: sigmas,
                support: supports,
            }),
            axes,
            states,
            duplicate_count,
            extra_columns,
            metadata_sha256,
        })
    }

    fn load_npy(meta: DatasetMeta, metadata_sha256: String, data_path: &Path) -> Result<Self> {
        let bytes = std::fs::read(data_path)
            .map_err(|e| Error::new(ErrorCode::EDatasetUnreadable, format!("open failed: {e}")))?;
        let npy = npyz::NpyFile::new(&bytes[..])
            .map_err(|e| Error::new(ErrorCode::EDatasetUnparsable, format!("npy error: {e}")))?;
        let shape: Vec<usize> = npy.shape().iter().map(|&d| d as usize).collect();
        let declared: Vec<usize> = meta.axes.iter().filter_map(|a| a.size).collect();
        if shape != declared {
            return Err(Error::new(
                ErrorCode::EAxisSize,
                format!("npy shape {shape:?} disagrees with declared {declared:?}"),
            ));
        }
        let data: Vec<f64> = npy.into_vec::<f64>().map_err(|e| {
            Error::new(
                ErrorCode::EDatasetUnsupportedSubset,
                format!("npy dtype: {e}"),
            )
        })?;
        let states_u8: Vec<u8> = data
            .iter()
            .map(|&v| if v.is_finite() { 0 } else { 1 })
            .collect();
        let states: Vec<SampleState> = data
            .iter()
            .map(|&v| {
                if v.is_nan() {
                    SampleState::Missing
                } else if v.is_infinite() {
                    SampleState::NonFinite
                } else {
                    SampleState::Drawn
                }
            })
            .collect();
        let grid = Grid::new(shape, data, states_u8)?;
        let axes = AxisSet {
            axes: meta
                .axes
                .iter()
                .map(|a| Axis {
                    name: a.name.clone(),
                    unit: a.unit.clone(),
                    role: AxisRole::Unused,
                })
                .collect(),
        };
        Ok(Self {
            meta,
            store: Store::Grid(grid),
            axes,
            states,
            duplicate_count: 0,
            extra_columns: 0,
            metadata_sha256,
        })
    }

    fn load_ply(meta: DatasetMeta, metadata_sha256: String, data_path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(data_path)
            .map_err(|e| Error::new(ErrorCode::EDatasetUnreadable, format!("open failed: {e}")))?;
        let mut lines = text.lines();
        let mut vertex_count = 0usize;
        let mut props: Vec<String> = Vec::new();
        let mut in_vertex = false;
        for line in lines.by_ref() {
            let t = line.trim();
            if t.starts_with("format binary_big_endian") {
                return Err(Error::new(
                    ErrorCode::EDatasetUnsupportedSubset,
                    "binary_big_endian PLY is unsupported",
                ));
            } else if let Some(rest) = t.strip_prefix("element vertex ") {
                vertex_count = rest.trim().parse().unwrap_or(0);
                in_vertex = true;
            } else if t.starts_with("element ") {
                in_vertex = false;
            } else if in_vertex && let Some(rest) = t.strip_prefix("property ") {
                if let Some(name) = rest.split_whitespace().last() {
                    props.push(name.to_string());
                }
            } else if t == "end_header" {
                break;
            }
        }
        let prop_idx = |name: &str| -> Result<usize> {
            props.iter().position(|p| p == name).ok_or_else(|| {
                Error::new(
                    ErrorCode::EMetadataFieldsMissing,
                    format!("PLY property '{name}' not found"),
                )
            })
        };
        let axis_cols: Vec<usize> = meta
            .axes
            .iter()
            .map(|a| prop_idx(a.column.as_deref().unwrap_or("")))
            .collect::<Result<Vec<_>>>()?;
        let val_idx = prop_idx(&meta.channels.value.column)?;
        let mut coords: Vec<Vec<f64>> = vec![Vec::with_capacity(vertex_count); meta.axes.len()];
        let mut values = Vec::with_capacity(vertex_count);
        let mut states = Vec::with_capacity(vertex_count);
        for line in lines.take(vertex_count) {
            let toks: Vec<&str> = line.split_whitespace().collect();
            let mut rc = Vec::with_capacity(axis_cols.len());
            for (ai, &ci) in axis_cols.iter().enumerate() {
                let v: f64 = toks
                    .get(ci)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(f64::NAN);
                coords[ai].push(v);
                rc.push(v);
            }
            let val: f64 = toks
                .get(val_idx)
                .and_then(|s| s.parse().ok())
                .unwrap_or(f64::NAN);
            values.push(val);
            states.push(classify_sample(&rc, val, None));
        }
        let rows = values.len();
        let axes = AxisSet {
            axes: meta
                .axes
                .iter()
                .map(|a| Axis {
                    name: a.name.clone(),
                    unit: a.unit.clone(),
                    role: AxisRole::Unused,
                })
                .collect(),
        };
        let extra_columns = props.len().saturating_sub(meta.axes.len() + 1);
        Ok(Self {
            meta,
            store: Store::Columns(ColumnStore {
                rows,
                shape: vec![rows],
                coords,
                value: values,
                sigma: None,
                support: None,
            }),
            axes,
            states,
            duplicate_count: 0,
            extra_columns,
            metadata_sha256,
        })
    }

    pub fn rows(&self) -> usize {
        match &self.store {
            Store::Columns(c) => c.rows,
            Store::Grid(g) => g.data.len(),
        }
    }

    pub fn coord(&self, i: usize, axis: usize) -> f64 {
        match &self.store {
            Store::Columns(c) => c.coords[axis][i],
            Store::Grid(_) => f64::NAN,
        }
    }

    pub fn value(&self, i: usize) -> f64 {
        match &self.store {
            Store::Columns(c) => c.value[i],
            Store::Grid(g) => g.data[i],
        }
    }

    pub fn sigma(&self, i: usize) -> Option<f64> {
        match &self.store {
            Store::Columns(c) => c.sigma.as_ref().map(|v| v[i]),
            Store::Grid(_) => None,
        }
    }

    pub fn support(&self, i: usize) -> Option<f64> {
        match &self.store {
            Store::Columns(c) => c.support.as_ref().map(|v| v[i]),
            Store::Grid(_) => None,
        }
    }
}
