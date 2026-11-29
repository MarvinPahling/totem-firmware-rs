# 01 Architecture overview

## Shape in one paragraph

Three packages. `totem-core` is a `no_std`, dependency-free library that holds every decision a keyboard makes: debounce, layer resolution, actions, report building, output routing, the split-link message format and the bond-record format. It runs and is tested on the host. `totem-config` is a small host-only library that turns the TOML file into Rust source; `build.rs` calls it. `totem-firmware` is the thin hardware layer: pins, clocks, Embassy tasks, USB, BLE and flash. It feeds hardware readings into `totem-core` types and sends `totem-core` outputs to hardware. `totem-config` uses `totem-core`'s own key-name parser, so the build and the firmware cannot disagree on a key name.

## Crates and dependency direction (proposed)

```text
                 config/totem.toml
                        │ read at build time
                        ▼
┌───────────────────────────────────────┐
│ totem-firmware/build.rs  (host)       │──uses──▶ totem-config (build-dep, host, std)
│  thin: path, rerun-if, write file     │            ├──uses──▶ toml + serde
└───────────────┬───────────────────────┘            └──uses──▶ totem-core (host)
                │ writes $OUT_DIR/config.rs
                ▼
┌───────────────────────────────────────┐
│ totem-firmware bin `totem` (target)   │──uses──▶ embassy-*, nrf-sdc, nrf-mpsl, trouble-host
│  board, matrix, usb, ble, storage     │──uses──▶ totem-core (dep, target)
└───────────────────────────────────────┘
┌───────────────────────────────────────┐
│ totem-core (no_std, no deps)          │  depends on nothing but `core`
└───────────────────────────────────────┘
```

Rules:

- `totem-core` depends only on `core`. Reason: it must build and test on the host in seconds, and a hardware type in it would break that.
- `totem-firmware` depends on `totem-core`. `totem-core` never names an Embassy, nRF or TrouBLE type.
- `totem-config` depends on `totem-core`, `toml` and `serde`. `build.rs` depends only on `totem-config`. Reason: one key-name table serves the build, the firmware and the tests, and the config logic is a normal library with normal `cargo test` coverage of every error message. Rejected alternative: all config logic inside `build.rs`; build scripts cannot be unit-tested with `cargo test`.
- The three packages are separate Cargo packages, not one workspace. Reason: `totem-firmware/.cargo/config.toml` sets `build.target = "thumbv7em-none-eabihf"`, which would break host tests in a shared workspace. Rejected alternative: a workspace with `--target` on every firmware command; it moves the target choice into every command and breaks a plain `cargo build` in `totem-firmware/`.

## Repository layout (proposed)

```text
totem-firmware-rust/
├── docs/                        decisions, spec, hardware netlist
├── totem-core/                  NEW host-testable library
│   ├── Cargo.toml               no [dependencies]
│   ├── src/
│   │   ├── lib.rs               #![no_std], module list, re-exports
│   │   ├── geometry.rs          Side, MatrixPos, MatrixBits, KeyIndex, layout tables
│   │   ├── debounce.rs          Debouncer
│   │   ├── keycode.rs           KeyCode, Mods, ConsumerUsage, NAMES, parse_key, suggest
│   │   ├── action.rs            Action, LayerId, write_rust
│   │   ├── keymap.rs            Keymap<L>, LayerState, resolve
│   │   ├── engine.rs            Engine, KeyEvent, Output, Command
│   │   ├── hid.rs               KeyboardReport, ConsumerReport, HidReport, descriptors
│   │   ├── route.rs             Router, UsbState, BleState, Transport
│   │   ├── split.rs             SplitMessage, SplitReceiver
│   │   ├── bond.rs              BondRecord, StoreImage, pick_current, crc32
│   │   ├── battery.rs           raw_to_battery_mv, lipo_percent
│   │   └── time.rs              Millis
│   └── tests/
│       └── engine_scenarios.rs  multi-event scenarios through the public API
├── totem-config/                NEW host-only library (std)
│   ├── Cargo.toml               deps: totem-core, toml, serde
│   ├── src/lib.rs               generate(source, path) -> Result<String, Vec<ConfigError>>
│   └── tests/
│       ├── errors.rs            one test per error message in 03-configuration.md
│       └── fixtures/            small TOML files, valid and invalid
└── totem-firmware/              EXISTING crate, extended
    ├── Cargo.toml               + features left/right, + bin `totem`
    ├── build.rs                 memory.x copy + call totem_config::generate
    ├── config/totem.toml        NEW keymap and settings
    ├── justfile                 recipes take a side argument
    ├── memory.x                 unchanged
    ├── src/main.rs              hello world (decided: stays)
    ├── src/bin/battery-test/    battery test (decided: stays)
    └── src/bin/totem/           NEW keyboard firmware, module tree below
```

## Firmware module tree (`src/bin/totem/`, proposed)

The keyboard binary keeps its modules under `src/bin/totem/`, like `battery-test`. Reason: no `lib.rs` is needed, so the hello world and battery-test builds stay untouched by side features.

| Module | Side | Owns |
| ------ | ---- | ---- |
| `main.rs` | both | Entry point, init order, task spawning. The side `compile_error!` checks. Nothing else. |
| `board.rs` | both | Pin assignment per side, `embassy_nrf::init` config, interrupt priorities, POWER interrupt fixup, P0.14 drive-low, device address from FICR. All `pac` access outside `crash.rs`. |
| `config.rs` | both | `include!` of `$OUT_DIR/config.rs`: `KEYMAP`, `DEBOUNCE_MS`, `DEVICE_NAME`. |
| `channels.rs` | both | Every `static` `Channel`, `Signal` and atomic shared between tasks, with its capacity and the reason for it. |
| `matrix.rs` | both | `Matrix` driver over 5 column `Output`s and 4 row `Input`s, idle scan, active scan, `matrix_task`. |
| `keys.rs` | left | `keys_task`: owns the `Engine`, merges left and right key events, routes reports to a transport, runs commands. |
| `usb.rs` | both | USB composite device. Left: HID keyboard + HID consumer + CDC-ACM. Right: CDC-ACM only. Remote wakeup. 1200 baud bootloader touch. |
| `vbus.rs` | both | VBUS polling and HFCLK request through MPSL (pattern from `battery-test`). |
| `ble/mod.rs` | both | MPSL and SDC construction, `ble_task` that joins the TrouBLE runner with the role futures. |
| `ble/host.rs` | left | HID over GATT server, advertising to the host, pairing, report notifications. |
| `ble/split_central.rs` | left | Scan, connect, pair, subscribe to the right half, turn `SplitMessage` into key events. |
| `ble/split_peripheral.rs` | right | Advertise to the left half, serve the split service, notify `SplitMessage`s. |
| `storage.rs` | both | `BondStore` flash driver over `nrf_mpsl::Flash`, using `totem_core::bond` for the format. |
| `crash.rs` | both | Panic and HardFault record in retained RAM, then reset. Crash-loop guard: a crash count in `GPREGRET2`; after 3 crashes, each within 60 s of boot, the next boot enters safe mode (USB CDC only, no BLE, no scan), as `battery-test` does after one crash. Reason: one crash on a keyboard should cost one reboot, not wireless function until the next power cycle. |
| `diag.rs` | both | CDC status line: crash record, counters, link states, stack high-water mark. |

Dependency direction inside the binary: `main` → every module. Task modules talk only through `channels.rs`. `ble/*` never calls `usb`; `usb` never calls `ble/*`. `keys` reads link state from `channels.rs`, never from a driver.

## Tasks and channels: left half (proposed)

All tasks run on one thread-mode executor (`embassy_executor::main`). Interrupt handlers run at priority 2 or lower urgency; MPSL owns priority 0 (see `05-scan-and-power.md`).

```text
            GPIO sense / 1 ms timer
                     │
              ┌──────▼──────┐   KEY_EVENTS: Channel<KeyEvent, 32>
              │ matrix_task │───────────────────────────────┐
              └─────────────┘                               │
                                                            ▼
┌────────────────────────── ble_task (one task, join) ──────────────────┐
│ runner ── host link future (HID over GATT)  ◀── BLE_REPORTS ──┐        │
│        └─ split central future ──────────── KEY_EVENTS ───────┼──▶ keys_task
└───────────────────────────────────────────────────────────────┼──────┘   │  │  │
                                                                └──────────┘  │  │
                    USB_REPORTS: Channel<HidReport, 8> ◀──────────────────────┘  │
                              │                                                  │
                     ┌────────▼────────┐                     COMMANDS ◀──────────┘
                     │ usb_hid_task    │                     (BT_CLR → ble_task,
                     └─────────────────┘                      QK_BOOT → reset)
  usb_device_task (UsbDevice::run + remote wakeup)  ◀── USB_WAKE: Signal<()>
  cdc_task (bootloader touch, diag line)
  vbus_task (VBUS poll, HFCLK)  ── USB_STATE ──▶ keys_task (transport choice)
  mpsl_task (MPSL low-priority processing)
```

| Task | Waits on | Sends to |
| ---- | -------- | -------- |
| `mpsl_task` | MPSL events | nothing |
| `matrix_task` | row sense (idle) or 1 ms `Timer` (active) | `KEY_EVENTS` |
| `keys_task` | `KEY_EVENTS` | `USB_REPORTS` or `BLE_REPORTS`, `COMMANDS`, `USB_WAKE` |
| `ble_task` | TrouBLE runner, `BLE_REPORTS`, `COMMANDS` (bond clear) | `KEY_EVENTS` (right-half events), `HOST_BLE_STATE` |
| `usb_device_task` | USB bus events, `USB_WAKE` | `USB_STATE` |
| `usb_hid_task` | `USB_REPORTS` | USB endpoints |
| `cdc_task` | CDC line coding, 1 s timer while DTR is set | USB endpoint, reset |
| `vbus_task` | 100 ms timer | USB driver VBUS state, `USB_POWER` |

## Tasks and channels: right half (proposed)

```text
              ┌─────────────┐  SPLIT_TX: Channel<MatrixBits, 32>  ┌──────────────────────────┐
  sense/tick ▶│ matrix_task │────────────────────────────────────▶│ ble_task                 │
              └─────────────┘                                     │ runner + split peripheral│
                                                                  └──────────────────────────┘
  usb_device_task, cdc_task (bootloader touch and diag only), vbus_task, mpsl_task
```

The right half has no keymap, no engine and no HID. It sends every stable-state change to the left half. Reason: one owner for keymap state removes every cross-half consistency problem (**decided** basis: left is the central and talks to the host).

## Channel rules (proposed)

- Every channel carries a `totem-core` type or a small firmware enum. Payloads are `Copy`.
- Key events use a queue (`Channel`), never a latest-value `Signal`. Reason: a press and a release inside one connection interval must both arrive; a `Signal` would merge them into nothing.
- Link and transport states use `Signal` or atomics. Reason: only the latest state matters.
- Mutex type: `CriticalSectionRawMutex` for anything touched from an interrupt or MPSL context, `ThreadModeRawMutex` for task-to-task only. Reason: `ThreadModeRawMutex` costs nothing but panics if used from an interrupt.
- Capacities are set in `channels.rs` with a comment that gives the worst case. `KEY_EVENTS` = 32: 19 local + 19 remote presses in one burst would fill 38, but the consumer drains in microseconds; 32 covers every realistic roll. A full channel makes the sender wait (`send().await`), which delays but never drops events.

## Init order (proposed)

`main.rs` runs these steps in order. Each step names the reason it sits where it does.

1. `crash::take()`: read the previous boot's crash record before anything can overwrite retained RAM.
2. `embassy_nrf::init` with GPIOTE and time-driver priority 2, DC/DC `reg1` on (see `05-scan-and-power.md`).
3. Clear the POWER USB interrupts the bootloader leaves enabled. Reason: `README.md` documents that they starve the executor once MPSL owns `CLOCK_POWER`.
4. `board`: drive P0.14 low (battery divider safety, see `04-hardware-map.md`).
5. Build MPSL with timeslots and spawn `mpsl_task`. Flash access and the radio both need it.
6. Load the bond store through `nrf_mpsl::Flash`.
7. Build USB and spawn the USB tasks. Reason: USB comes up before BLE so a BLE init failure is visible on the CDC port (pattern from `battery-test`).
8. Build the SDC and spawn `ble_task`.
9. Spawn `matrix_task`, then (left) `keys_task`.

A failure in steps 5 to 8 is a panic with a message. `crash.rs` records it, resets, and the next boot prints it on CDC.
