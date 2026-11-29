//! Public API multi-event scenarios.
use totem_core::{
    action::Action,
    engine::Engine,
    geometry::KEY_COUNT,
    hid::KeyboardReport,
    keycode::{KeyCode, Mods},
    keymap::Keymap,
};
mod common;

#[test]
fn engine_scenario_press_release_reports_keyboard_state() {
    let mut layer = [Action::NoOp; KEY_COUNT];
    layer[0] = Action::Key {
        mods: Mods(0),
        code: KeyCode(4),
    };
    let map = Keymap::new([layer]);
    let mut engine = Engine::new(&map);

    common::assert_report(
        common::press(&mut engine, 0, 0),
        Some(KeyboardReport {
            mods: Mods(0),
            keys: [
                KeyCode(4),
                KeyCode(0),
                KeyCode(0),
                KeyCode(0),
                KeyCode(0),
                KeyCode(0),
            ],
        }),
    );
    common::assert_report(
        common::release(&mut engine, 0, 1),
        Some(KeyboardReport::EMPTY),
    );
}
