//! Key actions and their Rust code-generation representation.
use crate::{
    geometry::KEY_COUNT,
    keycode::{ConsumerUsage, KeyCode, Mods},
};
/// Layer number; validated by keymap operations.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct LayerId(pub u8);
/// Behaviour assigned to one physical key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Produces no output.
    NoOp,
    /// Inherits the action from a lower layer.
    Transparent,
    /// Holds a keyboard usage and modifier bits.
    Key {
        /// Modifiers active while the key is held.
        mods: Mods,
        /// Keyboard-page usage.
        code: KeyCode,
    },
    /// Holds a consumer-page usage.
    Consumer(ConsumerUsage),
    /// Holds a layer while the key remains pressed.
    MomentaryLayer(LayerId),
    /// Toggles a layer on press.
    ToggleLayer(LayerId),
    /// Requests entry to the bootloader.
    Bootloader,
    /// Requests deletion of the host bond.
    ClearHostBond,
}
impl Action {
    /// Writes a Rust expression that reconstructs this action.
    #[doc = "

# Errors

Returns the formatting error from the supplied writer."]
    pub fn write_rust(&self, out: &mut dyn core::fmt::Write) -> core::fmt::Result {
        match self {
            Self::NoOp => out.write_str("Action::NoOp"),
            Self::Transparent => out.write_str("Action::Transparent"),
            Self::Key { mods, code } => write!(
                out,
                "Action::Key {{ mods: Mods(0x{:02X}), code: KeyCode(0x{:02X}) }}",
                mods.0, code.0
            ),
            Self::Consumer(v) => write!(out, "Action::Consumer(ConsumerUsage(0x{:04X}))", v.0),
            Self::MomentaryLayer(v) => write!(out, "Action::MomentaryLayer(LayerId({}))", v.0),
            Self::ToggleLayer(v) => write!(out, "Action::ToggleLayer(LayerId({}))", v.0),
            Self::Bootloader => out.write_str("Action::Bootloader"),
            Self::ClearHostBond => out.write_str("Action::ClearHostBond"),
        }
    }
}
const _: usize = KEY_COUNT;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn action_fits_four_bytes_and_serializes_every_variant() {
        assert!(size_of::<Action>() <= 4);
        let actions = [
            Action::NoOp,
            Action::Transparent,
            Action::Key {
                mods: Mods(64),
                code: KeyCode(0x25),
            },
            Action::Consumer(ConsumerUsage(0xcd)),
            Action::MomentaryLayer(LayerId(1)),
            Action::ToggleLayer(LayerId(2)),
            Action::Bootloader,
            Action::ClearHostBond,
        ];
        let expected = [
            "Action::NoOp",
            "Action::Transparent",
            "Action::Key { mods: Mods(0x40), code: KeyCode(0x25) }",
            "Action::Consumer(ConsumerUsage(0x00CD))",
            "Action::MomentaryLayer(LayerId(1))",
            "Action::ToggleLayer(LayerId(2))",
            "Action::Bootloader",
            "Action::ClearHostBond",
        ];
        for (action, expected) in actions.iter().zip(expected) {
            let mut text = String::new();
            action
                .write_rust(&mut text)
                .expect("writing to String succeeds");
            assert_eq!(text, expected);
        }
    }
}
