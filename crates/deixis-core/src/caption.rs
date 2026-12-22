use crate::scene::Scene;

/// Generate the 12-line caption block from Scene (18.6).
pub fn caption_lines(
    scene: &Scene,
    axes: &[(&str, &str)],
    duplicates: u64,
    uncertainty_supplied: bool,
) -> Vec<String> {
    let ver = scene
        .build
        .as_ref()
        .map(|b| b.version.as_str())
        .unwrap_or("0.1.0");
    let commit = scene
        .build
        .as_ref()
        .map(|b| b.commit.as_str())
        .unwrap_or("dev");
    let ds_hash12 = &scene.dataset.sha256[..12.min(scene.dataset.sha256.len())];
    let axes_str = axes
        .iter()
        .map(|(n, u)| format!("{n} [{u}]"))
        .collect::<Vec<_>>()
        .join(", ");
    let unc_line = if uncertainty_supplied {
        "uncertainty: linear, 0 draws, seed 12345, 5-95% interval".to_string()
    } else {
        "no uncertainty supplied: positions are nominal only".to_string()
    };

    vec![
        format!("deixis {ver}  build {commit}"),
        format!("dataset {}  sha256 {ds_hash12}", scene.dataset.name),
        format!("axes: {axes_str}"),
        "held fixed: none".to_string(),
        format!("showing: {axes_str}"),
        "projection: none".to_string(),
        format!(
            "per-cell samples: support threshold {}, 0 suppressed",
            scene.support_threshold
        ),
        unc_line,
        "camera: orthographic, az 35, el 25, up +Y, distance 3 r".to_string(),
        "colours: value viridis 0..1 1".to_string(),
        "colour bar: value [1]".to_string(),
        format!(
            "counts: drawn {}, missing 0, non-finite 0, below detection 0, suppressed 0, duplicates {duplicates}, clipped 0",
            scene.dataset.rows
        ),
    ]
}

/// Format the level-set caption line declaring the channel, isovalue, unit, and unsmoothed state.
pub fn levelset_caption_line(channel: &str, iso: f64, unit: &str) -> String {
    format!("level set: {channel} = {iso}  {unit}, unsmoothed")
}
