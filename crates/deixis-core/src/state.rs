/// SampleState (11.2): Drawn, Missing, NonFinite, BelowDetection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SampleState {
    Drawn = 0,
    Missing = 1,
    NonFinite = 2,
    BelowDetection = 3,
}

#[cfg(test)]
mod tests {
    use super::SampleState;

    #[test]
    fn discriminants_match_spec() {
        assert_eq!(SampleState::Drawn as u8, 0);
        assert_eq!(SampleState::Missing as u8, 1);
        assert_eq!(SampleState::NonFinite as u8, 2);
        assert_eq!(SampleState::BelowDetection as u8, 3);
    }
}
