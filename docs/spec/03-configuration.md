# 03 Configuration pipeline

**Decided:** TOML file, parsed by `build.rs`, emitted as generated Rust. Parse errors fail the build with a clear message. The TOML holds the keymap, the debounce time and the BLE device name. Pin maps stay in Rust. QMK-like key names, one string per key. Unknown names are a build error. Keycodes are HID usages; the host layout maps them to characters.

## File location (proposed)

- Default path: `totem-firmware/config/totem.toml`.
- Override: environment variable `TOTEM_CONFIG` with an absolute path or a path relative to `totem-firmware/`. Reason: a second keymap can be tested without editing the default.
- `build.rs` prints `cargo::rerun-if-changed=<path>` and `cargo::rerun-if-env-changed=TOTEM_CONFIG`.

## TOML schema (proposed)

```toml
version = 1                  # schema version; only 1 is accepted

[device]
name = "TOTEM"               # BLE GAP device name (the USB product string is fixed, see 06-usb-hid.md)

[timing]
debounce_ms = 5              # eager debounce lockout

[[layer]]                    # first [[layer]] is layer 0 (base)
name = "base"
keys = [ ... ]               # exactly 38 strings, key index order

[[layer]]
name = "nav"
keys = [ ... ]
```

| Field | Type | Rule | Reason for the rule |
| ----- | ---- | ---- | ------------------- |
| `version` | integer | `== 1` | Later schema changes get a clear error, not a silent misread. |
| `device.name` | string | ASCII 0x20..=0x7E, length 1..=16 | Advertising data has 31 bytes. Flags (3) + appearance (4) + HID service UUID (4) + name header (2) leave 18; 16 keeps 2 bytes spare. |
| `timing.debounce_ms` | integer | 1..=20 | 0 disables debounce; above 20 ms adds felt latency to repeated taps. |
| `layer` | array of tables | 1..=8 entries | `LayerState` uses a `u8` bitmask. |
| `layer.name` | string | `[a-z][a-z0-9_]{0,15}`, unique | Used in error messages and generated comments. |
| `layer.keys` | array of strings | exactly 38 | One string per key index. |

Every table uses `#[serde(deny_unknown_fields)]`. Reason: a typo in a field name (`debounce_ns`) must fail, not fall back to a default. No field has a default: a missing field is an error.

## Key index order in `keys`

The 38 strings follow the key index (ZMK order, full table in `04-hardware-map.md`):

```text
 0  1  2  3  4        5  6  7  8  9          row 0: 5 left, 5 right
10 11 12 13 14       15 16 17 18 19          row 1
20 21 22 23 24 25   26 27 28 29 30 31        row 2: 20 and 31 are the outer pinky keys
         32 33 34   35 36 37                 thumbs: 32 left outer .. 34 left inner,
                                                     35 right inner .. 37 right outer
```

Write the TOML array in this shape, one row per line. `build.rs` ignores whitespace, but the shape keeps reviews readable.

## Key names for v1

Grammar:

```text
key       = plain | layer_fn | mod_fn
plain     = NAME                                  ; from the tables below
layer_fn  = ("MO" | "TG") "(" DIGITS ")"          ; layer index, < layer count
mod_fn    = MODFN "(" (plain_key | mod_fn) ")"    ; plain_key: a name that maps to Action::Key
MODFN     = "LCTL" | "LSFT" | "LALT" | "LGUI" | "RCTL" | "RSFT" | "RALT" | "RGUI"
          | "C" | "S" | "A" | "G" | "ALGR"        ; QMK short forms: C=LCTL S=LSFT A=LALT G=LGUI ALGR=RALT
```

No spaces are allowed inside a key string. Nested modifier functions combine: `LSFT(RALT(KC_4))`.

Modded keys (`RALT(KC_8)`, `S(KC_1)`) are **proposed** for v1 as part of "modifiers". Reason: German brackets and `@` need AltGr, and a modded key costs only the `mods` byte that `Action::Key` already has. The mods are held only while the key is held.

### Special

| Name | Action |
| ---- | ------ |
| `KC_NO`, `XXXXXXX` | `NoOp` |
| `KC_TRNS`, `KC_TRANSPARENT`, `_______` | `Transparent` |
| `QK_BOOT`, `QK_BOOTLOADER` | `Bootloader` (reboot into UF2) |
| `BT_CLR` | `ClearHostBond` (forget the bonded BLE host) |

### Keyboard page (0x07), US-labelled

Long and short QMK names are both accepted.

| Names | Usage |
| ----- | ----- |
| `KC_A` .. `KC_Z` | 0x04 .. 0x1D |
| `KC_1` .. `KC_9`, `KC_0` | 0x1E .. 0x26, 0x27 |
| `KC_ENTER` `KC_ENT` | 0x28 |
| `KC_ESCAPE` `KC_ESC` | 0x29 |
| `KC_BACKSPACE` `KC_BSPC` | 0x2A |
| `KC_TAB` | 0x2B |
| `KC_SPACE` `KC_SPC` | 0x2C |
| `KC_MINUS` `KC_MINS` | 0x2D |
| `KC_EQUAL` `KC_EQL` | 0x2E |
| `KC_LEFT_BRACKET` `KC_LBRC` | 0x2F |
| `KC_RIGHT_BRACKET` `KC_RBRC` | 0x30 |
| `KC_BACKSLASH` `KC_BSLS` | 0x31 |
| `KC_NONUS_HASH` `KC_NUHS` | 0x32 |
| `KC_SEMICOLON` `KC_SCLN` | 0x33 |
| `KC_QUOTE` `KC_QUOT` | 0x34 |
| `KC_GRAVE` `KC_GRV` | 0x35 |
| `KC_COMMA` `KC_COMM` | 0x36 |
| `KC_DOT` | 0x37 |
| `KC_SLASH` `KC_SLSH` | 0x38 |
| `KC_CAPS_LOCK` `KC_CAPS` | 0x39 |
| `KC_F1` .. `KC_F12` | 0x3A .. 0x45 |
| `KC_PRINT_SCREEN` `KC_PSCR` | 0x46 |
| `KC_SCROLL_LOCK` `KC_SCRL` | 0x47 |
| `KC_PAUSE` `KC_PAUS` | 0x48 |
| `KC_INSERT` `KC_INS` | 0x49 |
| `KC_HOME` | 0x4A |
| `KC_PAGE_UP` `KC_PGUP` | 0x4B |
| `KC_DELETE` `KC_DEL` | 0x4C |
| `KC_END` | 0x4D |
| `KC_PAGE_DOWN` `KC_PGDN` | 0x4E |
| `KC_RIGHT` `KC_RGHT` | 0x4F |
| `KC_LEFT` | 0x50 |
| `KC_DOWN` | 0x51 |
| `KC_UP` | 0x52 |
| `KC_NUM_LOCK` `KC_NUM` | 0x53 |
| `KC_KP_SLASH` `KC_PSLS` | 0x54 |
| `KC_KP_ASTERISK` `KC_PAST` | 0x55 |
| `KC_KP_MINUS` `KC_PMNS` | 0x56 |
| `KC_KP_PLUS` `KC_PPLS` | 0x57 |
| `KC_KP_ENTER` `KC_PENT` | 0x58 |
| `KC_KP_1` .. `KC_KP_9` (`KC_P1` .. `KC_P9`) | 0x59 .. 0x61 |
| `KC_KP_0` `KC_P0` | 0x62 |
| `KC_KP_DOT` `KC_PDOT` | 0x63 |
| `KC_NONUS_BACKSLASH` `KC_NUBS` | 0x64 |
| `KC_APPLICATION` `KC_APP` | 0x65 |
| `KC_F13` .. `KC_F24` | 0x68 .. 0x73 |

### Modifiers

A modifier name maps to `Action::Key { mods: <bit>, code: KeyCode(0) }`.

| Names | Bit |
| ----- | --- |
| `KC_LEFT_CTRL` `KC_LCTL` `LCTL` | `LCTRL` |
| `KC_LEFT_SHIFT` `KC_LSFT` `LSFT` | `LSHIFT` |
| `KC_LEFT_ALT` `KC_LALT` `KC_LOPT` `LALT` | `LALT` |
| `KC_LEFT_GUI` `KC_LGUI` `KC_LCMD` `KC_LWIN` `LGUI` | `LGUI` |
| `KC_RIGHT_CTRL` `KC_RCTL` `RCTL` | `RCTRL` |
| `KC_RIGHT_SHIFT` `KC_RSFT` `RSFT` | `RSHIFT` |
| `KC_RIGHT_ALT` `KC_RALT` `KC_ALGR` `RALT` | `RALT` (AltGr on a German host) |
| `KC_RIGHT_GUI` `KC_RGUI` `KC_RCMD` `KC_RWIN` `RGUI` | `RGUI` |

The bare forms (`LSFT`) come from the decided examples. As a plain key, `LSFT` is a modifier key. Followed by `(`, it is a modifier function. The parser tells them apart by the next character.

### Consumer page (0x0C)

| Names | Usage |
| ----- | ----- |
| `KC_MEDIA_PLAY_PAUSE` `KC_MPLY` `MEDIA_PLAY` | 0x00CD |
| `KC_MEDIA_NEXT_TRACK` `KC_MNXT` `MEDIA_NEXT` | 0x00B5 |
| `KC_MEDIA_PREV_TRACK` `KC_MPRV` `MEDIA_PREV` | 0x00B6 |
| `KC_MEDIA_STOP` `KC_MSTP` `MEDIA_STOP` | 0x00B7 |
| `KC_AUDIO_MUTE` `KC_MUTE` | 0x00E2 |
| `KC_AUDIO_VOL_UP` `KC_VOLU` | 0x00E9 |
| `KC_AUDIO_VOL_DOWN` `KC_VOLD` | 0x00EA |
| `KC_BRIGHTNESS_UP` `KC_BRIU` | 0x006F |
| `KC_BRIGHTNESS_DOWN` `KC_BRID` | 0x0070 |

### German aliases (`DE_*`, proposed)

The names and mappings follow QMK's `keymap_german.h`. A `DE_` name says which character a German host layout types. It maps to the US-labelled usage (and modifiers) that produce it.

| Name | Types | Maps to |
| ---- | ----- | ------- |
| `DE_A` .. `DE_X` (not Y, Z) | a .. x | `KC_A` .. `KC_X` |
| `DE_Y` | y | `KC_Z` |
| `DE_Z` | z | `KC_Y` |
| `DE_1` .. `DE_0` | 1 .. 0 | `KC_1` .. `KC_0` |
| `DE_CIRC` | ^ (dead) | `KC_GRV` |
| `DE_SS` | ß | `KC_MINS` |
| `DE_ACUT` | ´ (dead) | `KC_EQL` |
| `DE_UDIA` | ü | `KC_LBRC` |
| `DE_PLUS` | + | `KC_RBRC` |
| `DE_ODIA` | ö | `KC_SCLN` |
| `DE_ADIA` | ä | `KC_QUOT` |
| `DE_HASH` | # | `KC_NUHS` |
| `DE_LABK` | < | `KC_NUBS` |
| `DE_COMM` | , | `KC_COMM` |
| `DE_DOT` | . | `KC_DOT` |
| `DE_MINS` | - | `KC_SLSH` |
| `DE_DEG` | ° | `LSFT(KC_GRV)` |
| `DE_EXLM` | ! | `LSFT(KC_1)` |
| `DE_DQUO` | " | `LSFT(KC_2)` |
| `DE_SECT` | § | `LSFT(KC_3)` |
| `DE_DLR` | $ | `LSFT(KC_4)` |
| `DE_PERC` | % | `LSFT(KC_5)` |
| `DE_AMPR` | & | `LSFT(KC_6)` |
| `DE_SLSH` | / | `LSFT(KC_7)` |
| `DE_LPRN` | ( | `LSFT(KC_8)` |
| `DE_RPRN` | ) | `LSFT(KC_9)` |
| `DE_EQL` | = | `LSFT(KC_0)` |
| `DE_QUES` | ? | `LSFT(KC_MINS)` |
| `DE_GRV` | \` (dead) | `LSFT(KC_EQL)` |
| `DE_ASTR` | * | `LSFT(KC_RBRC)` |
| `DE_QUOT` | ' | `LSFT(KC_NUHS)` |
| `DE_RABK` | > | `LSFT(KC_NUBS)` |
| `DE_SCLN` | ; | `LSFT(KC_COMM)` |
| `DE_COLN` | : | `LSFT(KC_DOT)` |
| `DE_UNDS` | _ | `LSFT(KC_SLSH)` |
| `DE_SUP2` | ² | `RALT(KC_2)` |
| `DE_SUP3` | ³ | `RALT(KC_3)` |
| `DE_LCBR` | { | `RALT(KC_7)` |
| `DE_LBRC` | [ | `RALT(KC_8)` |
| `DE_RBRC` | ] | `RALT(KC_9)` |
| `DE_RCBR` | } | `RALT(KC_0)` |
| `DE_BSLS` | \ | `RALT(KC_MINS)` |
| `DE_AT` | @ | `RALT(KC_Q)` |
| `DE_EURO` | € | `RALT(KC_E)` |
| `DE_TILD` | ~ | `RALT(KC_RBRC)` |
| `DE_PIPE` | \| | `RALT(KC_NUBS)` |
| `DE_MICR` | µ | `RALT(KC_M)` |

## German-layout keycode rules

1. The firmware sends HID usages. It never sends characters. The host's keyboard layout setting turns usages into characters (**decided**).
2. `KC_` names are US-labelled usages. With the host set to German, `KC_Z` types `y` and `KC_Y` types `z` (**decided**).
3. `DE_` names say what a German host types. `DE_Z` is `KC_Y` (**proposed**: aliases make the TOML read like the printed key).
4. The default keymap uses `DE_` names for every key that types a character, and `KC_` names for keys that do not (Tab, Space, arrows, modifiers). Reason: one rule per key class, so a reader never has to translate.
5. `RALT` is AltGr on a German host. `DE_AT` is `RALT(KC_Q)`. On a macOS host with the German layout, `@` is Option+L, not AltGr+Q; the `DE_` AltGr aliases target Windows and Linux German layouts. This is a host-layout fact; the firmware does not adapt.
6. Dead keys (`DE_CIRC`, `DE_ACUT`, `DE_GRV`) behave as on a German keyboard: the host waits for the next key.

## `build.rs` stages (proposed)

The stages live in the host library `totem-config` (`01-architecture.md`). Its entry point:

```rust
/// Turn TOML source into the text of `config.rs`. `path` is used only in messages.
pub fn generate(source: &str, path: &str) -> Result<String, Vec<ConfigError>>;

pub struct ConfigError { pub message: String }   // Display prints `message` unchanged
```

`build.rs` keeps the existing `memory.x` copy, does stage 1 itself, calls `generate` for stages 2 to 4, prints each `ConfigError` as `cargo::error=<message>`, and writes the result. Each stage collects all its errors before the build stops. Reason: one build shows every mistake in the file, not one per run.

1. **Locate.** Resolve the path. Print the `rerun-if` lines. Read the file. Error: `cannot read <path>: <io error>`.
2. **Parse.** `toml::from_str::<ConfigFile>` with `serde` derive and `deny_unknown_fields`. The `toml` error already holds line and column; print it after the path.
3. **Validate.** Check every rule in the schema table. For every key string, call `totem_core::keycode::parse_key(text, layer_count)`.
4. **Emit.** Write `$OUT_DIR/config.rs`. Write the file only if its content changed. Reason: an unchanged file keeps the firmware crate from recompiling.

Warnings (`cargo::warning=`), not errors:

- A layer above 0 that no `MO` or `TG` key reaches. Reason: dead layers cost flash and usually mean a typo in a layer number.
- A layer above 0 whose `MO` key position on that layer is not `_______`. Reason: the engine handles it, but the key on the target layer is unreachable while the layer key is held.

Dependencies of `totem-config`: `toml` (1.x), `serde` with `derive`, and `totem-core` by path. The firmware's only build-dependency is `totem-config`. All of it is host-only and adds nothing to the firmware image. Rejected alternative: a hand-written TOML subset parser. It would save build time but needs its own tests and gives worse error positions.

## Error messages (proposed)

Format: `<path>: <location>: <problem>`. `<location>` names the layer by name and the key by index and position. Every message is emitted with `cargo::error=`, which Cargo shows as `error: totem-firmware@0.1.0: ...` (checked on `cargo 1.100.1`). `totem-config/tests/errors.rs` has one test per row below that asserts the exact message.

| Case | Message |
| ---- | ------- |
| Missing file | `config/totem.toml: cannot read file: No such file or directory (os error 2)` |
| TOML syntax | `config/totem.toml: TOML parse error at line 12, column 5: <toml message>` |
| Unknown field | `config/totem.toml: TOML parse error at line 7, column 1: unknown field `debounce_ns`, expected `debounce_ms`` |
| Wrong version | `config/totem.toml: version: expected 1, found 2` |
| Bad name | `config/totem.toml: device.name: must be 1..=16 printable ASCII characters, found 23` |
| Debounce range | `config/totem.toml: timing.debounce_ms: must be 1..=20, found 0` |
| Key count | `config/totem.toml: layer "nav": expected 38 keys, found 37` |
| Unknown key | `config/totem.toml: layer "nav" key 17 (right row 1 col 2): unknown key name "KC_LFET" (did you mean "KC_LEFT"?)` |
| Layer range | `config/totem.toml: layer "base" key 33 (left row 3 col 3): MO(2) refers to layer 2, but only layers 0..=1 exist` |
| Bad function | `config/totem.toml: layer "base" key 4 (left row 0 col 4): LSFT(MO(1)): a modifier function takes a key, not a layer function` |
| Duplicate layer | `config/totem.toml: layer 1: name "nav" is already used by layer 0` |

## Generated Rust (proposed)

`$OUT_DIR/config.rs`, included by `src/bin/totem/config.rs` with `include!(concat!(env!("OUT_DIR"), "/config.rs"));`.

```rust
// @generated by build.rs from config/totem.toml. Do not edit.
use totem_core::action::{Action, LayerId};
use totem_core::keycode::{ConsumerUsage, KeyCode, Mods};
use totem_core::keymap::Keymap;

pub const DEVICE_NAME: &str = "TOTEM";
pub const DEBOUNCE_MS: u8 = 5;
pub const LAYER_COUNT: usize = 2;

pub static KEYMAP: Keymap<LAYER_COUNT> = Keymap::new([
    // layer 0 "base"
    [
        Action::Key { mods: Mods(0x00), code: KeyCode(0x14) }, //  0 DE_Q
        Action::Key { mods: Mods(0x00), code: KeyCode(0x1A) }, //  1 DE_W
        // ... one line per key ...
        Action::MomentaryLayer(LayerId(1)),                    // 33 MO(1)
        // ...
    ],
    // layer 1 "nav"
    [
        // ...
    ],
]);
```

Rules for the generator:

- Output is deterministic: the same TOML gives byte-identical output.
- Every action line ends with a comment holding the key index and the source string.
- The generated file passes `cargo clippy -- -D warnings` without any `allow`. If a lint fires, fix the generator.
- `KEYMAP` is a `static`, not a `const`. Reason: a `static` has one copy in flash; a `const` may be inlined at every use.

## Default keymap (proposed)

The base layer is QWERTZ (**decided**). The `nav` layer content is an open item in `docs/decisions.md`; this is the recommended answer (see `13-risks-and-questions.md`, Q4).

Design reasons:

- v1 has no mod-tap, so modifiers need their own keys. Shift and Ctrl sit on thumbs; Gui and Alt sit on the `nav` home row, so they work while the `nav` thumb is held.
- ä and ö are on the base layer. ü and ß are on `nav`. Reason: 32 base slots must hold 26 letters, 3 punctuation keys and the most frequent umlauts; ß is the least frequent of the four.
- Numbers sit on the `nav` top row. With Shift held, they give the German shifted symbols (`!"§$%&/()=`).
- `BT_CLR` sits on the `nav` outer pinky key, where it needs two deliberate keys.

```toml
version = 1

[device]
name = "TOTEM"

[timing]
debounce_ms = 5

[[layer]]
name = "base"
keys = [
    "DE_Q",    "DE_W",    "DE_E",    "DE_R",    "DE_T",         "DE_Z",    "DE_U",    "DE_I",    "DE_O",    "DE_P",
    "DE_A",    "DE_S",    "DE_D",    "DE_F",    "DE_G",         "DE_H",    "DE_J",    "DE_K",    "DE_L",    "DE_ODIA",
    "KC_TAB",  "DE_Y",    "DE_X",    "DE_C",    "DE_V",    "DE_B",    "DE_N",    "DE_M",    "DE_COMM", "DE_DOT",  "DE_MINS", "DE_ADIA",
                          "KC_LCTL", "MO(1)",   "KC_SPC",       "KC_LSFT", "KC_BSPC", "KC_ENT",
]

[[layer]]
name = "nav"
keys = [
    "DE_1",    "DE_2",    "DE_3",    "DE_4",    "DE_5",         "DE_6",    "DE_7",    "DE_8",    "DE_9",    "DE_0",
    "KC_LGUI", "KC_LALT", "KC_LSFT", "KC_LCTL", "KC_ESC",       "KC_LEFT", "KC_DOWN", "KC_UP",   "KC_RGHT", "DE_UDIA",
    "BT_CLR",  "KC_MPRV", "KC_VOLD", "KC_VOLU", "KC_MNXT", "KC_MPLY", "KC_HOME", "KC_PGDN", "KC_PGUP", "KC_END",  "DE_SS",   "KC_RALT",
                          "_______", "_______", "_______",      "_______", "KC_DEL",  "_______",
]
```

Picture of the result on a German host:

```text
base                                              nav (hold left middle thumb)
 q  w  e  r  t        z  u  i  o  p                1  2  3  4  5        6  7  8  9  0
 a  s  d  f  g        h  j  k  l  ö               Gui Alt Sft Ctl Esc   ←  ↓  ↑  →  ü
Tab y x  c  v  b      n  m  ,  .  -  ä        BTclr ⏮ V- V+ ⏭ ⏯    Home PgDn PgUp End ß AltGr
       Ctl [nav] Spc   Sft Bsp Ent                    ▽   ▽   ▽     ▽  Del  ▽
```
