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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<SceneBuild>,
    pub identity_sha256: Option<String>,
    pub dataset: SceneDataset,
    pub support_threshold: u32,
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
        };
        let b1 = scene.to_canonical_bytes().unwrap();
        let b2 = scene.to_canonical_bytes().unwrap();
        assert_eq!(b1, b2);
        assert!(b1.ends_with(b"\n"));
        let s = std::str::from_utf8(&b1).unwrap();
        assert!(s.starts_with("{\"dataset\":"));
    }
}
