# 11 Testing plan

**Decided:** host tests for the core with `cargo test`; firmware checks `cargo check`, `cargo clippy -D warnings`, `cargo build --release`; missions cannot flash; a human does the flash test.

All else in this file is **proposed**.

## Test layers

| Layer | Where | Runs on | Command | Gate |
| ----- | ----- | ------- | ------- | ---- |
| Unit tests | `#[cfg(test)] mod tests` in each `totem-core` and `totem-config` module | host | `just test` | every mission |
| Scenario tests | `totem-core/tests/engine_scenarios.rs` | host | `just test` | every mission from 1 |
| Config error tests | `totem-config/tests/errors.rs` with `tests/fixtures/*.toml` | host | `just test` | every mission from 2 |
| Target build of the core | `totem-core` | `thumbv7em-none-eabihf` | `cargo check --target thumbv7em-none-eabihf` (in `just check`) | every mission |
| Lints | all packages, both sides | host and target | `just check` | every mission |
| Release build and size | firmware, both sides | target | `just build left`, `just build right`, `just size <side>` | every mission from 2 |
| Hardware | the two halves | the keyboard | manual checklist below | the human, after each firmware mission |

`just ci` runs every automated layer. A mission's exit gate always includes `just ci` exiting 0.

## What is tested where

- Logic with a decision in it goes in `totem-core` and gets a host test. Examples: debounce timing, layer resolution, report building, routing switches, split decode, bond image decode.
- Firmware modules hold no logic that a host test could cover. A reviewer who finds an `if` in `totem-firmware` that decides keyboard behaviour asks for it to move to the core.
- Firmware glue is covered by the target build, clippy, and the hardware checklist.

## Host test rules

- Tests use only the public API of the module (unit tests may use private items of their own module).
- Time is a parameter (`Millis`), never a clock. Reason: deterministic tests with no sleeps.
- Scenario tests read as a script: a helper `press(k, t)` / `release(k, t)` and an assertion on the reports, in order.
- Each bug fixed in the core gets a test that fails before the fix (`tdd`: red first).
- No test depends on another test's state.

## Manual hardware checklist

Missions cannot flash. After a firmware mission, the human runs its checklist and records pass or fail per line in the follow-up brief. Each line is one observable result.

### Common (every firmware mission)

1. `just flash left` (and `right` where the mission touches it) succeeds. The second flash needs no reset double-tap.
2. `just monitor` shows the `diag` line once per second, with no crash record.
3. Unplug USB, switch to battery, switch back: the half boots (diag line reappears after replugging).

### Mission 3: left half USB keyboard

1. The host lists a keyboard named `TOTEM Rust left`.
2. Press each of the 19 left keys once on a key tester (for example a website that shows key codes, with the host set to German). Each key gives the character of the default `base` layer at key indices 0..4, 10..14, 20..25, 32..34. Record any key that is wrong: it means the key index table in `04-hardware-map.md` is wrong for that switch.
3. Hold `MO(1)` (key 33): the left keys give the `nav` layer. Release it: back to `base`.
4. Hold key 33 and key 13 (`KC_LCTL` on `nav`) and release key 33 first: Ctrl releases when key 13 releases, not before, and does not stick.
5. Press 7 keys at once: 6 appear; releasing one lets the 7th appear.
6. Tap a key fast and repeatedly (about 10 per second): no double characters (debounce works), no missed taps.
7. Media keys on `nav` (keys 21..25): volume and playback react.
8. Put the host to sleep. Press a key: the host wakes (if the host allows USB wake).
9. Type `QK_BOOT` (if bound in a test keymap): the board enters the UF2 bootloader.
10. `diag` shows the matrix in idle mode when no key is held.

### Mission 4: split link

1. Flash both halves. Within 5 s of power-on, right-half keys type on the host through the left half's USB.
2. Each of the 19 right keys gives its `base` character (indices 5..9, 15..19, 26..31, 35..37).
3. Hold a right key, switch the right half off: the key releases within 2 s.
4. Switch the right half on again: right keys work within 2 s, with no stuck keys.
5. Fast alternating taps across both halves: no lost or reordered characters at normal typing speed.
6. `diag` on the left shows `split: connected`, the gap counter stays 0 during normal typing.

### Mission 5: bond store

1. After pairing, reboot both halves: they reconnect without a new pairing (diag shows "bonded").
2. `just flash left` (same firmware): the bond survives.
3. Reboot only the right half, more than 60 s after the left booted: it reconnects with the stored bond.
4. Pairing window: clear the bond on one half (test build with `--features erase-bonds`), then power both halves within 60 s: they pair again.

### Mission 6: BLE HID host

1. Unplug USB. The host finds `TOTEM` in its Bluetooth list and pairs without a code.
2. Typing works on macOS, Windows and Linux (one host at a time; use each that is available). Record which hosts were tested.
3. Reboot the left half: the host reconnects without pairing again, and keys type within 3 s.
4. The host shows a battery level.
5. A second host cannot pair while the bond exists.
6. During pairing and typing, the split link stays up (right keys keep working).

### Mission 7: routing and `BT_CLR`

1. BLE host connected, then plug USB into a host: typing moves to USB. Unplug: typing moves back to BLE without a reconnect.
2. Hold a key while plugging USB: the key does not stay stuck on the BLE host.
3. `BT_CLR` (nav key 20): the host loses the connection; a new host can now pair.

### Mission 8: power

1. With a power profiler on the battery pads: record the average current per half with links connected and no typing, and while advertising. Compare with the targets in `05-scan-and-power.md`.
2. Record the current with and without each change the mission made (QSPI deep power-down, LFCLK source, PHY).
