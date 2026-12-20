use crate::error::{Error, ErrorCode, Result};

/// Single cast point from f64 to GPU f32 (8.7).
pub fn to_f32(v: f64) -> Result<f32> {
    if !v.is_finite() {
        return Err(Error::new(
            ErrorCode::EInternal,
            "non-finite f64 cannot be cast to GPU f32",
        ));
    }
    let out = v as f32;
    if !out.is_finite() {
        return Err(Error::new(
            ErrorCode::EInternal,
            "f64 overflowed f32 range on cast",
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::to_f32;

    #[test]
    fn rejects_nan_and_inf() {
        assert!(to_f32(f64::NAN).is_err());
        assert!(to_f32(f64::INFINITY).is_err());
        assert_eq!(to_f32(1.5).unwrap(), 1.5_f32);
    }
}
