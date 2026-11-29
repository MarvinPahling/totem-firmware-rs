# 13 Risks and open questions

## Risks

Each risk names the decision or mission it threatens, how the plan detects it, and the fallback.

| ID | Risk | Threatens | Detection | Fallback |
| -- | ---- | --------- | --------- | -------- |
| R1 | The key index table (from QMK's layout) puts a switch in the wrong physical place. | Default keymap correctness | M3 and M4 checklists press every key. | Fix `geometry::LAYOUT`; the keymap TOML does not change. |
| R2 | Row high level after the diode drop sits close to the input threshold (about 0.4 V margin). | Reliable key detection | M3 checklist item 6 (fast taps), any key that misses. | Drive columns with `OutputDrive::HighDrive`; measure the row voltage with a meter. |
| R3 | A flash page erase through MPSL timeslots disturbs two live links. | M5, M6 | M5 and M6 checklists (bond write while typing). | Write the store only when no key is held; defer writes until the link is idle for 1 s. |
| R4 | Host link and split link collide on one radio and add latency spikes on the left half. | Latency targets | `diag` max-latency figure in M6; human feel test. | Keep the host interval a multiple of 7.5 ms (it is, at 7.5 or 15 ms); set the split event length short once the SDC exposes it. |
| R5 | Just Works pairing gives no MITM protection; an attacker present during pairing could pair instead. | Security | Accepted risk. | Passkey entry on the keyboard (the host shows a code, the user types it) as a later mission. |
| R6 | TrouBLE 0.8's security manager is young; some hosts may fail to pair or to reconnect. | M6 | M6 checklist on macOS, Windows, Linux. | Pin the version; report upstream with a log; try the `security-p256-cortex-m4` feature only if the failure is in ECDH timing. |
| R7 | Hosts reject a HID service without the Protocol Mode characteristic. | M6 | M6 checklist. | Add Protocol Mode (0x2A4E, value 1). |
| R8 | LFCLK crystal causes intermittent boot failures (Seeed forum report). | M8 | Only if M8 switches to the crystal. | Keep the RC oscillator (the v1 default). |
| R9 | `flip-link` does not accept the RAM origin `0x20000008`. | M3 stack safety | M3 build. | Keep the default layout; rely on stack painting and the 16 KiB stack budget. |
| R10 | Old ZMK settings data sits in `0xED000..0xEF000`. | M5 | Magic check. | Already handled: decode rejects it, the page is erased before use. |
| R11 | A right key stays pressed up to 2 s when the right half loses power. | User experience | M4 checklist item 3. | Accepted. A shorter supervision timeout trades it for more disconnects under interference. |
| R12 | With both halves on USB, `just flash` copies to the wrong half. | Flashing | Human notices the wrong half rebooting. | M3 makes `_port` match `TOTEM Rust left`/`right`. The UF2 volume is still the first found: flash with one half plugged in. |
| R13 | Flash use exceeds the initial ceiling (central + scanning + security). | Budget | `just size` in every report. | Shrink the packet pool, remove `Debug` formatting, check SDC library choice; the application region has 792 KiB, so the ceiling is a guard, not a hard wall. |
| R14 | `trouble-host`, `nrf-sdc`, `embassy-*` are pre-1.0 and change APIs between minor versions. | Every mission | Build failure after an update. | Versions stay pinned in `Cargo.lock`; an upgrade is its own mission with no feature work. |
| R15 | An MPSL assert or a panic inside an interrupt handler leaves no trace. | Debuggability | Crash record on the next boot. | MPSL's assert handler calls `panic!` with file and line; the panic handler records it (existing pattern). |

## Open questions with recommended answers

The first five come from the open items in `docs/decisions.md`.

| ID | Question | Blocks | Recommended answer | Where |
| -- | -------- | ------ | ------------------ | ----- |
| Q1 | Latency target in ms? | M8 acceptance; Q2 | USB: left ≤ 3 ms, right ≤ 12 ms. BLE: left ≤ `Ti` + 3 ms, right ≤ `Ti` + 12 ms, worst case without packet loss. | `05-scan-and-power.md` |
| Q2 | Split-link interval: 7.5 ms (latency) or 15 ms (left-half battery)? | M4 | 7.5 ms. The goal says performant, and the left half is often on USB power. Revisit after M8 measures the current. | `08-split-link.md` |
| Q3 | Idle-current target? | M8 acceptance | Right ≤ 30 µA, left ≤ 400 µA connected and idle; ≤ 60 µA advertising. | `05-scan-and-power.md` |
| Q4 | Contents of the nav/num layer? | M2 (default `totem.toml`) | The `nav` layer in `03-configuration.md`: numbers on top, mods on the left home row, arrows on the right home row, media on the left bottom row, ü and ß, `BT_CLR`. | `03-configuration.md` |
| Q5 | Flash and RAM budget? | Gates from M4 on | Initial ceilings left 320 KiB / 64 KiB, right 256 KiB / 48 KiB; the human sets the hard budget after M3's measurement. | `09-memory.md` |
| Q6 | Split-link protocol details? | M4 | Right notifies its full 20-bit state with a version byte and sequence number; no app-level acks; left releases all right keys on disconnect and resyncs by a read. | `08-split-link.md` |
| Q7 | BLE security and bonding storage? | M5, M6 | LESC Just Works, encrypted level; A/B two-page store at `0xED000`/`0xEE000` with CRC; CCCDs stored with the host bond. | `07-ble.md`, `09-memory.md` |
| Q8 | Are modded keys (`RALT(KC_8)`) and `DE_*` aliases part of v1 "basic"? | M1 (`NAMES`) | Yes. German brackets and `@` need AltGr; the cost is the `mods` byte already in `Action::Key`. | `03-configuration.md` |
| Q9 | Get a real USB PID from pid.codes? | Nothing in v1 | Yes, before the firmware is shared; keep `0x1209:0x0001` for development. | `06-usb-hid.md` |
| Q10 | Is a 60 s re-pairing window after boot an acceptable way to re-pair the halves? | M5 | Yes. It needs physical access (power switch) and no extra key. | `08-split-link.md` |
| Q11 | Is `BT_CLR` on `nav` key 20 (outer pinky) safe enough from accidental presses? | M2, M7 | Yes for v1: it needs the `nav` thumb plus the outer pinky. Move it if it fires by accident. | `03-configuration.md` |
| Q12 | Report the right half's battery to the host? | Nothing in v1 | Not in v1. It needs a left-to-right or right-to-left battery message; add it with M8 or later. | `08-split-link.md` |
| Q13 | Is a third package (`totem-config`) acceptable, given the decision names only a core crate and the firmware crate? | M2 | Yes. It is host-only, keeps `build.rs` thin, and lets every config error message have a test. The decided "TOML parsing helpers in the core" is kept: the key-name parser lives in `totem-core`. | `01-architecture.md` |

## Questions for the human, ranked by what they block

1. **Step 0:** commit the repo (with `docs/spec/`). Blocks every mission.
2. **Q8:** modded keys and `DE_*` aliases in v1? Blocks M1.
3. **Q13:** accept the `totem-config` package? Blocks M2.
4. **Q4 and Q11:** accept the default keymap, including the `nav` layer and the place of `BT_CLR`? Blocks M2.
5. **Q2:** split interval 7.5 ms or 15 ms? Blocks M4.
6. **Q10:** accept the 60 s pairing window? Blocks M5.
7. **Q5:** after M3, set the hard flash and RAM budget from the measured sizes. Blocks the M4 gate.
8. **Q1 and Q3:** accept the latency and current targets? Blocks M8 acceptance.
9. **Q9 and Q12:** USB PID and right-half battery reporting. Block nothing in v1.
