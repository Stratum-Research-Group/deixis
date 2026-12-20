use crate::error::{Error, ErrorCode, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCENE_FORMAT: &str = "deixis.scene/1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneBuild {
    pub commit: String,
    pub version: String,
    pub rustc: String,
    pub target: String,
    pub wgpu_adapter: String,
    pub egui_version: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneDataset {
    pub name: String,
    pub sha256: String,
    pub metadata_sha256: String,
    pub kind: String,
    pub format: String,
    pub rows: u64,
    pub shape: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChosenBy {
    Hand,
    Otsu,
    Percentile,
    FixedByProtocol,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectionStep {
    pub holds: Vec<(String, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isovalue: Option<f64>,
    pub chosen_by: ChosenBy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FigureFamily {
    pub name: String,
    pub colormap: String,
    pub vmin: f64,
    pub vmax: f64,
}

impl FigureFamily {
    /// Refuse export if a family member disagrees on colormap or [vmin, vmax] (Section 1.3).
    pub fn validate_member(&self, colormap: &str, vmin: f64, vmax: f64) -> Result<()> {
        if self.colormap != colormap
            || (self.vmin - vmin).abs() > 1e-12
            || (self.vmax - vmax).abs() > 1e-12
        {
            return Err(Error::new(
                ErrorCode::EVerifySceneMismatch,
                format!(
                    "figure family '{}' mismatch: expected ({}, {}, {}), got ({}, {}, {})",
                    self.name, self.colormap, self.vmin, self.vmax, colormap, vmin, vmax
                ),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclaredNullResult {
    pub region: String,
    pub threshold: f64,
    pub chosen_by: ChosenBy,
    pub samples_examined: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "steps", rename_all = "snake_case")]
pub enum UpstreamProvenance {
    Known(Vec<String>),
    Unknown,
}

/// Resolution adequacy check (Section 1.4): features at or below 2h are unresolved.
pub fn is_feature_resolved(feature_span: f64, grid_spacing_h: f64) -> bool {
    feature_span > 2.0 * grid_spacing_h
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<SceneBuild>,
    pub identity_sha256: Option<String>,
    pub dataset: SceneDataset,
    pub support_threshold: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub search_path: Vec<SelectionStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure_family: Option<FigureFamily>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub null_result: Option<DeclaredNullResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_provenance: Option<UpstreamProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prng_seed: Option<u64>,
}

fn canonicalize_value(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (k, val) in map {
                sorted.insert(k, canonicalize_value(val));
            }
            let mut out = serde_json::Map::new();
            for (k, val) in sorted {
                out.insert(k, val);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(canonicalize_value).collect())
        }
        other => other,
    }
}

impl Scene {
    /// Canonical serialisation (12.3): sorted keys, no whitespace, trailing newline.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>> {
        let val = serde_json::to_value(self)
            .map_err(|e| Error::new(ErrorCode::EInternal, format!("scene serialize error: {e}")))?;
        let canonical = canonicalize_value(val);
        let mut bytes = serde_json::to_vec(&canonical).map_err(|e| {
            Error::new(
                ErrorCode::EInternal,
                format!("scene canonical encode error: {e}"),
            )
        })?;
        bytes.push(b'\n');
        Ok(bytes)
    }

    pub fn from_bytes(b: &[u8]) -> Result<Self> {
        serde_json::from_slice(b).map_err(|e| {
            Error::new(
                ErrorCode::EVerifySceneMismatch,
                format!("invalid scene.json: {e}"),
            )
        })
    }

    /// Export provenance graph in Graphviz DOT format (#287).
    pub fn to_dot(&self) -> String {
        let id = self
            .identity_sha256
            .as_deref()
            .map(|s| &s[..8.min(s.len())])
            .unwrap_or("none");
        let seed = self
            .prng_seed
            .map(|s| format!("{s:#x}"))
            .unwrap_or_else(|| "none".into());
        format!(
            "digraph deixis_provenance {{\n  dataset [label=\"{} ({} rows)\"];\n  scene [label=\"scene {id}\\nseed={seed}\\nviews={}\"];\n  dataset -> scene;\n}}\n",
            self.dataset.name,
            self.dataset.rows,
            self.search_path.len()
        )
    }

    /// Export provenance graph in Mermaid flowchart format (#287).
    pub fn to_mermaid(&self) -> String {
        let id = self
            .identity_sha256
            .as_deref()
            .map(|s| &s[..8.min(s.len())])
            .unwrap_or("none");
        let seed = self
            .prng_seed
            .map(|s| format!("{s:#x}"))
            .unwrap_or_else(|| "none".into());
        format!(
            "flowchart LR\n  dataset[\"{} ({} rows)\"] --> scene[\"scene {id} | seed={seed} | views={}\"]\n",
            self.dataset.name,
            self.dataset.rows,
            self.search_path.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_bytes_are_deterministic_and_sorted() {
        let scene = Scene {
            format: SCENE_FORMAT.into(),
            build: None,
            identity_sha256: None,
            dataset: SceneDataset {
                name: "a".into(),
                sha256: "0".repeat(64),
                metadata_sha256: "1".repeat(64),
                kind: "table".into(),
                format: "deixis.dataset/1".into(),
                rows: 280,
                shape: vec![280],
            },
            support_threshold: 1,
            search_path: Vec::new(),
            figure_family: None,
            null_result: None,
            upstream_provenance: None,
            prng_seed: Some(0xDEAD_BEEF_CAFE_BABE),
        };
        let b1 = scene.to_canonical_bytes().unwrap();
        let b2 = scene.to_canonical_bytes().unwrap();
        assert_eq!(b1, b2);
        assert!(b1.ends_with(b"\n"));
        let decoded = Scene::from_bytes(&b1).unwrap();
        assert_eq!(decoded.prng_seed, Some(0xDEAD_BEEF_CAFE_BABE));
        let s = std::str::from_utf8(&b1).unwrap();
        assert!(s.starts_with("{\"dataset\":"));
    }
}
