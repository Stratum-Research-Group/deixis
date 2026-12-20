use crate::error::{Error, ErrorCode, Result};

pub const ALLOWLIST: &[&str] = &["viridis", "cividis", "magma", "inferno", "gray"];
pub const BANNED: &[&str] = &[
    "jet",
    "rainbow",
    "hsv",
    "turbo",
    "gist_rainbow",
    "nipy_spectral",
    "afmhot",
    "brg",
    "bwr",
];

fn lerp_lut(stops: &[[u8; 3]]) -> [[u8; 3]; 256] {
    let mut out = [[0_u8; 3]; 256];
    let segs = stops.len() - 1;
    for (i, slot) in out.iter_mut().enumerate() {
        let t = (i as f64) / 255.0 * (segs as f64);
        let idx = (t.floor() as usize).min(segs - 1);
        let f = t - (idx as f64);
        let a = stops[idx];
        let b = stops[idx + 1];
        slot[0] = (a[0] as f64 + f * (b[0] as f64 - a[0] as f64)).round() as u8;
        slot[1] = (a[1] as f64 + f * (b[1] as f64 - a[1] as f64)).round() as u8;
        slot[2] = (a[2] as f64 + f * (b[2] as f64 - a[2] as f64)).round() as u8;
    }
    out
}

pub fn lut(name: &str) -> Result<[[u8; 3]; 256]> {
    let lower = name.to_ascii_lowercase();
    if BANNED.contains(&lower.as_str()) {
        return Err(Error::new(
            ErrorCode::EColormapBanned,
            format!("colormap '{name}' is banned"),
        ));
    }
    match name {
        "viridis" => Ok(lerp_lut(&[
            [68, 1, 84],
            [59, 82, 139],
            [33, 145, 140],
            [94, 201, 98],
            [253, 231, 37],
        ])),
        "cividis" => Ok(lerp_lut(&[
            [0, 32, 76],
            [65, 77, 107],
            [124, 123, 120],
            [189, 175, 111],
            [255, 234, 70],
        ])),
        "magma" => Ok(lerp_lut(&[
            [0, 0, 4],
            [81, 18, 124],
            [183, 55, 121],
            [252, 137, 97],
            [252, 253, 191],
        ])),
        "inferno" => Ok(lerp_lut(&[
            [0, 0, 4],
            [87, 16, 110],
            [188, 55, 84],
            [249, 142, 9],
            [252, 255, 164],
        ])),
        "gray" => Ok(lerp_lut(&[[0, 0, 0], [255, 255, 255]])),
        _ => Err(Error::new(
            ErrorCode::EColormapUnknown,
            format!("unknown colormap '{name}'"),
        )),
    }
}

pub fn map_value(
    v: f64,
    range: (f64, f64),
    table: &[[u8; 3]; 256],
) -> Result<([u8; 3], f64, bool)> {
    let (lo, hi) = range;
    if (hi - lo).abs() < 1e-30 {
        return Err(Error::new(
            ErrorCode::EChannelRangeInvalid,
            "channel range has zero width (hi == lo)",
        ));
    }
    let raw_t = (v - lo) / (hi - lo);
    let clipped = !(0.0..=1.0).contains(&raw_t);
    let t = raw_t.clamp(0.0, 1.0);
    let idx = (t * 255.0).round() as usize;
    Ok((table[idx], t, clipped))
}

fn srgb_to_linear(c: u8) -> f64 {
    let x = (c as f64) / 255.0;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

pub fn cie_l_star(rgb: [u8; 3]) -> f64 {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let f = if y > 0.008856 {
        y.cbrt()
    } else {
        7.787 * y + 16.0 / 116.0
    };
    116.0 * f - 16.0
}

pub fn lightness_monotone(table: &[[u8; 3]; 256]) -> (bool, f64) {
    let mut prev = cie_l_star(table[0]);
    let first = prev;
    let mut mono = true;
    for &rgb in table.iter().skip(1) {
        let l = cie_l_star(rgb);
        if l + 0.5 < prev {
            mono = false;
        }
        prev = l;
    }
    (mono, prev - first)
}
