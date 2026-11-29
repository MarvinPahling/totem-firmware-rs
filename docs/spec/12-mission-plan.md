# 12 Mission plan

**Decided:** each mission is one narrow item, started as a follow-up from a clean, completed mission. Order: core + config + matrix + USB HID on one half; then the BLE split link; then BLE HID to the host; then later behaviours. Missions cannot flash; the human runs `11-testing.md` after each firmware mission. The repo must have a commit before mission 1 (missions work from the committed HEAD).

**Proposed:** the decided mission 1 is split into three missions (M1 to M3), and BLE work into four (M4 to M7), so each mission has one exit gate. The order of the decided plan is kept.

Every brief below follows `~/.agents/skills/missions/brief.md`: goal, scope, constraints, checks, exit gate, report. Each brief also says: read `docs/spec/00-conventions.md` and `docs/spec/14-style-guide.md` first. A mission that must change a **proposed** spec statement updates the spec file in the same commit and names the change in its report.

Every report contains these common items, in addition to its own:

- Files changed.
- Each check command with its exit code.
- `just size left` and `just size right` output, once the `totem` binary exists (M2 on).
- Assumptions made, and spec statements changed with the reason.
- Work skipped or left for later.
- **Unverified** items the mission depended on, and the hardware check that will settle each.

## Chain

```text
Step 0 (human) commit ─▶ M1 core ─▶ M2 config ─▶ M3 USB keyboard (left) ─▶ M4 split link
  ─▶ M5 bond store ─▶ M6 BLE HID host ─▶ M7 routing + BT_CLR ─▶ M8 power ─▶ M9+ behaviours
```

The chain is linear. Each mission is a follow-up of the previous one, after the human ran its hardware checklist. M5 comes before M6 because the host bond needs the store. M8 comes after M7 so every link exists when the human measures current.

## Step 0 (human, not a mission): first commit

Commit the repo as it is, with `docs/spec/`. Reason: missions start from the committed HEAD.

## M1: core crate foundation

- **Goal:** `totem-core` exists with the modules `time`, `geometry`, `debounce`, `keycode`, `action`, `keymap`, `engine`, `hid`, and every test listed for them in `02-core-crate.md` passes on the host.
- **Scope:** new `totem-core/` only, plus `rustfmt.toml` at the repo root, plus `just test` and the core part of `just check` in `totem-firmware/justfile`. Pin `rust-toolchain.toml` in `totem-firmware/` and add the same file to `totem-core/`.
- **Constraints:** `docs/spec/02-core-crate.md` (types, names, rules), `03-configuration.md` (the full name tables for `NAMES`, including `DE_*`), `06-usb-hid.md` (descriptor bytes), `14-style-guide.md`. No dependencies in `totem-core`. Write each test before its implementation. Leave `totem-firmware/src/` untouched.
- **Checks:** `cd totem-firmware && just test && just check`.
- **Exit gate:** `just test` runs all `02-core-crate.md` test cases for the eight modules and they pass; `cargo check --target thumbv7em-none-eabihf` in `totem-core/` passes; `just check` exits 0.
- **Report:** common items, plus the test count per module, and any name in `03-configuration.md` that could not map to a usage.

## M2: configuration pipeline

- **Goal:** `cargo build --release --bin totem --features left` turns `totem-firmware/config/totem.toml` into `$OUT_DIR/config.rs`, and a bad TOML fails the build with the messages from `03-configuration.md`.
- **Scope:** new `totem-config/`; `totem-firmware/build.rs`; `totem-firmware/config/totem.toml` (the default keymap from `03-configuration.md`); `totem-firmware/Cargo.toml` (features `left`, `right`, `_side`, bin `totem`, build-dependency); a minimal `src/bin/totem/main.rs` and `config.rs` that include the generated file, reference `KEYMAP` and loop forever (no hardware code yet); `justfile` recipes with the `target` argument and `just ci`.
- **Constraints:** `03-configuration.md` (schema, grammar, stages, messages, generated shape), `10-build-and-tooling.md` (features, recipes), `14-style-guide.md`. The existing binaries keep building unchanged. The generated code passes clippy with no `allow`.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `totem-config/tests/errors.rs` has one passing test per message row in `03-configuration.md`; `just ci` exits 0; building with `TOTEM_CONFIG` pointing at a fixture with an unknown key fails with that key's message (shown in the report).
- **Report:** common items, plus the generated `config.rs` for the default keymap (first 20 lines), and the failing-build output for one bad fixture.

## M3: left half as a USB keyboard

- **Goal:** the left half, flashed with `just flash left`, is a USB keyboard that types the left half of the default keymap with layers, modifiers and consumer keys.
- **Scope:** `src/bin/totem/`: `main.rs`, `board.rs`, `channels.rs`, `matrix.rs`, `keys.rs`, `usb.rs`, `vbus.rs`, `crash.rs`, `diag.rs`. MPSL is initialised (radio unused) so clocks and VBUS work as in later missions. The right build compiles and runs matrix + CDC only. Adopt `flip-link` if it handles `memory.x` (`09-memory.md`).
- **Constraints:** `01-architecture.md` (modules, tasks, init order, channel rules), `04-hardware-map.md` (pins), `05-scan-and-power.md` (scan, delays, priorities, DC/DC), `06-usb-hid.md` (device, interfaces, handler, remote wakeup, bootloader touch), `09-memory.md` (stack painting, no heap), `14-style-guide.md`. Reuse the `battery-test` patterns for VBUS, POWER fixup, crash record and bootloader touch; leave `battery-test` itself unchanged.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0, and the report lists the `11-testing.md` "Mission 3" checklist ready for the human.
- **Report:** common items, plus the task list with each task future's size from `llvm-nm`, the measured settle/discharge delay constants, and whether `flip-link` was adopted.

## M4: BLE split link

- **Goal:** keys on the right half type through the left half's USB connection, over an encrypted BLE link, with release-on-disconnect and automatic reconnect.
- **Scope:** `totem_core::split` with its tests; `src/bin/totem/ble/mod.rs`, `ble/split_central.rs` (left), `ble/split_peripheral.rs` (right); `channels.rs`, `keys.rs` and `matrix.rs` changes to carry right-half events. Pairing happens on every boot (no bond persistence yet).
- **Constraints:** `07-ble.md` (stack configuration, security settings, address), `08-split-link.md` (GATT, message format, flow, connection, advertising, loss handling), `02-core-crate.md` (`split`), `14-style-guide.md`.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0, all `split` tests pass, and the report lists the `11-testing.md` "Mission 4" checklist.
- **Report:** common items, plus `required_memory()` per side, and the connection parameters the link actually got (from `diag`, if the human reports it later, or from code).

## M5: bond store

- **Goal:** bonds persist in the two flash pages at `0xED000` and `0xEE000`, and the split link reconnects after a reboot without pairing again.
- **Scope:** `totem_core::bond` with its tests; `src/bin/totem/storage.rs`; MPSL with timeslots and `nrf_mpsl::Flash`; split bond load/save; the 60 s pairing window; feature `erase-bonds` (test builds only) that erases both pages at boot.
- **Constraints:** `09-memory.md` (layout, image format, algorithm), `08-split-link.md` (pairing window), `02-core-crate.md` (`bond`), `14-style-guide.md`. Flash writes only through `nrf_mpsl::Flash`.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0, all `bond` tests pass including power-loss cases (old page stays current when the new image fails to decode), and the report lists the "Mission 5" checklist.
- **Report:** common items, plus flash and RAM change against M4.

## M6: BLE HID to the host

- **Goal:** with USB unplugged, the left half is a bonded BLE keyboard for one host, and the host reconnects without pairing after a reboot.
- **Scope:** `src/bin/totem/ble/host.rs`; host GATT server, advertising, pairing, host bond and CCCD persistence through `storage.rs`; Battery Service with `totem_core::battery`; packet-pool size experiment.
- **Constraints:** `07-ble.md` (GATT layout, advertising, connection parameters, security, pairing and reconnect flows), `02-core-crate.md` (`battery`), `14-style-guide.md`. In this mission the transport rule is fixed: USB if configured, else BLE; the full router comes in M7.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0, and the report lists the "Mission 6" checklist.
- **Report:** common items, plus the flash cost of the `security` feature (size with and without), and the packet pool setting kept.

## M7: output routing and `BT_CLR`

- **Goal:** reports go to exactly one transport, chosen by `totem_core::route::Router`, with release and resync on every switch, and `BT_CLR` forgets the bonded host.
- **Scope:** `totem_core::route` with its tests; `keys.rs` router integration; `COMMANDS` handling in `ble_task`.
- **Constraints:** `07-ble.md` ("Output routing", "`BT_CLR`"), `02-core-crate.md` (`route`), `14-style-guide.md`.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0, all `route` tests pass, and the report lists the "Mission 7" checklist.
- **Report:** common items.

## M8: power pass

- **Goal:** apply the power measures that need no behaviour change, each behind a constant, so the human can measure each one.
- **Scope:** QSPI flash deep power-down at boot; LFCLK crystal as an alternative to RC behind a `const`; 2M PHY on the split link behind a `const`; split-link event length if the SDC exposes it.
- **Constraints:** `05-scan-and-power.md`, `04-hardware-map.md` (QSPI), `14-style-guide.md`. Each measure must be switchable by one constant in `board.rs` or `ble/mod.rs`.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0, and the report lists the "Mission 8" checklist with one line per measure.
- **Report:** common items, plus the expected effect of each measure with its source.

## M9: hold-tap (mod-tap and layer-tap with tapping term)

- **Goal:** `MT(mod, key)` and `LT(layer, key)` work with a tapping term from the TOML, decided by one hold-tap state machine in `totem-core`.
- **Scope:** `totem_core::engine` (hold-tap state, `next_deadline`, `tick`), `action` (new variants), `keycode` (`MT`, `LT`, `LCTL_T`-style aliases), `totem-config` (new `timing.tapping_term_ms`, 100..=500), `keys.rs` (wake at `next_deadline`).
- **Constraints:** "Engine constraints" below, `02-core-crate.md`, `03-configuration.md` (extend the schema table and grammar in the same commit), `14-style-guide.md`. Permissive-hold is out of scope (M10). Scenario tests first: tap inside the term, hold past the term, roll from a hold-tap key into another key inside the term.
- **Checks:** `cd totem-firmware && just ci`.
- **Exit gate:** `just ci` exits 0 and the three scenario groups above pass.
- **Report:** common items, plus the new `size_of::<Action>()` and the flash change.

## M10 and later: remaining behaviours

Order from `docs/decisions.md`: permissive-hold (as an option of the M9 state machine), combos, one-shot mods, mouse keys, macros. Each is one mission, and each brief uses the M9 template: goal, scope in `totem-core` first, constraints naming the spec sections it extends, `just ci`, an exit gate of named passing scenarios, and the common report. Each adds `Action` variants, `NAMES` entries and engine logic in `totem-core` with scenario tests first; the firmware changes only where a new output (mouse report) needs a new HID interface.

Engine constraints that hold for M9 and later:

- `KeyEvent.at` carries the time. Hold-tap decisions use it; the firmware adds a timer wake-up (`Engine::next_deadline() -> Option<Millis>` and `Engine::tick(now)`) in the first hold-tap mission.
- Mod-tap and layer-tap share one hold-tap state machine with the tapping term and permissive-hold as options. Reason: QMK and ZMK both model them as one behaviour; two machines would disagree on edge cases.
- The `Action` size bound (4 bytes) may grow to 8 bytes for hold-tap; the mission reports the flash cost.

Out of scope (**decided**): tap-dance, leader, runtime reconfiguration, multi-profile BLE.
