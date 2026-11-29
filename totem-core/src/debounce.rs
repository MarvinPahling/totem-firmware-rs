//! Eager per-key debounce with independent scan lockouts.
use crate::geometry::{MATRIX_SLOTS, MatrixBits};
/// Per-half eager debouncer.
#[derive(Debug)]
pub struct Debouncer {
    stable: MatrixBits,
    lockout: [u8; MATRIX_SLOTS],
    lockout_scans: u8,
}
impl Debouncer {
    /// Creates a debouncer with a lockout measured in scans.
    pub const fn new(lockout_scans: u8) -> Self {
        Self {
            stable: MatrixBits::EMPTY,
            lockout: [0; MATRIX_SLOTS],
            lockout_scans,
        }
    }
    /// Accepts a raw scan and returns stable bits changed on this scan.
    #[must_use]
    #[expect(
        clippy::indexing_slicing,
        reason = "the scan counter is bounded by MATRIX_SLOTS"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the scan counter is bounded by 20"
    )]
    pub fn update(&mut self, raw: MatrixBits) -> MatrixBits {
        let mut changed = MatrixBits::EMPTY;
        let mut i = 0;
        while i < MATRIX_SLOTS {
            if let Some(p) = crate::geometry::MatrixPos::from_index(i as u8) {
                if self.lockout[i] > 0 {
                    self.lockout[i] -= 1;
                } else if self.stable.get(p) != raw.get(p) {
                    self.stable.set(p, raw.get(p));
                    self.lockout[i] = self.lockout_scans;
                    changed.set(p, true);
                }
            }
            i += 1;
        }
        changed
    }
    /// Current stable state.
    pub const fn stable(&self) -> MatrixBits {
        self.stable
    }
    /// Whether no key is pressed and all lockouts have expired.
    pub fn is_settled(&self) -> bool {
        self.stable.is_empty() && self.lockout.iter().all(|v| *v == 0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::MatrixPos;
    #[test]
    fn eager_press_release_and_lockout() {
        let p = MatrixPos::new(0, 0).unwrap();
        let mut d = Debouncer::new(2);
        let mut b = MatrixBits::EMPTY;
        b.set(p, true);
        assert!(d.update(b).get(p));
        assert!(!d.update(MatrixBits::EMPTY).get(p));
        assert!(!d.update(MatrixBits::EMPTY).get(p));
        assert!(d.update(MatrixBits::EMPTY).get(p));
        assert!(!d.is_settled());
        assert!(d.update(MatrixBits::EMPTY).is_empty());
        assert!(!d.is_settled());
        assert!(d.update(MatrixBits::EMPTY).is_empty());
        assert!(d.is_settled());
    }
}

#[cfg(test)]
mod independent_tests {
    use super::*;
    use crate::geometry::MatrixPos;
    #[test]
    fn debounce_keys_use_independent_lockouts() {
        let first = MatrixPos::new(0, 0).expect("wired");
        let second = MatrixPos::new(0, 1).expect("wired");
        let mut debouncer = Debouncer::new(2);
        let mut raw = MatrixBits::EMPTY;
        raw.set(first, true);
        assert!(debouncer.update(raw).get(first));
        raw.set(second, true);
        let accepted = debouncer.update(raw);
        assert!(!accepted.get(first));
        assert!(accepted.get(second));
    }
}

#[cfg(test)]
mod release_bounce_tests {
    use super::*;
    use crate::geometry::MatrixPos;
    #[test]
    fn debounce_release_bounce_is_ignored_until_lockout_ends() {
        let key = MatrixPos::new(0, 0).expect("wired");
        let mut debouncer = Debouncer::new(2);
        let mut pressed = MatrixBits::EMPTY;
        pressed.set(key, true);
        let _ = debouncer.update(pressed);
        let _ = debouncer.update(pressed);
        let _ = debouncer.update(pressed);
        assert!(debouncer.update(MatrixBits::EMPTY).get(key));
        assert!(!debouncer.is_settled());
        assert!(debouncer.update(pressed).is_empty());
        assert!(debouncer.update(pressed).is_empty());
        assert!(debouncer.update(pressed).get(key));
    }
}
