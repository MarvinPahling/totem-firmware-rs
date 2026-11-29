//! Matrix positions and the physical 38-key layout.
use crate::{engine::KeyEvent, time::Millis};
/// Number of matrix rows.
pub const ROWS: u8 = 4;
/// Number of matrix columns.
pub const COLS: u8 = 5;
/// Number of matrix positions.
pub const MATRIX_SLOTS: usize = 20;
/// Number of switches on one half.
pub const KEYS_PER_HALF: usize = 19;
/// Number of physical switches across both halves.
pub const KEY_COUNT: usize = 38;
/// Physical half.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// Left physical half.
    Left,
    /// Right physical half.
    Right,
}
/// Valid switch position in the 4 by 5 matrix.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatrixPos {
    row: u8,
    col: u8,
}
impl MatrixPos {
    /// Validates a matrix coordinate and rejects the unwired position.
    pub const fn new(row: u8, col: u8) -> Option<Self> {
        if row < 4 && col < 5 && !(row == 3 && col == 1) {
            Some(Self { row, col })
        } else {
            None
        }
    }
    /// Returns the row coordinate.
    pub const fn row(self) -> u8 {
        self.row
    }
    /// Returns the column coordinate.
    pub const fn col(self) -> u8 {
        self.col
    }
    /// Returns the row-major matrix index.
    pub const fn index(self) -> u8 {
        self.row * 5 + self.col
    }
    /// Converts a row-major matrix index to a wired position.
    pub const fn from_index(index: u8) -> Option<Self> {
        Self::new(index / 5, index % 5)
    }
}
/// Bitset of physical switches; absent and out-of-range bits are cleared.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MatrixBits(u32);
impl MatrixBits {
    /// Empty matrix state.
    pub const EMPTY: Self = Self(0);
    /// Bit mask of all wired switch positions.
    pub const SWITCH_MASK: u32 = 0x000F_FFFF & !(1 << 16);
    /// Masks an integer into the set of wired matrix bits.
    pub const fn from_raw(v: u32) -> Self {
        Self(v & Self::SWITCH_MASK)
    }
    /// Returns the underlying matrix bits.
    pub const fn raw(self) -> u32 {
        self.0
    }
    /// Checks whether a matrix position is pressed.
    pub const fn get(self, pos: MatrixPos) -> bool {
        self.0 & (1 << pos.index()) != 0
    }
    /// Sets or clears a wired matrix position.
    pub fn set(&mut self, pos: MatrixPos, on: bool) {
        let bit = 1u32 << pos.index();
        self.0 = if on { self.0 | bit } else { self.0 & !bit };
    }
    /// Returns true when no switch is pressed.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    /// Iterates over pressed positions in ascending matrix order.
    pub fn iter(self) -> impl Iterator<Item = MatrixPos> {
        (0..20).filter_map(move |i| {
            if self.0 & (1 << i) != 0 {
                MatrixPos::from_index(i)
            } else {
                None
            }
        })
    }
}
/// Index in the physical 38-key layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct KeyIndex(u8);
impl KeyIndex {
    /// First key index, used to initialize fixed arrays.
    pub const ZERO: Self = Self(0);
    /// Checks a physical key index.
    pub const fn new(i: u8) -> Option<Self> {
        if i < 38 { Some(Self(i)) } else { None }
    }
    /// Returns the numeric key index.
    pub const fn get(self) -> u8 {
        self.0
    }
    /// Returns the half containing this key.
    #[expect(
        clippy::indexing_slicing,
        reason = "validated KeyIndex is below the fixed layout length"
    )]
    pub const fn side(self) -> Side {
        LAYOUT[self.0 as usize].0
    }
    /// Returns this key's matrix position.
    #[expect(
        clippy::indexing_slicing,
        reason = "validated KeyIndex is below the fixed layout length"
    )]
    pub const fn matrix_pos(self) -> MatrixPos {
        let (_, r, c) = LAYOUT[self.0 as usize];
        match MatrixPos::new(r, c) {
            Some(pos) => pos,
            None => MatrixPos { row: 0, col: 0 },
        }
    }
    /// Finds a key index from a half and matrix position.
    #[expect(
        clippy::indexing_slicing,
        reason = "MatrixPos and Side select a validated inverse-table entry"
    )]
    pub const fn from_matrix(side: Side, pos: MatrixPos) -> Self {
        let side_offset = if matches!(side, Side::Left) { 0 } else { 20 };
        Self(INVERSE_LAYOUT[side_offset + pos.index() as usize])
    }
}
/// ZMK-order matrix mapping (left half).
pub const LAYOUT: [(Side, u8, u8); KEY_COUNT] = make_layout();
const fn make_layout() -> [(Side, u8, u8); KEY_COUNT] {
    make_full()
}
const INVERSE_LAYOUT: [u8; 40] = make_inverse();
#[expect(
    clippy::indexing_slicing,
    reason = "layout entries and matrix positions are validated constants"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the table holds only 38 key indices"
)]
const fn make_inverse() -> [u8; 40] {
    let mut inverse = [0; 40];
    let mut key = 0;
    while key < KEY_COUNT {
        let (side, row, col) = LAYOUT[key];
        let side_offset = if matches!(side, Side::Left) { 0 } else { 20 };
        inverse[side_offset + (row * 5 + col) as usize] = key as u8;
        key += 1;
    }
    inverse
}
#[expect(
    clippy::indexing_slicing,
    reason = "the loop counter is bounded by the fixed table length"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the loop only produces columns below five"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "short tuple names mirror the compact layout definition"
)]
const fn make_full() -> [(Side, u8, u8); KEY_COUNT] {
    let mut a = [(Side::Left, 0, 0); 38];
    let mut i = 0;
    while i < 38 {
        let (s, r, c) = if i < 5 {
            (Side::Left, 0, i as u8)
        } else if i < 10 {
            (Side::Right, 0, 9 - i as u8)
        } else if i < 15 {
            (Side::Left, 1, (i - 10) as u8)
        } else if i < 20 {
            (Side::Right, 1, (19 - i) as u8)
        } else if i == 20 {
            (Side::Left, 3, 0)
        } else if i < 26 {
            (Side::Left, 2, (i - 21) as u8)
        } else if i < 31 {
            (Side::Right, 2, (30 - i) as u8)
        } else if i == 31 {
            (Side::Right, 3, 0)
        } else if i < 35 {
            (Side::Left, 3, (i - 30) as u8)
        } else {
            (Side::Right, 3, (39 - i) as u8)
        };
        a[i] = (s, r, c);
        i += 1;
    }
    a
}
/// Key transitions in ascending matrix index.
pub fn diff_events(
    side: Side,
    old: MatrixBits,
    new: MatrixBits,
    at: Millis,
) -> impl Iterator<Item = KeyEvent> {
    (0..20).filter_map(move |i| {
        let pos = MatrixPos::from_index(i)?;
        let before = old.get(pos);
        let after = new.get(pos);
        if before == after {
            None
        } else {
            let key = KeyIndex::from_matrix(side, pos);
            Some(KeyEvent {
                key,
                pressed: after,
                at,
            })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the test iterates exactly 38 entries"
    )]
    fn layout_and_inverse_cover_all_keys() {
        for (i, (side, row, col)) in LAYOUT.iter().enumerate() {
            let pos = MatrixPos::new(*row, *col).expect("layout position is wired");
            let key = KeyIndex::new(i as u8).expect("layout index is in range");
            assert_eq!(KeyIndex::from_matrix(*side, pos), key);
            assert_eq!(key.matrix_pos(), pos);
            assert_eq!(key.side(), *side);
        }
        assert!(MatrixPos::new(3, 1).is_none());
        assert!(MatrixPos::from_index(16).is_none());
    }
    #[test]
    fn matrix_bits_mask_reserved_positions() {
        assert_eq!(
            MatrixBits::from_raw(u32::MAX).raw(),
            MatrixBits::SWITCH_MASK
        );
    }

    #[test]
    fn diff_events_preserve_matrix_order_for_press_and_release_on_both_sides() {
        let old = MatrixBits::EMPTY;
        let new = MatrixBits::from_raw((1 << 4) | 1 | (1 << 16));
        let events: Vec<_> = diff_events(Side::Right, old, new, Millis(9)).collect();
        assert_eq!(
            events,
            [
                KeyEvent {
                    key: KeyIndex::new(9).expect("valid key"),
                    pressed: true,
                    at: Millis(9)
                },
                KeyEvent {
                    key: KeyIndex::new(5).expect("valid key"),
                    pressed: true,
                    at: Millis(9)
                },
            ]
        );

        let releases: Vec<_> = diff_events(Side::Left, new, old, Millis(10)).collect();
        assert_eq!(
            releases,
            [
                KeyEvent {
                    key: KeyIndex::new(0).expect("valid key"),
                    pressed: false,
                    at: Millis(10)
                },
                KeyEvent {
                    key: KeyIndex::new(4).expect("valid key"),
                    pressed: false,
                    at: Millis(10)
                },
            ]
        );
        let left_presses: Vec<_> = diff_events(Side::Left, old, new, Millis(11)).collect();
        assert_eq!(
            left_presses
                .iter()
                .map(|event| event.key.get())
                .collect::<Vec<_>>(),
            [0, 4]
        );
        let right_releases: Vec<_> = diff_events(Side::Right, new, old, Millis(12)).collect();
        assert_eq!(
            right_releases
                .iter()
                .map(|event| (event.key.get(), event.pressed))
                .collect::<Vec<_>>(),
            [(9, false), (5, false)]
        );
    }
}
