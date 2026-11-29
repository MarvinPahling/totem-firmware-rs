//! Wrap-safe millisecond timestamps.
/// Milliseconds since boot, wrapping after 49.7 days.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Millis(pub u32);
impl Millis {
    /// Milliseconds from `earlier` to `self`, including one wrap.
    pub const fn since(self, earlier: Self) -> u32 {
        self.0.wrapping_sub(earlier.0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_since_across_wrap_is_correct() {
        assert_eq!(Millis(2).since(Millis(u32::MAX - 2)), 5);
    }
}
