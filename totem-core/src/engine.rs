//! Key event state machine producing HID reports and firmware commands.
use crate::{
    action::Action,
    geometry::{KEY_COUNT, KeyIndex, Side},
    hid::{ConsumerReport, KeyboardReport},
    keycode::{ConsumerUsage, KeyCode, Mods},
    keymap::{Keymap, LayerState, resolve},
    time::Millis,
};
/// Debounced physical key transition.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyEvent {
    /// Physical key that changed.
    pub key: KeyIndex,
    /// True for a press and false for a release.
    pub pressed: bool,
    /// Timestamp of the debounced event.
    pub at: Millis,
}
/// Side effect requested from the firmware.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    /// Enter the UF2 bootloader.
    EnterBootloader,
    /// Forget the bonded host.
    ClearHostBond,
}
/// Reports or command emitted by one event.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Output {
    /// Changed keyboard report, if any.
    pub keyboard: Option<KeyboardReport>,
    /// Changed consumer report, if any.
    pub consumer: Option<ConsumerReport>,
    /// Command requested by this event, if any.
    pub command: Option<Command>,
}
/// Keyboard state machine over a fixed keymap.
#[derive(Debug)]
pub struct Engine<'k, const L: usize> {
    keymap: &'k Keymap<L>,
    layers: LayerState,
    held: [Action; KEY_COUNT],
    pressed: [bool; KEY_COUNT],
    order: [KeyIndex; KEY_COUNT],
    order_len: usize,
    last_keyboard: KeyboardReport,
    last_consumer: ConsumerReport,
}
impl<'k, const L: usize> Engine<'k, L> {
    /// Creates an idle engine.
    pub const fn new(keymap: &'k Keymap<L>) -> Self {
        Self {
            keymap,
            layers: LayerState::new(),
            held: [Action::NoOp; KEY_COUNT],
            pressed: [false; KEY_COUNT],
            order: [KeyIndex::ZERO; KEY_COUNT],
            order_len: 0,
            last_keyboard: KeyboardReport::EMPTY,
            last_consumer: ConsumerReport(ConsumerUsage(0)),
        }
    }
    /// Processes a press or release, suppressing duplicate events.
    #[must_use]
    #[expect(
        clippy::indexing_slicing,
        reason = "KeyIndex guarantees indices below KEY_COUNT and order lengths are bounded"
    )]
    pub fn process(&mut self, event: KeyEvent) -> Output {
        let ix = event.key.get() as usize;
        let old_consumer = self.last_consumer;
        let mut command = None;
        if event.pressed {
            if self.pressed[ix] {
                return Output::default();
            }
            self.pressed[ix] = true;
            let action = resolve(self.keymap, &self.layers, event.key);
            self.held[ix] = action;
            match action {
                Action::Key { .. } => {
                    if self.order_len < KEY_COUNT {
                        self.order[self.order_len] = event.key;
                        self.order_len += 1;
                    }
                }
                Action::MomentaryLayer(l) => self.layers.hold(l),
                Action::ToggleLayer(l) => self.layers.toggle(l),
                Action::Consumer(c) => self.last_consumer = ConsumerReport(c),
                Action::Bootloader => command = Some(Command::EnterBootloader),
                Action::ClearHostBond => command = Some(Command::ClearHostBond),
                _ => {}
            }
        } else {
            if !self.pressed[ix] {
                return Output::default();
            }
            self.pressed[ix] = false;
            let action = self.held[ix];
            self.held[ix] = Action::NoOp;
            match action {
                Action::Key { .. } => self.remove_order(event.key),
                Action::MomentaryLayer(l) => self.layers.release(l),
                Action::Consumer(c) if self.last_consumer.0 == c => {
                    self.last_consumer = ConsumerReport(ConsumerUsage(0));
                }
                _ => {}
            }
        }
        let keyboard = self.build_keyboard();
        let consumer = self.last_consumer;
        let keyboard_output = if keyboard == self.last_keyboard {
            None
        } else {
            self.last_keyboard = keyboard;
            Some(keyboard)
        };
        Output {
            keyboard: keyboard_output,
            consumer: if consumer == old_consumer {
                None
            } else {
                Some(consumer)
            },
            command,
        }
    }
    /// Releases held keys belonging to one half.
    #[expect(
        clippy::indexing_slicing,
        reason = "the loop counter is bounded by KEY_COUNT"
    )]
    pub fn release_side(&mut self, side: Side, at: Millis) -> Output {
        let mut out = Output::default();
        let mut i = 0;
        while i < KEY_COUNT {
            let Some(index) = u8::try_from(i).ok() else {
                i += 1;
                continue;
            };
            if self.pressed[i] && KeyIndex::new(index).is_some_and(|key| key.side() == side) {
                let Some(key) = KeyIndex::new(index) else {
                    i += 1;
                    continue;
                };
                let event = KeyEvent {
                    key,
                    pressed: false,
                    at,
                };
                let next = self.process(event);
                if next.keyboard.is_some() {
                    out.keyboard = next.keyboard;
                }
                if next.consumer.is_some() {
                    out.consumer = next.consumer;
                }
                if next.command.is_some() {
                    out.command = next.command;
                }
            }
            i += 1;
        }
        out
    }
    /// Returns reports for the current state.
    pub const fn current(&self) -> (KeyboardReport, ConsumerReport) {
        (self.last_keyboard, self.last_consumer)
    }
    #[expect(
        clippy::indexing_slicing,
        reason = "order_len is maintained within the fixed order array"
    )]
    fn remove_order(&mut self, key: KeyIndex) {
        let mut i = 0;
        while i < self.order_len {
            if self.order[i].get() == key.get() {
                let mut j = i + 1;
                while j < self.order_len {
                    self.order[j - 1] = self.order[j];
                    j += 1;
                }
                self.order_len -= 1;
                return;
            }
            i += 1;
        }
    }
    #[expect(
        clippy::indexing_slicing,
        reason = "key and report counts are bounded by their fixed arrays"
    )]
    fn build_keyboard(&self) -> KeyboardReport {
        let mut mods = Mods(0);
        let mut i = 0;
        while i < KEY_COUNT {
            if let Action::Key { mods: m, .. } = self.held[i]
                && self.pressed[i]
            {
                mods = mods.union(m);
            }
            i += 1;
        }
        let mut keys = [KeyCode(0); 6];
        let mut count = 0;
        let mut j = 0;
        while j < self.order_len && count < 6 {
            let key = self.order[j];
            if let Action::Key { code, .. } = self.held[key.get() as usize]
                && code.0 != 0
                && !keys.iter().take(count).any(|held_code| *held_code == code)
            {
                keys[count] = code;
                count += 1;
            }
            j += 1;
        }
        KeyboardReport { mods, keys }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{geometry::Side, keycode::KeyCode};
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "short names keep this small test script readable"
    )]
    fn engine_deduplicates_and_builds_keyboard() {
        let mut a = [Action::NoOp; KEY_COUNT];
        a[0] = Action::Key {
            mods: Mods(0),
            code: KeyCode(4),
        };
        let m = Keymap::new([a]);
        let mut e = Engine::new(&m);
        let k = KeyIndex::new(0).unwrap();
        let v = e.process(KeyEvent {
            key: k,
            pressed: true,
            at: Millis(0),
        });
        assert_eq!(v.keyboard.unwrap().keys[0], KeyCode(4));
        assert_eq!(
            e.process(KeyEvent {
                key: k,
                pressed: true,
                at: Millis(1)
            }),
            Output::default()
        );
        assert!(e.release_side(Side::Right, Millis(2)).keyboard.is_none());
    }
}

#[cfg(test)]
mod scenarios {
    use super::*;
    use crate::{action::LayerId, geometry::KeyIndex, keycode::KeyCode};

    fn event(key: u8, pressed: bool) -> KeyEvent {
        KeyEvent {
            key: KeyIndex::new(key).expect("valid key"),
            pressed,
            at: Millis(0),
        }
    }

    #[test]
    fn modifiers_and_modded_key_are_combined_in_reports() {
        let mut base = [Action::NoOp; KEY_COUNT];
        base[0] = Action::Key {
            mods: Mods::RALT,
            code: KeyCode(0x25),
        };
        base[1] = Action::Key {
            mods: Mods::LSHIFT,
            code: KeyCode(0),
        };
        let map = Keymap::new([base]);
        let mut engine = Engine::new(&map);
        assert_eq!(
            engine.process(event(1, true)).keyboard,
            Some(KeyboardReport {
                mods: Mods::LSHIFT,
                keys: [KeyCode(0); 6]
            })
        );
        let _ = engine.process(event(1, false));
        assert_eq!(
            engine.process(event(0, true)).keyboard,
            Some(KeyboardReport {
                mods: Mods::RALT,
                keys: [
                    KeyCode(0x25),
                    KeyCode(0),
                    KeyCode(0),
                    KeyCode(0),
                    KeyCode(0),
                    KeyCode(0)
                ]
            })
        );
        assert_eq!(
            engine.process(event(1, true)).keyboard.unwrap().mods,
            Mods(0x42)
        );
        assert_eq!(
            engine.process(event(1, false)).keyboard.unwrap().mods,
            Mods::RALT
        );
    }

    #[test]
    fn seven_keys_roll_over_and_layer_release_uses_press_action() {
        let mut base = [Action::NoOp; KEY_COUNT];
        let mut upper = [Action::NoOp; KEY_COUNT];
        for (i, action) in base.iter_mut().enumerate().take(7) {
            let usage = 4 + u8::try_from(i).expect("usage index fits in u8");
            *action = Action::Key {
                mods: Mods(0),
                code: KeyCode(usage),
            };
        }
        base[7] = Action::MomentaryLayer(LayerId(1));
        upper[8] = Action::Key {
            mods: Mods(0),
            code: KeyCode(0x4f),
        };
        let map = Keymap::new([base, upper]);
        let mut engine = Engine::new(&map);
        for key in 0..7 {
            let _ = engine.process(event(key, true));
        }
        assert_eq!(
            engine.current().0.keys,
            [
                KeyCode(4),
                KeyCode(5),
                KeyCode(6),
                KeyCode(7),
                KeyCode(8),
                KeyCode(9)
            ]
        );
        let _ = engine.process(event(0, false));
        assert_eq!(engine.current().0.keys[5], KeyCode(10));
        for key in 1..7 {
            let _ = engine.process(event(key, false));
        }
        let _ = engine.process(event(7, true));
        assert_eq!(
            engine.process(event(8, true)).keyboard.unwrap().keys[0],
            KeyCode(0x4f)
        );
        let _ = engine.process(event(7, false));
        assert_eq!(
            engine.process(event(8, false)).keyboard.unwrap(),
            KeyboardReport::EMPTY
        );
    }

    #[test]
    fn held_noop_suppresses_duplicate_press_after_layer_change() {
        let mut base = [Action::NoOp; KEY_COUNT];
        let mut upper = [Action::Transparent; KEY_COUNT];
        base[1] = Action::MomentaryLayer(LayerId(1));
        upper[0] = Action::Key {
            mods: Mods(0),
            code: KeyCode(4),
        };
        let keymap = Keymap::new([base, upper]);
        let mut engine = Engine::new(&keymap);

        assert_eq!(engine.process(event(0, true)), Output::default());
        assert_eq!(engine.process(event(1, true)), Output::default());
        assert_eq!(engine.process(event(0, true)), Output::default());
        assert_eq!(engine.process(event(0, false)), Output::default());
        let _ = engine.process(event(1, false));
    }

    #[test]
    fn consumer_press_and_release_emit_usage_reports() {
        let mut base = [Action::NoOp; KEY_COUNT];
        base[0] = Action::Consumer(ConsumerUsage(0x00cd));
        let keymap = Keymap::new([base]);
        let mut engine = Engine::new(&keymap);

        let press = engine.process(event(0, true));
        let release = engine.process(event(0, false));

        assert_eq!(press.consumer, Some(ConsumerReport(ConsumerUsage(0xcd))));
        assert_eq!(release.consumer, Some(ConsumerReport(ConsumerUsage(0))));
    }

    #[test]
    fn bootloader_duplicate_press_and_release_emit_one_command() {
        let mut base = [Action::NoOp; KEY_COUNT];
        base[1] = Action::Bootloader;
        let keymap = Keymap::new([base]);
        let mut engine = Engine::new(&keymap);

        let first_press = engine.process(event(1, true));
        let duplicate_press = engine.process(event(1, true));
        let release = engine.process(event(1, false));

        assert_eq!(first_press.command, Some(Command::EnterBootloader));
        assert_eq!(duplicate_press, Output::default());
        assert_eq!(release, Output::default());
    }

    #[test]
    fn clear_host_bond_key_emits_command_on_press() {
        let mut base = [Action::NoOp; KEY_COUNT];
        base[2] = Action::ClearHostBond;
        let keymap = Keymap::new([base]);
        let mut engine = Engine::new(&keymap);

        let output = engine.process(event(2, true));

        assert_eq!(output.command, Some(Command::ClearHostBond));
    }

    #[test]
    fn release_right_half_keeps_left_report_and_suppresses_late_right_release() {
        let mut base = [Action::NoOp; KEY_COUNT];
        base[3] = Action::Key {
            mods: Mods(0),
            code: KeyCode(4),
        };
        base[5] = Action::Key {
            mods: Mods(0),
            code: KeyCode(5),
        };
        let keymap = Keymap::new([base]);
        let mut engine = Engine::new(&keymap);

        let _ = engine.process(event(3, true));
        let _ = engine.process(event(5, true));
        let output = engine.release_side(Side::Right, Millis(1));

        assert_eq!(
            output,
            Output {
                keyboard: Some(KeyboardReport {
                    mods: Mods(0),
                    keys: [
                        KeyCode(4),
                        KeyCode(0),
                        KeyCode(0),
                        KeyCode(0),
                        KeyCode(0),
                        KeyCode(0)
                    ],
                }),
                consumer: None,
                command: None,
            }
        );
        assert_eq!(engine.process(event(5, false)), Output::default());
    }
}
