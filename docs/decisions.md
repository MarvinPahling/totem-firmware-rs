# TOTEM Rust firmware: decisions

Settled in a grilling session. Treat every line as a constraint. Open items are at the end.

## Goal

Minimal, performant custom firmware in Rust for the TOTEM split keyboard. All configuration is fixed at compile time.

## Hardware

- Board: Seeed XIAO nRF52840 BLE in each half (`thumbv7em-none-eabihf`, chip `nRF52840_xxAA`). Details in `README.md`.
- Flashing: UF2 bootloader. The application starts at `0x27000` (S140 layout). `just flash` in `totem-firmware/` already works.
- Matrix: 4 rows x 5 columns per half (nets `ROW0..3_L/R`, `COL0..4_L/R`). The netlist is `docs/hardware/totem_0_3.net` (KiCad export). Extract the XIAO pin for each net and document the table. Mark any pin the netlist cannot confirm.
- No encoders, OLED or RGB. Nothing drives them.
- Board support in the repo: Embassy (`embassy-nrf`, `embassy-executor`, `embassy-time`, `embassy-usb`), TrouBLE host on `nrf-sdc` / `nrf-mpsl`. The S140 SoftDevice in flash stays unused. `README.md` explains the MPSL clock interrupt and VBUS polling.

## Connectivity (v1)

- USB HID to the host.
- BLE HID to the host: one bonded host, no profile switching.
- BLE link between the halves, on the same TrouBLE/SDC stack.
- Left half is the BLE central and talks to the host. Right half is the peripheral.

## Configuration

- Format: a TOML file, parsed by `build.rs`, emitted as generated Rust. Parse errors fail the build with a clear message.
- The TOML holds the keymap, timing (debounce ms) and the BLE device name. Pin maps stay in Rust, because the PCB fixes them.
- Key syntax: QMK-like names, one string per key (`"KC_A"`, `"MO(1)"`, `"LSFT"`, `"MEDIA_PLAY"`). Unknown names are a build error.
- Default keymap: QWERTZ (German layout) base layer plus one nav/num layer on a momentary key. Keycodes are HID usages. The host layout does the character mapping, so `KC_Z` and `KC_Y` follow the German host layout. AltGr is `RALT`.

## Behaviour scope

v1 ("basic"): plain keys, modifiers, momentary and toggle layers, consumer keys (media, volume).
Later missions: mod-tap, layer-tap, tapping term, permissive-hold, combos, one-shot mods, mouse keys, macros.
Out for now: tap-dance, leader, runtime reconfiguration, multi-profile BLE.

## Builds

- One codebase, Cargo features `left` and `right`. Features select the matrix pins, the keymap half and the BLE role.
- `just` recipes take a side argument.
- The existing `totem-firmware` (hello world) and `battery-test` binaries stay.

## Performance gates

- Event-driven scan: the MCU sleeps between key events. No fixed polling loop while idle.
- Eager per-key debounce, about 5 ms, set in the TOML.
- No heap, no `alloc`.
- Dependencies stay within what the repo already uses, unless the spec justifies one.
- Each mission reports flash and RAM size. A hard budget is set after the first measurement.

## Verification

- Hardware-free `no_std` core crate: debounce, layer resolution, HID report building, TOML parsing helpers. Tested on the host with `cargo test`.
- The firmware crate stays thin: pins, Embassy tasks, USB and BLE glue.
- Firmware checks: `cargo check`, `cargo clippy -D warnings`, and `cargo build --release` for `thumbv7em-none-eabihf`.
- Missions cannot flash hardware. A human does the flash test.

## Mission plan

Each mission is one narrow item, started as a follow-up from a clean, completed mission.

1. Core crate, TOML `build.rs`, matrix scan, debounce, layers, USB HID. One half, host-tested.
2. BLE split link between the halves.
3. BLE HID to the host (one bonded host).
4. Later: mod-tap, layer-tap, combos, and the rest of the behaviour list above.

## Open items

- Latency target in ms, and an idle current target. Not chosen yet.
- Flash and RAM budget. Set after mission 1 reports sizes.
- Split-link protocol details, BLE security and bonding storage (flash layout).
- Which layer contents the nav/num layer holds.
- The repo has no commits. The mission works from the committed HEAD, so commit before any mission starts.
