use serde::{Deserialize, Serialize};

/// Axis role (11.3): exhaustive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxisRole {
    Shown,
    Held,
    Reduced,
    Unused,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Axis {
    pub name: String,
    pub unit: String,
    pub role: AxisRole,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AxisSet {
    pub axes: Vec<Axis>,
}
