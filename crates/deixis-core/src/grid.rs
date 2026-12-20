use crate::error::{Error, ErrorCode, Result};

/// Flat Vec<f64> with explicit shape and C-order strides (8.3, 11.1).
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub shape: Vec<usize>,
    pub strides: Vec<usize>,
    pub data: Vec<f64>,
    pub states: Vec<u8>,
}

impl Grid {
    pub fn new(shape: Vec<usize>, data: Vec<f64>, states: Vec<u8>) -> Result<Self> {
        let expected: usize = shape.iter().copied().product();
        if data.len() != expected || states.len() != expected {
            return Err(Error::new(
                ErrorCode::EAxisSize,
                "grid data length disagrees with declared shape",
            ));
        }
        let mut strides = vec![1usize; shape.len()];
        for i in (0..shape.len().saturating_sub(1)).rev() {
            strides[i] = strides[i + 1] * shape[i + 1];
        }
        Ok(Self {
            shape,
            strides,
            data,
            states,
        })
    }

    pub fn flat_index(&self, coords: &[usize]) -> usize {
        coords
            .iter()
            .zip(self.strides.iter())
            .map(|(c, s)| c * s)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::Grid;

    #[test]
    fn c_order_strides_and_size_check() {
        let g = Grid::new(vec![2, 3], vec![0.0; 6], vec![0; 6]).unwrap();
        assert_eq!(g.strides, vec![3, 1]);
        assert_eq!(g.flat_index(&[1, 2]), 5);
        assert!(Grid::new(vec![2, 3], vec![0.0; 5], vec![0; 5]).is_err());
    }
}
