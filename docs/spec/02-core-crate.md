# 02 Core crate: `totem-core`

**Decided:** a hardware-free `no_std` core crate holds debounce, layer resolution, HID report building and the TOML parsing helpers, tested on the host with `cargo test`. No heap, no `alloc`.

**Proposed:** everything below. Type and function names are binding for missions: a mission that renames one updates this file in the same change.

## Crate rules

- `#![cfg_attr(not(test), no_std)]` and `#![forbid(unsafe_code)]` in `lib.rs`. Reason: tests may use `std`; the library never does, and nothing in it needs `unsafe`.
- `[dependencies]` stays empty. Reason: a dependency in the core costs build time for every host test and pulls in code whose size nobody budgeted.
- Every public type is `Copy` unless it holds an array larger than 64 bytes (`Engine`, `Debouncer`, `StoreImage`).
- No function panics on input. Out-of-range input returns `None` or `Err`. Index arithmetic uses checked access or types whose constructor guarantees the range.
- The crate must also build for the firmware target: `cargo check --target thumbv7em-none-eabihf` in `totem-core/`.

## Modules and public interface

### `time`

```rust
/// Milliseconds since boot. Wraps after 49.7 days; compare with `since`, never with `<`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Millis(pub u32);

impl Millis {
    /// Milliseconds from `earlier` to `self`, correct across one wrap.
    pub const fn since(self, earlier: Millis) -> u32;
}
```

Reason: `KeyEvent` carries a timestamp from v1, so mod-tap and combos (later missions) need no interface change.

### `geometry`

```rust
pub const ROWS: u8 = 4;
pub const COLS: u8 = 5;
pub const MATRIX_SLOTS: usize = 20;      // ROWS * COLS
pub const KEYS_PER_HALF: usize = 19;
pub const KEY_COUNT: usize = 38;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side { Left, Right }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatrixPos { row: u8, col: u8 }        // fields private: constructor checks range

impl MatrixPos {
    pub const fn new(row: u8, col: u8) -> Option<MatrixPos>;   // None if out of range or (3, 1)
    pub const fn row(self) -> u8;
    pub const fn col(self) -> u8;
    pub const fn index(self) -> u8;                            // row * 5 + col
    pub const fn from_index(index: u8) -> Option<MatrixPos>;
}

/// One bit per matrix index. Bit 16 (`(3, 1)`) and bits 20..32 are always 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MatrixBits(u32);

impl MatrixBits {
    pub const EMPTY: MatrixBits;
    pub const SWITCH_MASK: u32 = 0x000F_FFFF & !(1 << 16);
    pub const fn from_raw(bits: u32) -> MatrixBits;            // masks with SWITCH_MASK
    pub const fn raw(self) -> u32;
    pub const fn get(self, pos: MatrixPos) -> bool;
    pub fn set(&mut self, pos: MatrixPos, pressed: bool);
    pub const fn is_empty(self) -> bool;
    pub fn iter(self) -> impl Iterator<Item = MatrixPos>;      // set bits, ascending index
}

/// Position in the 38-key physical layout (ZMK order, see 04-hardware-map.md).
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct KeyIndex(u8);

impl KeyIndex {
    pub const fn new(index: u8) -> Option<KeyIndex>;           // None if >= 38
    pub const fn get(self) -> u8;
    pub const fn side(self) -> Side;
    pub const fn matrix_pos(self) -> MatrixPos;
    pub const fn from_matrix(side: Side, pos: MatrixPos) -> KeyIndex;
}

/// Key events for every bit that differs between `old` and `new`, ascending matrix index.
pub fn diff_events(side: Side, old: MatrixBits, new: MatrixBits, at: Millis)
    -> impl Iterator<Item = KeyEvent>;
```

The layout table lives in one `const LAYOUT: [(Side, u8, u8); KEY_COUNT]`. `from_matrix` is its inverse, built in a `const` block. A test checks that the two are inverse for all 38 keys.

### `debounce`

```rust
/// Eager per-key debounce over one half's matrix.
pub struct Debouncer {
    stable: MatrixBits,
    lockout: [u8; MATRIX_SLOTS],   // remaining scans to ignore, per matrix index
    lockout_scans: u8,
}

impl Debouncer {
    /// `lockout_scans` = debounce time in ms at the 1 kHz active-scan rate.
    pub const fn new(lockout_scans: u8) -> Debouncer;
    /// Feed one raw scan. Returns the bits whose stable state changed on this scan.
    pub fn update(&mut self, raw: MatrixBits) -> MatrixBits;
    pub const fn stable(&self) -> MatrixBits;
    /// True when no key is pressed and no lockout is running. The scanner may sleep only then.
    pub fn is_settled(&self) -> bool;
}
```

Algorithm, per matrix index `i`, on each `update`:

1. If `lockout[i] > 0`, decrement it and skip `i`.
2. Else, if `raw[i] != stable[i]`: set `stable[i] = raw[i]`, set `lockout[i] = lockout_scans`, mark `i` changed.

Properties the tests must prove:

- A press is reported on the first scan that sees it (zero added latency).
- Any bounce inside the lockout produces no event.
- A release is also eager and also locked out.
- `is_settled()` stays false until every lockout has expired, even after all keys are released. Reason: if the scanner slept during a release lockout, a release bounce would wake it with a frozen counter and register a phantom press.

### `keycode`

```rust
/// HID Keyboard/Keypad page (0x07) usage. 0 = no key.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KeyCode(pub u8);

/// HID modifier byte. Bit order matches usages 0xE0..=0xE7.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mods(pub u8);
impl Mods {
    pub const LCTRL: Mods = Mods(0x01);  pub const LSHIFT: Mods = Mods(0x02);
    pub const LALT: Mods = Mods(0x04);   pub const LGUI: Mods = Mods(0x08);
    pub const RCTRL: Mods = Mods(0x10);  pub const RSHIFT: Mods = Mods(0x20);
    pub const RALT: Mods = Mods(0x40);   pub const RGUI: Mods = Mods(0x80);
    pub const fn union(self, other: Mods) -> Mods;
}

/// HID Consumer page (0x0C) usage. 0 = none.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ConsumerUsage(pub u16);

/// Parse one keymap string ("KC_A", "MO(1)", "RALT(KC_8)", "DE_Z").
/// Layer numbers are checked against `layer_count`.
pub fn parse_key(text: &str, layer_count: u8) -> Result<Action, KeyParseError>;

/// The closest known name within edit distance 2, for "did you mean" messages.
pub fn suggest(text: &str) -> Option<&'static str>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyParseError {
    UnknownName,
    UnknownFunction,
    MissingCloseParen,
    BadLayerNumber,       // not a decimal u8
    LayerOutOfRange,      // >= layer_count
    ModifierNeedsKey,     // "LSFT(MO(1))": only plain or modded keys inside a modifier function
    TrailingInput,
}

/// Every accepted plain name with its action. Single source of truth for 03-configuration.md.
pub const NAMES: &[(&str, Action)];
```

`NAMES` is a sorted `const` slice. `parse_key` uses binary search. Reason: about 250 names; binary search is fast at build time and costs nothing at run time, because only `totem-config` (called from `build.rs`) calls `parse_key`. The firmware never links the name table (dead code), and the size report in each mission confirms it.

### `action`

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct LayerId(pub u8);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    NoOp,                                  // KC_NO, XXXXXXX
    Transparent,                           // KC_TRNS, _______
    Key { mods: Mods, code: KeyCode },     // KC_A; KC_LSFT = { LSHIFT, NONE }; RALT(KC_8) = { RALT, 0x25 }
    Consumer(ConsumerUsage),               // KC_MPLY, MEDIA_PLAY
    MomentaryLayer(LayerId),               // MO(n)
    ToggleLayer(LayerId),                  // TG(n)
    Bootloader,                            // QK_BOOT
    ClearHostBond,                         // BT_CLR
}
```

```rust
impl Action {
    /// Write this action as a Rust expression, for build.rs code generation.
    /// Example: `Action::Key { mods: Mods(0x40), code: KeyCode(0x25) }`.
    pub fn write_rust(&self, out: &mut dyn core::fmt::Write) -> core::fmt::Result;
}
```

`write_rust` lives in the core so the generated syntax is tested next to the type it builds. A test compiles nothing; it compares the written string for one action of each variant.

A test asserts `size_of::<Action>() <= 4`. Reason: 2 layers x 38 keys x 4 bytes = 304 bytes of flash; the bound keeps later layers cheap.

### `keymap`

```rust
pub const MAX_LAYERS: usize = 8;    // LayerState uses one u8 bitmask

pub struct Keymap<const L: usize> { layers: [[Action; KEY_COUNT]; L] }

impl<const L: usize> Keymap<L> {
    /// Compile-time check: 1 <= L <= MAX_LAYERS.
    pub const fn new(layers: [[Action; KEY_COUNT]; L]) -> Keymap<L>;
    pub const fn action(&self, layer: LayerId, key: KeyIndex) -> Action;   // NoOp if layer >= L
}

#[derive(Clone, Copy, Default, Debug)]
pub struct LayerState {
    held: [u8; MAX_LAYERS],   // count of MO keys holding each layer
    toggled: u8,              // bit n = layer n toggled on
}

impl LayerState {
    pub fn hold(&mut self, layer: LayerId);
    pub fn release(&mut self, layer: LayerId);       // saturating at 0
    pub fn toggle(&mut self, layer: LayerId);
    pub fn is_active(&self, layer: LayerId) -> bool; // layer 0 always true
}

/// Highest active layer whose action is not Transparent. All Transparent: NoOp.
pub fn resolve<const L: usize>(keymap: &Keymap<L>, layers: &LayerState, key: KeyIndex) -> Action;
```

Held counts, not a bitmask, for momentary layers. Reason: two keys bound to `MO(1)`, both held, then one released, must leave layer 1 active.

### `engine`

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyEvent { pub key: KeyIndex, pub pressed: bool, pub at: Millis }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command { EnterBootloader, ClearHostBond }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Output {
    pub keyboard: Option<KeyboardReport>,   // Some only when it differs from the last one
    pub consumer: Option<ConsumerReport>,   // Some only when it differs from the last one
    pub command: Option<Command>,
}

pub struct Engine<'k, const L: usize> {
    keymap: &'k Keymap<L>,
    layers: LayerState,
    held: [Action; KEY_COUNT],     // action resolved at press time; NoOp when not held
    pressed: [bool; KEY_COUNT],   // physical down-state, including NoOp actions
    order: PressOrder,             // held Key actions, oldest first, max 38
    last_keyboard: KeyboardReport,
    last_consumer: ConsumerReport,
}

impl<'k, const L: usize> Engine<'k, L> {
    pub const fn new(keymap: &'k Keymap<L>) -> Engine<'k, L>;
    pub fn process(&mut self, event: KeyEvent) -> Output;
    /// Release every held key of one half. Used when the split link drops.
    pub fn release_side(&mut self, side: Side, at: Millis) -> Output;
    /// The reports for the current state. Used to resync a transport after a switch.
    pub fn current(&self) -> (KeyboardReport, ConsumerReport);
}
```

Rules for `process`:

`pressed` tracks physical down-state separately from `held`: a held `NoOp` action is otherwise indistinguishable from a key that is not held, so the bitmap is required for duplicate-event suppression.

1. A press of a key that is already held, or a release of a key that is not held, returns `Output::default()`.
2. On press, the engine resolves the action with `resolve` and stores it in `held[key]`. On release, it uses the stored action, not a fresh lookup. Reason: a key pressed on layer 1 must release its layer-1 action even if layer 1 turned off in between; otherwise keys stick.
3. `Key`: push onto `order`. `MomentaryLayer`: `layers.hold`. `ToggleLayer`: `layers.toggle` on press, nothing on release. `Consumer`: the consumer report becomes this usage; on release it becomes 0 only if this usage is still the current one. `Bootloader` and `ClearHostBond`: emit the command on press only. `NoOp` and `Transparent` (cannot reach here; `resolve` maps it to `NoOp`): nothing.
4. The keyboard report is rebuilt from `held` and `order` after every event:
   - `mods` = OR of `mods` of every held `Key`.
   - `keys` = the first 6 distinct non-zero `code`s in `order`, oldest first. Remaining slots are 0.
   - A 7th simultaneous key is left out until a slot frees. Reason: this matches 6-key rollover in the boot protocol, and the press-order rule keeps an older key from disappearing when a newer one arrives.

`PressOrder` is a private fixed array `[KeyIndex; KEY_COUNT]` with a length. Removal shifts the tail. Reason: at most 38 entries; shifting is cheaper than any linked structure and has no unsafe code.

### `hid`

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KeyboardReport { pub mods: Mods, pub keys: [KeyCode; 6] }
impl KeyboardReport {
    pub const EMPTY: KeyboardReport;
    pub const fn to_bytes(&self) -> [u8; 8];     // [mods, 0, k0, k1, k2, k3, k4, k5]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ConsumerReport(pub ConsumerUsage);
impl ConsumerReport { pub const fn to_bytes(&self) -> [u8; 2]; }   // little endian

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HidReport { Keyboard(KeyboardReport), Consumer(ConsumerReport) }

pub const USB_KEYBOARD_DESCRIPTOR: [u8; 65];
pub const USB_CONSUMER_DESCRIPTOR: [u8; 23];
pub const BLE_REPORT_MAP: [u8; 92];
pub const BLE_KEYBOARD_REPORT_ID: u8 = 1;
pub const BLE_CONSUMER_REPORT_ID: u8 = 2;
```

The descriptor bytes are listed in `06-usb-hid.md`. They live in the core so the USB and BLE code share one tested definition.

### `split`

Format and receiver logic for the split link. Full protocol in `08-split-link.md`.

```rust
pub const SPLIT_PROTOCOL_VERSION: u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SplitMessage { pub seq: u8, pub state: MatrixBits }

impl SplitMessage {
    pub const LEN: usize = 5;
    pub const fn encode(&self) -> [u8; Self::LEN];
    pub fn decode(bytes: &[u8]) -> Result<SplitMessage, SplitDecodeError>;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SplitDecodeError { WrongLength, UnknownVersion, ReservedBitsSet }

/// Left-half state of the remote matrix.
#[derive(Default)]
pub struct SplitReceiver { state: MatrixBits, last_seq: Option<u8>, gaps: u32 }

impl SplitReceiver {
    /// Returns (old, new) stable state; the caller turns the difference into key events.
    pub fn accept(&mut self, msg: SplitMessage) -> (MatrixBits, MatrixBits);
    /// Link lost: returns the state that was pressed, and clears it.
    pub fn reset(&mut self) -> MatrixBits;
    pub const fn gaps(&self) -> u32;       // count of skipped sequence numbers, for diag
}
```

### `bond`

Hardware-free bond-store format. The firmware's `storage.rs` moves the bytes to and from flash. Layout in `09-memory.md`.

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PeerRole { Host, SplitPeer }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BondSecurity { Encrypted, Authenticated }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BondRecord {
    pub address_kind: u8,          // 0 public, 1 random
    pub address: [u8; 6],
    pub ltk: [u8; 16],
    pub irk: Option<[u8; 16]>,
    pub security: BondSecurity,
    pub client_table: [u8; 64],    // TrouBLE ClientAttTable raw bytes (CCCD state)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StoreImage { pub generation: u32, pub host: Option<BondRecord>, pub split: Option<BondRecord> }

impl StoreImage {
    pub const ENCODED_LEN: usize = 240;
    pub fn encode(&self) -> [u8; Self::ENCODED_LEN];
    pub fn decode(bytes: &[u8]) -> Result<StoreImage, ImageError>;
    /// The image to write next: generation + 1.
    pub fn next(&self) -> StoreImage;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ImageError { Erased, BadMagic, BadCrc, BadField }

/// Of two page reads, the valid image with the higher generation, and its page (0 or 1).
pub fn pick_current(a: Result<StoreImage, ImageError>, b: Result<StoreImage, ImageError>)
    -> Option<(u8, StoreImage)>;

/// CRC-32 (IEEE 802.3, reflected, init and xorout 0xFFFF_FFFF), bitwise, no table.
pub fn crc32(data: &[u8]) -> u32;
```

### `route` (added in M7)

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UsbState { Detached, Powered, Configured, Suspended }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BleState { Off, Advertising, Connected, Ready }   // Ready = encrypted, CCCDs restored

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transport { None, Usb, Ble }

pub struct Router { usb: UsbState, ble: BleState, current: Transport }

/// What the caller must send after a state change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Switch { pub release_on: Option<Transport>, pub resync_on: Option<Transport> }

impl Router {
    pub const fn new() -> Router;
    pub fn set_usb(&mut self, state: UsbState) -> Switch;
    pub fn set_ble(&mut self, state: BleState) -> Switch;
    pub const fn transport(&self) -> Transport;
}
```

Rules in `07-ble.md`, "Output routing".

### `battery` (added in M6)

```rust
/// SAADC raw value (12 bit, gain 1/6, 0.6 V reference) to battery millivolts through the 1 MΩ / 510 kΩ divider.
pub fn raw_to_battery_mv(raw: i16) -> u16;
/// Rough LiPo state of charge from resting voltage, 0..=100.
pub fn lipo_percent(mv: u16) -> u8;
```

Both are moved from `battery-test` unchanged, so their behaviour is already proven on hardware. `battery-test` keeps its own copy (**decided**: the existing binaries stay; a later cleanup may switch it to `totem-core`).

## Host tests

Run with `cd totem-core && cargo test`. Each module has a `#[cfg(test)] mod tests` for unit cases. `tests/engine_scenarios.rs` drives the public API with event sequences.

| Module | Required test cases |
| ------ | ------------------- |
| `time` | `since` across the `u32` wrap. |
| `geometry` | `LAYOUT` and `from_matrix` are inverse for all 38 keys. `(3, 1)` rejected. `MatrixBits::from_raw` masks bit 16 and bits 20+. `diff_events` order and sides. |
| `debounce` | Eager press on first scan. Bounce inside lockout ignored, for press and release. Change accepted on scan `lockout_scans + 1`. `is_settled` false during release lockout. Two keys with independent lockouts. |
| `keycode` | Every entry in `NAMES` round-trips through `parse_key`. `NAMES` is sorted and has no duplicates. Each `KeyParseError` variant has one failing input. `suggest("KC_ESCC") == Some("KC_ESC")`. German aliases map to the usages in `03-configuration.md`. |
| `action` | `size_of::<Action>() <= 4`. |
| `keymap` | Transparent falls through. All-transparent resolves to `NoOp`. Two `MO(1)` keys: release one, layer stays. `TG` on/off. |
| `engine` | Press/release one key: report then empty report. Modifier key alone: mods byte only. `RALT(KC_8)`: mods and code together. 7 keys held: 6 in report, 7th appears when one releases. Key pressed on layer 1, `MO` released first, then key released: the layer-1 code leaves the report. Duplicate press ignored. Consumer press/release. `QK_BOOT` emits `Command::EnterBootloader` once. `release_side(Right)` releases only right keys. No `Output` when nothing changed. |
| `hid` | Descriptor lengths. `to_bytes` layout. Report IDs inside `BLE_REPORT_MAP` at the expected offsets. |
| `split` | Encode/decode round trip. Each `SplitDecodeError`. Sequence gap counting across the `u8` wrap. `reset` returns pressed bits. |
| `route` | USB wins over BLE. `Suspended` stays `Usb`. Each switch returns the right `release_on`/`resync_on`. `None` to `Ble` resyncs without a release. |
| `battery` | The `battery-test` curve end points (3300 mV = 0 %, 4200 mV = 100 %) and one interpolated point. Negative raw value clamps to 0 mV. |
| `bond` | Encode/decode round trip with and without each record. All-`0xFF` input is `Erased`. One flipped bit is `BadCrc`. `pick_current` for: both valid (higher generation wins), one valid, none valid. Generation wrap needs no test: at one write per day it takes 11 million years. `crc32(b"123456789") == 0xCBF4_3926`. |

Test naming: `fn <unit>_<condition>_<expected>()`, for example `debounce_bounce_inside_lockout_is_ignored`. Details in `14-style-guide.md`.
