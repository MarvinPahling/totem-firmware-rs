//! Fixed-capacity layered keymaps and layer state.
use crate::{
    action::{Action, LayerId},
    geometry::{KEY_COUNT, KeyIndex},
};
/// Maximum number of layers.
pub const MAX_LAYERS: usize = 8;
/// Compile-time action table.
#[derive(Debug)]
pub struct Keymap<const L: usize> {
    layers: [[Action; KEY_COUNT]; L],
}
impl<const L: usize> Keymap<L> {
    /// Creates a keymap. L must be between one and eight.
    ///
    /// # Compile-time validation
    ///
    /// ```compile_fail
    /// use totem_core::keymap::Keymap;
    /// let _ = Keymap::<0>::new([]);
    /// ```
    ///
    /// ```compile_fail
    /// use totem_core::{action::Action, geometry::KEY_COUNT, keymap::Keymap};
    /// let _ = Keymap::<9>::new([[Action::NoOp; KEY_COUNT]; 9]);
    /// ```
    pub const fn new(layers: [[Action; KEY_COUNT]; L]) -> Self {
        const {
            assert!(L >= 1 && L <= MAX_LAYERS);
        }
        Self { layers }
    }
    /// Gets an action, returning `NoOp` for an invalid layer.
    #[expect(
        clippy::indexing_slicing,
        reason = "L is constructor-validated and KeyIndex is range-checked"
    )]
    pub const fn action(&self, layer: LayerId, key: KeyIndex) -> Action {
        if (layer.0 as usize) < L {
            self.layers[layer.0 as usize][key.get() as usize]
        } else {
            Action::NoOp
        }
    }
}
/// Counts momentary holders and records toggled layers.
#[derive(Clone, Copy, Default, Debug)]
pub struct LayerState {
    held: [u8; MAX_LAYERS],
    toggled: u8,
}
impl LayerState {
    /// Creates an empty layer state.
    pub const fn new() -> Self {
        Self {
            held: [0; MAX_LAYERS],
            toggled: 0,
        }
    }
    /// Adds one momentary holder.
    pub fn hold(&mut self, layer: LayerId) {
        if let Some(v) = self.held.get_mut(layer.0 as usize) {
            *v = v.saturating_add(1);
        }
    }
    /// Removes one momentary holder.
    pub fn release(&mut self, layer: LayerId) {
        if let Some(v) = self.held.get_mut(layer.0 as usize) {
            *v = v.saturating_sub(1);
        }
    }
    /// Toggles a layer.
    pub fn toggle(&mut self, layer: LayerId) {
        if layer.0 > 0 && layer.0 < 8 {
            self.toggled ^= 1 << layer.0;
        }
    }
    /// Checks whether a layer is active.
    #[expect(
        clippy::indexing_slicing,
        reason = "the layer index is checked to be below eight"
    )]
    pub fn is_active(&self, layer: LayerId) -> bool {
        layer.0 == 0
            || if layer.0 < 8 {
                self.held[layer.0 as usize] > 0 || self.toggled & (1 << layer.0) != 0
            } else {
                false
            }
    }
}
/// Resolves from highest active layer, ignoring transparent actions.
#[expect(
    clippy::cast_possible_truncation,
    reason = "layer iteration is bounded to at most eight layers"
)]
pub fn resolve<const L: usize>(map: &Keymap<L>, layers: &LayerState, key: KeyIndex) -> Action {
    let mut i = L;
    while i > 0 {
        i -= 1;
        if i < 8 && layers.is_active(LayerId(i as u8)) {
            let a = map.action(LayerId(i as u8), key);
            if a != Action::Transparent {
                return a;
            }
        }
    }
    Action::NoOp
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_upper_transparent_falls_through_to_nonzero_base_action() {
        let base_action = Action::Key {
            mods: crate::keycode::Mods(0),
            code: crate::keycode::KeyCode(4),
        };
        let base = [base_action; KEY_COUNT];
        let upper = [Action::Transparent; KEY_COUNT];
        let keymap = Keymap::new([base, upper]);
        let key = KeyIndex::new(7).expect("valid key");
        let mut layers = LayerState::new();
        layers.hold(LayerId(1));

        let action = resolve(&keymap, &layers, key);

        assert_eq!(action, base_action);
    }

    #[test]
    fn two_momentary_holders_keep_layer_active_until_both_release() {
        let mut layers = LayerState::new();

        layers.hold(LayerId(1));
        layers.hold(LayerId(1));
        layers.release(LayerId(1));

        assert!(layers.is_active(LayerId(1)));
        layers.release(LayerId(1));
        assert!(!layers.is_active(LayerId(1)));
    }
}

#[cfg(test)]
mod toggle_tests {
    use super::*;
    #[test]
    fn all_active_layers_transparent_resolves_to_noop() {
        let all_transparent = [Action::Transparent; KEY_COUNT];
        let keymap = Keymap::new([all_transparent, all_transparent]);
        let key = KeyIndex::new(0).expect("valid key");
        let mut layers = LayerState::new();
        layers.hold(LayerId(1));

        let action = resolve(&keymap, &layers, key);

        assert_eq!(action, Action::NoOp);
    }

    #[test]
    fn toggle_layer_activates_and_deactivates() {
        let mut layers = LayerState::new();

        layers.toggle(LayerId(1));
        assert!(layers.is_active(LayerId(1)));
        layers.toggle(LayerId(1));

        assert!(!layers.is_active(LayerId(1)));
    }
}
