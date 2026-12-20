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
    #[serde(default)]
    pub axes: Vec<serde_json::Value>,
    #[serde(default)]
    pub held_fixed: Vec<serde_json::Value>,
    #[serde(default)]
    pub operations: Vec<serde_json::Value>,
    #[serde(default)]
    pub reduction: Option<serde_json::Value>,
    pub support_threshold: u32,
    #[serde(default)]
    pub cell_counts: serde_json::Value,
    #[serde(default)]
    pub duplicates: serde_json::Value,
    #[serde(default)]
    pub levelset: Option<serde_json::Value>,
    #[serde(default)]
    pub channels: Vec<serde_json::Value>,
    #[serde(default)]
    pub panels: Option<serde_json::Value>,
    #[serde(default)]
    pub camera: serde_json::Value,
    #[serde(default)]
    pub axis_map: serde_json::Value,
    #[serde(default)]
    pub lighting: serde_json::Value,
    #[serde(default)]
    pub contours: Vec<serde_json::Value>,
    #[serde(default)]
    pub caption: serde_json::Value,
    #[serde(default)]
    pub viewport: serde_json::Value,
    #[serde(default)]
    pub counts: serde_json::Value,
    #[serde(default)]
    pub uncertainty: Option<serde_json::Value>,
    #[serde(default)]
    pub arrays: serde_json::Value,
    #[serde(default)]
    pub image_chunks: serde_json::Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub search_path: Vec<SelectionStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure_family: Option<FigureFamily>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub null_result: Option<DeclaredNullResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_provenance: Option<UpstreamProvenance>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stochastic: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stochastic_declared_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prng_seed: Option<u64>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            format: SCENE_FORMAT.to_string(),
            build: None,
            identity_sha256: None,
            dataset: SceneDataset {
                name: String::new(),
                sha256: String::new(),
                metadata_sha256: String::new(),
                kind: String::new(),
                format: String::new(),
                rows: 0,
                shape: Vec::new(),
            },
            axes: Vec::new(),
            held_fixed: Vec::new(),
            operations: Vec::new(),
            reduction: None,
            support_threshold: 1,
            cell_counts: serde_json::Value::Null,
            duplicates: serde_json::Value::Null,
            levelset: None,
            channels: Vec::new(),
            panels: None,
            camera: serde_json::Value::Null,
            axis_map: serde_json::Value::Null,
            lighting: serde_json::Value::Null,
            contours: Vec::new(),
            caption: serde_json::Value::Null,
            viewport: serde_json::Value::Null,
            counts: serde_json::Value::Null,
            uncertainty: None,
            arrays: serde_json::Value::Null,
            image_chunks: serde_json::Value::Null,
            search_path: Vec::new(),
            figure_family: None,
            null_result: None,
            upstream_provenance: None,
            stochastic: false,
            stochastic_declared_by: None,
            prng_seed: None,
        }
    }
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

    fn seed_declaration(&self) -> Result<String> {
        match (
            self.stochastic,
            self.prng_seed,
            self.stochastic_declared_by.as_deref(),
        ) {
            (true, None, Some(who)) => Err(Error::new(
                ErrorCode::EVerifySceneMismatch,
                format!("refused: scene declared stochastic by '{who}' without prng_seed"),
            )),
            (true, None, None) => Err(Error::new(
                ErrorCode::EVerifySceneMismatch,
                "refused: scene declared stochastic without prng_seed (declarer not recorded)",
            )),
            (_, Some(s), Some(who)) => Ok(format!("seed={s:#x} (declared by {who})")),
            (_, Some(s), None) => Ok(format!("seed={s:#x} (declarer not recorded)")),
            (false, None, Some(who)) => {
                Ok(format!("deterministic (declared non-stochastic by {who})"))
            }
            (false, None, None) => {
                Ok("deterministic (declared non-stochastic, declarer not recorded)".to_string())
            }
        }
    }

    /// Export provenance graph in Graphviz DOT format (#287) with intermediate operation nodes.
    pub fn to_dot(&self) -> Result<String> {
        let id = self
            .identity_sha256
            .as_deref()
            .map(|s| &s[..8.min(s.len())])
            .unwrap_or("none");
        let seed_lbl = self.seed_declaration()?;
        let mut out = format!(
            "digraph deixis_provenance {{\n  dataset [label=\"dataset: {} ({} rows)\"];\n",
            self.dataset.name, self.dataset.rows
        );
        let mut prev = "dataset".to_string();
        for (i, step) in self.search_path.iter().enumerate() {
            let node = format!("op_{i}");
            let holds_str = if step.holds.is_empty() {
                "none".to_string()
            } else {
                step.holds
                    .iter()
                    .map(|(a, v)| format!("{a}={v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let iso_str = step
                .isovalue
                .map(|v| format!(", iso={v}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "  {node} [label=\"hold/derive: {holds_str}{iso_str} (chosen_by={:?})\"];\n  {prev} -> {node};\n",
                step.chosen_by
            ));
            prev = node;
        }
        out.push_str(&format!(
            "  support [label=\"filter: support >= {}\"];\n  {prev} -> support;\n",
            self.support_threshold
        ));
        out.push_str(&format!(
            "  scene [label=\"scene {id}\\n{seed_lbl}\\ncollapsed from {} evaluated views\"];\n  support -> scene;\n}}\n",
            self.search_path.len()
        ));
        Ok(out)
    }

    /// Export provenance graph in Mermaid flowchart format (#287) with intermediate operation nodes.
    pub fn to_mermaid(&self) -> Result<String> {
        let id = self
            .identity_sha256
            .as_deref()
            .map(|s| &s[..8.min(s.len())])
            .unwrap_or("none");
        let seed_lbl = self.seed_declaration()?;
        let mut out = format!(
            "flowchart LR\n  dataset[\"dataset: {} ({} rows)\"]\n",
            self.dataset.name, self.dataset.rows
        );
        let mut prev = "dataset".to_string();
        for (i, step) in self.search_path.iter().enumerate() {
            let node = format!("op_{i}");
            let holds_str = if step.holds.is_empty() {
                "none".to_string()
            } else {
                step.holds
                    .iter()
                    .map(|(a, v)| format!("{a}={v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            out.push_str(&format!(
                "  {prev} --> {node}[\"hold/derive: {holds_str} (chosen_by={:?})\"]\n",
                step.chosen_by
            ));
            prev = node;
        }
        out.push_str(&format!(
            "  {prev} --> support[\"filter: support >= {}\"]\n",
            self.support_threshold
        ));
        out.push_str(&format!(
            "  support --> scene[\"scene {id} | {seed_lbl} | collapsed from {} evaluated views\"]\n",
            self.search_path.len()
        ));
        Ok(out)
    }

    /// Generate a BibTeX `@dataset` citation snippet with SHA-256 and tool version (#293).
    pub fn to_bibtex(&self) -> String {
        let id = self.identity_sha256.as_deref().unwrap_or("uncomputed");
        let short = &id[..8.min(id.len())];
        format!(
            "@dataset{{deixis_{short},\n  title = {{{}}},\n  note = {{deixis scene_sha256={id}, dataset_sha256={}}},\n  howpublished = {{Deixis v{}}}\n}}\n",
            self.dataset.name,
            self.dataset.sha256,
            env!("CARGO_PKG_VERSION")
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
            stochastic: true,
            stochastic_declared_by: Some("unit_test".into()),
            prng_seed: Some(0xDEAD_BEEF_CAFE_BABE),
            ..Default::default()
        };
        let b1 = scene.to_canonical_bytes().unwrap();
        let b2 = scene.to_canonical_bytes().unwrap();
        assert_eq!(b1, b2);
        assert!(b1.ends_with(b"\n"));
        let decoded = Scene::from_bytes(&b1).unwrap();
        assert_eq!(decoded.prng_seed, Some(0xDEAD_BEEF_CAFE_BABE));

        let mut scene_other_seed = scene.clone();
        scene_other_seed.prng_seed = Some(0x1234_5678_9ABC_DEF0);
        let b3 = scene_other_seed.to_canonical_bytes().unwrap();
        assert_ne!(crate::hash::sha256_hex(&b1), crate::hash::sha256_hex(&b3));

        let mut seedless_stochastic = scene;
        seedless_stochastic.prng_seed = None;
        assert!(seedless_stochastic.to_dot().is_err());
        assert!(seedless_stochastic.to_mermaid().is_err());
        let s = std::str::from_utf8(&b1).unwrap();
        assert!(s.starts_with("{\"arrays\":"));
    }

    #[test]
    fn offline_guarantee_no_network_crates_in_deixis_core() {
        let cargo_toml = include_str!("../Cargo.toml");
        for forbidden in ["reqwest", "ureq", "hyper", "tokio-tungstenite"] {
            assert!(
                !cargo_toml.contains(forbidden),
                "unexpected network dep: {forbidden}"
            );
        }
    }
}
