/// CellState (11.4): Drawn, Empty, Suppressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CellState {
    Drawn = 0,
    Empty = 1,
    Suppressed = 4,
}

#[cfg(test)]
mod tests {
    use super::CellState;

    #[test]
    fn discriminants_match_spec() {
        assert_eq!(CellState::Drawn as u8, 0);
        assert_eq!(CellState::Empty as u8, 1);
        assert_eq!(CellState::Suppressed as u8, 4);
    }
}
