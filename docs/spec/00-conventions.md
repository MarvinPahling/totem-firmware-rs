# 00 Conventions, glossary, sources

## Status markers

Every statement in this spec has one of three markers. A heading-level marker applies to every line under that heading unless a line carries its own marker.

| Marker | Meaning | Who can change it |
| ------ | ------- | ----------------- |
| **decided** | Comes from `docs/decisions.md`. | The human, by editing `docs/decisions.md`. |
| **proposed** | This spec recommends it and gives a reason. | A mission, with the reason in its report. |
| **unverified** | Depends on a fact that needs a hardware check or a source check. The check is named next to it. | A mission or the human, once the check runs. |

## Glossary

Each term has one meaning. The rest of the spec uses only these words for these things.

| Term | Meaning |
| ---- | ------- |
| **half** | One physical keyboard PCB with its own XIAO board. There are two: **left** and **right**. |
| **side** | The compile-time choice of half: Cargo feature `left` or `right`. Type `Side`. |
| **host** | The computer or phone that receives keyboard reports. |
| **host link** | The connection from the left half to the host: USB or BLE. |
| **split link** | The BLE connection between the left half (central) and the right half (peripheral). |
| **transport** | The host link that currently carries reports: `Usb`, `Ble` or `None`. |
| **matrix** | The 4 x 5 grid of rows and columns on one half. 19 of the 20 positions have a switch. |
| **matrix position** | `(row, col)` on one half, `row` 0..=3, `col` 0..=4, as wired in the netlist. Type `MatrixPos`. |
| **matrix index** | `row * 5 + col`, 0..=19. Bit number in `MatrixBits`. Index 16 (`(3, 1)`) has no switch. |
| **key index** | Position of a key in the 38-key physical layout, 0..=37, in ZMK order (see `04-hardware-map.md`). Type `KeyIndex`. The keymap TOML lists keys in this order. |
| **raw state** | One scan's reading of the matrix before debounce. Type `MatrixBits`. |
| **stable state** | Matrix state after debounce. Type `MatrixBits`. |
| **key event** | A debounced change of one key: press or release, with a timestamp. Type `KeyEvent`. |
| **action** | What a key does when pressed, resolved from the keymap. Type `Action`. |
| **layer** | One full table of 38 actions. Layer 0 is the **base layer**. Type `LayerId`. |
| **active layer** | A layer that is held (momentary) or toggled on. Layer 0 is always active. |
| **engine** | The hardware-free state machine in `totem-core` that turns key events into reports and commands. Type `Engine`. |
| **report** | A HID input report: keyboard (8 bytes) or consumer (2 bytes). Types `KeyboardReport`, `ConsumerReport`. |
| **command** | A side effect the engine asks the firmware to perform, such as entering the bootloader. Type `Command`. |
| **eager debounce** | Debounce that reports a change on the first scan that sees it, then ignores that key for the debounce time. |
| **lockout** | The time after an accepted change during which eager debounce ignores a key. |
| **idle scan** | Scan mode where all columns are driven high and the MCU sleeps until a row pin senses high. |
| **active scan** | Scan mode where a 1 ms timer paces column-by-column scans of the matrix. |
| **bond** | Stored pairing keys for one peer: long-term key, peer identity, security level. Type `BondRecord`. |
| **bond store** | The two flash pages that persist bonds. Type `BondStore`. |
| **mission** | One autonomous coding run started from a committed HEAD, with one narrow goal. See `12-mission-plan.md`. |
| **budget** | A hard upper limit on flash or RAM bytes, checked in every mission report. |

## Sources and versions

Facts in this spec were checked against these sources on 2026-11-29.

| Source | Version or path | Used for |
| ------ | --------------- | -------- |
| Repo firmware | `totem-firmware/Cargo.toml`, `Cargo.lock` | Crate versions below. |
| `embassy-executor` | 0.10.0 | Static task allocation (README: "Tasks are statically allocated"). |
| `embassy-nrf` | 0.11.0, features `nrf52840`, `time-driver-rtc1`, `gpiote`, `unstable-pac` | GPIO sense via `Input::wait_for_high` (`src/gpiote.rs`), SAADC, USBD. |
| `embassy-time` | 0.5.1 | `Timer`, `Instant`. `Ticker::next` catches up missed ticks (`src/timer.rs`). Time driver ticks at 32.768 kHz with `time-driver-rtc1`. |
| `embassy-usb` | 0.6.0 | `class::hid::{HidWriter, Config, RequestHandler}`, `UsbDevice::{run_until_suspend, wait_resume, remote_wakeup}`, `Config::supports_remote_wakeup`. |
| `embassy-sync` | 0.8.0 (already in the lockfile through `trouble-host`) | `Channel`, `Signal`. |
| `trouble-host` | 0.8.0 | Features `central`, `peripheral`, `scan`, `gatt`, `security`. `HostResources<P, CONNS, CHANNELS, ADV_SETS = 1, BONDS = 10>`. `Stack::{add_bond_information, remove_bond_information, with_bond_information}`. `ConnectionEvent::PairingComplete { security_level, bond }`. `AttributeServer::{get_client_att_table, set_client_att_table}`. GATT macro attributes `encrypted`, `authenticated`. Default packet pool 16 x 251 bytes (`build.rs`). The `security` feature seeds its RNG from the controller (`LeRand`) in `src/host.rs`. |
| `nrf-sdc` | 0.4.0 | Features `peripheral`, `central`, `multirole`. |
| `nrf-mpsl` | 0.4.0 | `MultiprotocolServiceLayer::with_timeslots`, `Flash` (timeslot flash, implements `embedded_storage_async::nor_flash::NorFlash`). MPSL sets RADIO, RTC0, TIMER0 to priority 0 and its low-priority SWI and CLOCK_POWER to priority 4 (`src/mpsl.rs`). |
| `usbd-hid` | 0.10.2 (pulled in by `embassy-usb` default feature) | Not used directly. Descriptors are hand-written (see `06-usb-hid.md`). |
| Toolchain | `rustc 1.100.1` (installed), edition 2024 | `cargo::error=` build-script directive (tested locally). |
| Netlist | `docs/hardware/totem_0_3.net`, KiCad 10.0.6 export of PCB rev 0.3 | Pin table, diode direction. |
| QMK TOTEM | `TOTEM/firmware/QMK/VIAL_source/totem/keyboard.json` | `diode_direction: COL2ROW`, `debounce: 5`, matrix to physical layout mapping. |
| ZMK TOTEM | `GEIGEIGEIST/zmk-config-totem` `totem.dtsi` (web) | `diode-direction = "col2row"`, rows `GPIO_ACTIVE_HIGH \| GPIO_PULL_DOWN`. |
| XIAO nRF52840 pinout | TinyGo board reference, NuttX board doc (web) | D0..D10 to nRF pin mapping. |
| Zephyr `xiao_ble_common.dtsi` | zephyr `main` (web) | DC/DC on `reg1`, LEDs P0.26/P0.30/P0.06, QSPI flash P25Q16H with deep power-down. |
| Adafruit nRF52 bootloader layout | Adafruit docs and bootloader linker script (web) | App region ends at `0xED000`; user data `0xED000..0xF4000`; bootloader from `0xF4000`. |
| ZMK split config | `app/src/split/bluetooth/Kconfig` (web) | Prior art for split-link interval 7.5 ms and peripheral latency 30. |
| Apple QA1931 | developer.apple.com (web) | Connection parameter rules for Apple hosts. |

## Prior art

RMK (Rust keyboard firmware on Embassy and TrouBLE) and ZMK solve the same problem. This firmware does not depend on either: the goal is a minimal codebase the owner fully understands (**decided**: "custom firmware"). The spec borrows ZMK's split-link shape (right half notifies its key state; left half owns the keymap), because it is proven on this exact board.
