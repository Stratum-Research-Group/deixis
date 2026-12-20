#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CvdKind {
    Deuteranopia,
    Protanopia,
}

/// Vienot 1999 CVD simulation in sRGB (17.4).
pub fn cvd_simulate(rgb: [u8; 3], kind: CvdKind) -> [u8; 3] {
    let r = rgb[0] as f64;
    let g = rgb[1] as f64;
    let b = rgb[2] as f64;
    let (nr, ng, nb) = match kind {
        CvdKind::Deuteranopia => (
            0.625 * r + 0.375 * g,
            0.700 * r + 0.300 * g,
            0.000 * r + 0.300 * g + 0.700 * b,
        ),
        CvdKind::Protanopia => (
            0.567 * r + 0.433 * g,
            0.558 * r + 0.442 * g,
            0.000 * r + 0.242 * g + 0.758 * b,
        ),
    };
    [
        nr.round().clamp(0.0, 255.0) as u8,
        ng.round().clamp(0.0, 255.0) as u8,
        nb.round().clamp(0.0, 255.0) as u8,
    ]
}

/// Mean Euclidean RGB distance across 16-step quantiles under CVD simulation.
pub fn cvd_separability(table: &[[u8; 3]; 256], kind: CvdKind) -> f64 {
    let mut sum = 0.0_f64;
    let steps = 16;
    for k in 0..steps {
        let a = cvd_simulate(table[k * 16], kind);
        let b = cvd_simulate(table[((k + 1) * 16).min(255)], kind);
        let dr = a[0] as f64 - b[0] as f64;
        let dg = a[1] as f64 - b[1] as f64;
        let db = a[2] as f64 - b[2] as f64;
        sum += (dr * dr + dg * dg + db * db).sqrt();
    }
    sum / (steps as f64)
}
