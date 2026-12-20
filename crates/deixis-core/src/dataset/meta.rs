use crate::error::{Error, ErrorCode, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DATASET_FORMAT: &str = "deixis.dataset/1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatasetKind {
    Table,
    Tensor,
    Points,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxisKind {
    Continuous,
    Discrete,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TensorCoords {
    Linear { start: f64, stop: f64 },
    Array { values: Vec<f64> },
    Index,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxisMeta {
    pub name: String,
    pub unit: String,
    pub kind: AxisKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coords: Option<TensorCoords>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValueChannelMeta {
    pub column: String,
    pub unit: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UncertaintyChannelMeta {
    pub column: String,
    pub unit: String,
    pub kind: String,
    pub independence: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupportChannelMeta {
    pub column: String,
    pub unit: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChannelsMeta {
    pub value: ValueChannelMeta,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncertainty: Option<UncertaintyChannelMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<SupportChannelMeta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissingMeta {
    pub markers: Vec<String>,
}

impl Default for MissingMeta {
    fn default() -> Self {
        Self {
            markers: vec![
                "".into(),
                "NA".into(),
                "N/A".into(),
                "nan".into(),
                "NaN".into(),
                "--".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BelowDetectionMeta {
    pub column: String,
    pub threshold: f64,
    pub rule: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuplicatesMeta {
    pub policy: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatasetMeta {
    pub format: String,
    pub kind: DatasetKind,
    pub data_file: String,
    pub sha256: String,
    pub axes: Vec<AxisMeta>,
    pub channels: ChannelsMeta,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<MissingMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below_detection: Option<BelowDetectionMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicates: Option<DuplicatesMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

fn is_valid_axis_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 32 {
        return false;
    }
    if !bytes[0].is_ascii_alphabetic() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

impl DatasetMeta {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|e| {
            Error::new(
                ErrorCode::EMetadataMissing,
                format!("failed to read metadata: {e}"),
            )
            .with_field("path", path.display().to_string())
        })?;
        let meta: Self = serde_json::from_slice(&bytes).map_err(|e| {
            Error::new(
                ErrorCode::EMetadataInvalid,
                format!("invalid metadata JSON: {e}"),
            )
            .with_field("path", path.display().to_string())
        })?;
        Ok(meta)
    }

    pub fn validate(&self, data_path: &Path) -> Result<()> {
        if self.format != DATASET_FORMAT {
            return Err(Error::new(
                ErrorCode::EMetadataInvalid,
                format!("format must be {DATASET_FORMAT}"),
            ));
        }
        if self.data_file.contains("..") {
            return Err(Error::new(
                ErrorCode::EMetadataInvalid,
                "data_file must not contain '..'",
            ));
        }
        if !data_path.exists() {
            return Err(Error::new(
                ErrorCode::EDatasetNotFound,
                "declared data_file does not exist",
            )
            .with_field("path", data_path.display().to_string()));
        }
        if self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(Error::new(
                ErrorCode::EMetadataInvalid,
                "sha256 must be 64 lowercase hex characters",
            ));
        }
        if self.axes.is_empty() {
            return Err(Error::new(
                ErrorCode::EMetadataFieldsMissing,
                "axes must have at least 1 entry",
            ));
        }
        for (idx, ax) in self.axes.iter().enumerate() {
            if !is_valid_axis_name(&ax.name) {
                return Err(Error::new(
                    ErrorCode::EMetadataInvalid,
                    format!("invalid axis name '{}'", ax.name),
                )
                .with_field("axis", ax.name.clone()));
            }
            if ax.unit.is_empty() || ax.unit.len() > 16 {
                return Err(Error::new(
                    ErrorCode::EUnitMissing,
                    format!("axes[{idx}].unit must be 1..=16 characters"),
                )
                .with_field("axis", ax.name.clone()));
            }
            match self.kind {
                DatasetKind::Table | DatasetKind::Points => {
                    if ax.column.as_deref().unwrap_or("").is_empty() {
                        return Err(Error::new(
                            ErrorCode::EMetadataFieldsMissing,
                            format!("axes[{idx}].column is required for table/points"),
                        ));
                    }
                }
                DatasetKind::Tensor => {
                    let size = ax.size.ok_or_else(|| {
                        Error::new(
                            ErrorCode::EMetadataFieldsMissing,
                            format!("axes[{idx}].size is required for tensor"),
                        )
                    })?;
                    let coords = ax.coords.as_ref().ok_or_else(|| {
                        Error::new(
                            ErrorCode::EMetadataFieldsMissing,
                            format!("axes[{idx}].coords is required for tensor"),
                        )
                    })?;
                    if let TensorCoords::Array { values } = coords {
                        if values.len() != size {
                            return Err(Error::new(
                                ErrorCode::EAxisCoords,
                                "tensor coords array length disagrees with axis size",
                            ));
                        }
                        if values
                            .windows(2)
                            .any(|w| w[1].partial_cmp(&w[0]) != Some(std::cmp::Ordering::Greater))
                        {
                            return Err(Error::new(
                                ErrorCode::EAxisCoords,
                                "tensor coords array must be strictly monotonic",
                            ));
                        }
                    }
                }
            }
        }
        if let Some(unc) = &self.channels.uncertainty
            && unc.independence == "correlated"
        {
            return Err(Error::new(
                ErrorCode::EUncertaintyCorrelatedUnsupported,
                "correlated uncertainty is unsupported in v1",
            ));
        }
        if let Some(notes) = &self.notes
            && notes.chars().count() > 500
        {
            return Err(Error::new(
                ErrorCode::EMetadataInvalid,
                "notes must be at most 500 characters",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_table_tensor_points_examples() {
        let dir = tempfile::tempdir().unwrap();
        let data_path = dir.path().join("data.bin");
        std::fs::write(&data_path, b"stub").unwrap();
        let hash = "0".repeat(64);

        let table_json = serde_json::json!({
            "format": "deixis.dataset/1",
            "kind": "table",
            "data_file": "data.bin",
            "sha256": hash,
            "axes": [
                {"name": "beta", "unit": "1", "kind": "continuous", "column": "beta"},
                {"name": "N_t", "unit": "1", "kind": "discrete", "column": "N_t"},
                {"name": "L", "unit": "1", "kind": "discrete", "column": "L"}
            ],
            "channels": {
                "value": {"column": "chi_sub", "unit": "1", "description": "susceptibility"},
                "uncertainty": {"column": "chi_err", "unit": "1", "kind": "std", "independence": "independent"},
                "support": {"column": "n_configs", "unit": "1", "kind": "count"}
            }
        });
        let table: DatasetMeta = serde_json::from_value(table_json).unwrap();
        table.validate(&data_path).unwrap();

        let tensor_json = serde_json::json!({
            "format": "deixis.dataset/1",
            "kind": "tensor",
            "data_file": "data.bin",
            "sha256": hash,
            "axes": [
                {"name": "x", "unit": "m", "kind": "continuous", "size": 64, "coords": {"kind": "linear", "start": -1.0, "stop": 1.0}},
                {"name": "y", "unit": "m", "kind": "continuous", "size": 64, "coords": {"kind": "linear", "start": -1.0, "stop": 1.0}},
                {"name": "z", "unit": "m", "kind": "continuous", "size": 64, "coords": {"kind": "linear", "start": -1.0, "stop": 1.0}}
            ],
            "channels": {
                "value": {"column": "values", "unit": "m", "description": "signed distance"},
                "uncertainty": {"column": "sigma", "unit": "m", "kind": "std", "independence": "independent"}
            }
        });
        let tensor: DatasetMeta = serde_json::from_value(tensor_json).unwrap();
        tensor.validate(&data_path).unwrap();

        let points_json = serde_json::json!({
            "format": "deixis.dataset/1",
            "kind": "points",
            "data_file": "data.bin",
            "sha256": hash,
            "axes": [
                {"name": "x", "unit": "m", "kind": "continuous", "column": "x"},
                {"name": "y", "unit": "m", "kind": "continuous", "column": "y"},
                {"name": "z", "unit": "m", "kind": "continuous", "column": "z"}
            ],
            "channels": {
                "value": {"column": "rho", "unit": "kg m^-3", "description": "density"}
            }
        });
        let points: DatasetMeta = serde_json::from_value(points_json).unwrap();
        points.validate(&data_path).unwrap();
    }
}
