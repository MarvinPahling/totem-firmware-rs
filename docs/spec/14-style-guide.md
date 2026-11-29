# 14 Style guide

Binding for all code in `totem-core`, `totem-config` and `totem-firmware/src/bin/totem/`. The existing `src/main.rs` and `src/bin/battery-test/` are exempt until someone touches them for another reason.

Status: **proposed** throughout. A rule changes by editing this file in its own commit, with the reason.

## 1. Principles

1. **Minimal.** Every line, dependency, task and byte earns its place. When two designs work, pick the one with fewer moving parts.
2. **Logic in the core, glue in the firmware.** If a function decides keyboard behaviour, it belongs in `totem-core` with a host test.
3. **Make wrong states unrepresentable.** Use types whose constructors check ranges (`KeyIndex`, `MatrixPos`) so later code needs no checks.
4. **Explicit over clever.** A reader with the datasheet and this spec understands each line without running it.
5. **Measured.** Size, stack and current claims come with a number and the command that produced it.

## 2. Toolchain and formatting

- Toolchain pinned in `rust-toolchain.toml` (`10-build-and-tooling.md`). Edition 2024 in every package.
- `cargo fmt` with the root `rustfmt.toml`. Formatted code is a check, not a suggestion: `just check` runs `cargo fmt --check`.
- Import order: `core`, then external crates, then `crate::`, one group each, separated by a blank line. rustfmt sorts inside each group.
- One `use` per path root; nested braces are fine (`use embassy_nrf::{gpio, pac};`). No glob imports except `trouble_host::prelude::*` (that crate's documented way) and `super::*` inside `mod tests`.

## 3. Lints

Each package's `Cargo.toml` has a `[lints]` table. `just check` runs clippy with `-D warnings`, so every `warn` below fails the check.

Shared base (all three packages):

```toml
[lints.rust]
unsafe_op_in_unsafe_fn = "deny"
missing_debug_implementations = "warn"
unused_qualifications = "warn"
rust_2018_idioms = { level = "warn", priority = -1 }

[lints.clippy]
all      = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
module_name_repetitions = "allow"   # `debounce::Debouncer` reads fine
must_use_candidate      = "allow"   # noisy on small getters; use #[must_use] where ignoring is a bug
unwrap_used             = "warn"
dbg_macro               = "warn"
todo                    = "warn"
unimplemented           = "warn"
allow_attributes        = "warn"    # use #[expect(...)], which fails when the lint stops firing
allow_attributes_without_reason = "warn"
std_instead_of_core     = "warn"
alloc_instead_of_core   = "warn"
```

Additions per package:

| Package | Lint | Level | Reason |
| ------- | ---- | ----- | ------ |
| `totem-core` | `rust::unsafe_code` | `forbid` | Nothing in the core needs it. |
| `totem-core` | `rust::missing_docs` | `warn` | Every public item is part of a mission contract. |
| `totem-core` | `clippy::expect_used`, `clippy::panic`, `clippy::indexing_slicing` | `warn` | The core never panics on input (`02-core-crate.md`). Tests opt out through `totem-core/clippy.toml`: `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests`, `allow-indexing-slicing-in-tests` (all `true`; checked on clippy 1.100.1). |
| `totem-config` | `rust::unsafe_code` | `forbid` | Host text processing. |
| `totem-firmware` | `clippy::undocumented_unsafe_blocks` | `warn` | Every `unsafe` block carries a `// SAFETY:` comment. |
| `totem-firmware` | `clippy::multiple_unsafe_ops_per_block` | `warn` | One justified operation per block. |
| `totem-firmware` | `clippy::large_futures` | `warn`, with `future-size-threshold = 4096` in `clippy.toml` | A task future above 4 KiB is a RAM cost a reviewer must see. |

Suppressing a lint: `#[expect(clippy::lint_name, reason = "one sentence")]` on the smallest item. Never at crate level in the firmware, except in the generated-code module if a future `rustc` lint fires there (and then the generator gets fixed next).

## 4. Naming

| Item | Rule | Example |
| ---- | ---- | ------- |
| Types, traits | `UpperCamelCase`, nouns | `KeyEvent`, `StoreImage` |
| Functions, methods | `snake_case`, verbs for actions, nouns for getters | `scan()`, `stable()` |
| Constants and statics | `SCREAMING_SNAKE_CASE`, unit suffix for quantities | `DEBOUNCE_MS`, `SETTLE_CYCLES`, `ADV_FAST_INTERVAL` |
| Quantities in variables and fields | unit suffix unless the type carries it | `timeout_ms: u32`, but `timeout: Duration` |
| Channels and signals | what flows, plural for queues | `KEY_EVENTS`, `USB_REPORTS`, `USB_WAKE` |
| Tasks | `<thing>_task` | `matrix_task` |
| Modules | one owned concept, singular | `matrix`, `storage` |
| Cargo features | lowercase, hyphenated; internal ones start with `_` | `left`, `erase-bonds`, `_side` |
| Tests | `<unit>_<condition>_<expected>` | `engine_release_after_layer_off_releases_layer_code` |
| Booleans | a question: `is_`, `has_`, or a state adjective | `is_settled()`, `pressed` |

Use the glossary terms (`00-conventions.md`) in names. A `KeyIndex` variable is `key`, never `pos` or `k2`. A `MatrixPos` is `pos`.

## 5. Types and APIs

- Newtypes for domain values: `KeyIndex(u8)`, `LayerId(u8)`, `Millis(u32)`. A raw `u8` crosses a module boundary only as a byte in a wire format.
- Enums instead of boolean parameters. `release_side(Side::Right, now)`, never `release(true, now)`.
- Constructors validate and return `Option` or `Result`. Fields are private when they carry an invariant; plain data (`KeyEvent`) may have public fields.
- Small value types derive `Clone, Copy, PartialEq, Eq, Debug`. `Debug` is derived for tests; firmware code never formats it (section 9).
- `const fn` for constructors and pure functions where the compiler allows it. Reason: tables such as `KEYMAP` and `LAYOUT` build at compile time.
- `#[must_use]` on functions whose result is the whole point of the call and easy to drop by mistake (`Debouncer::update`, `Engine::process`, `Router::set_usb`).
- No trait unless there are two implementations or a test double needs it. The bond store's flash access is a trait (`embedded_storage_async::nor_flash::NorFlash`) because host tests use a RAM fake.
- Firmware tasks are not generic. Embassy tasks cannot be generic; use concrete type aliases (`type UsbDriver = Driver<'static, &'static SoftwareVbusDetect>;`).

## 6. Errors and panics

- `totem-core` and `totem-config` return `Result` with a small `Copy` error enum per module (`KeyParseError`, `ImageError`). No `Box<dyn Error>`, no string errors in the core.
- `totem-config` errors carry the full user-facing message (`ConfigError { message }`), because the message text is the product.
- Firmware: `unwrap()` is not used. `expect("reason")` is allowed only in init code that runs before the first task spawns, where failure means the board cannot work. Mark the init function with `#[expect(clippy::expect_used, reason = "init failure is unrecoverable; crash.rs records it")]`.
- Inside task loops, handle every error: retry with a delay, drop with a counter in `diag`, or return the task to a known state. A task never panics on a radio, USB or flash error.
- `let _ = expr;` discards a `Result` only with a comment that says why it is safe (`// notify fails when unsubscribed; the value is stored anyway`).
- A panic is a bug. The panic handler writes the crash record and resets (`crash.rs`). Panic messages are short and name the subsystem: `panic!("sdc: needs {} bytes, has {}", req, N)`.

## 7. `unsafe`

- Forbidden in `totem-core` and `totem-config`.
- In the firmware, allowed only in `crash.rs` (retained RAM record) and `board.rs` (register writes the HAL does not cover). Any other `unsafe` needs a spec change.
- Every `unsafe` block holds one operation and starts with `// SAFETY:` that states the invariant and why it holds here.
- `unsafe fn` bodies still use explicit `unsafe {}` blocks (`unsafe_op_in_unsafe_fn = "deny"`).
- `static mut` only for the crash record, accessed through raw pointers (`&raw mut`), as in `battery-test`.

## 8. Embedded and async rules

### Tasks

- One task per independent concern (`01-architecture.md` lists them). Tasks are `async fn name(...) -> !`.
- A task that owns hardware receives it as an argument from `main`; it never steals peripherals.
- Futures that share borrowed state (the TrouBLE runner and its roles) join inside one task, as in `battery-test`. Reason: the stack object is not `'static`.

### Waiting

- Every loop awaits something that can only complete on an event or a deadline. No loop polls a flag with a short timer. The two allowed timer loops are listed in `05-scan-and-power.md`.
- Busy-waits: only `cortex_m::asm::delay` for sub-30 µs hardware settle times, with the cycle count computed from a named constant and the reason in a comment.
- No blocking call longer than 50 µs on the executor. Flash writes go through the async `nrf_mpsl::Flash`.

### Shared state

- All cross-task state is declared in `channels.rs`. A task module never declares a shared `static`.
- Queues for events (`Channel`), latest-value cells for state (`Signal`, atomics). See the channel rules in `01-architecture.md`.
- Atomics: `Ordering::Relaxed` for independent flags and counters. `Release` on the store and `Acquire` on the load when the flag announces that other data is ready. No `SeqCst` without a comment explaining the ordering it needs.
- Raw mutex: `CriticalSectionRawMutex` when an interrupt or MPSL callback can touch the value; `ThreadModeRawMutex` otherwise.
- `StaticCell` for `'static` resources made at init. `static` with interior mutability for shared state. No `static mut` outside `crash.rs`.

### Hardware access

- Through `embassy-nrf` drivers. Raw `pac` access only in `board.rs` and `crash.rs`, wrapped in a function whose name says what it does (`board::clear_bootloader_usb_interrupts()`), with the datasheet register name in the doc comment.
- Interrupt priorities follow the table in `05-scan-and-power.md`. Set them in `board.rs` only.
- Pin assignments exist once, in `board.rs`, with the net name from the netlist in a comment.

### Side selection

- `#[cfg(feature = "left")]` / `right` on whole modules and on `main.rs` spawn lines. Inside shared modules, branch on `board::SIDE` in plain `if`.
- No `cfg` inside `totem-core`. The core is side-agnostic; `Side` is a runtime value there.

## 9. Memory and size

- No heap, no `alloc` (`09-memory.md`).
- Fixed capacities are named constants with the worst case in a comment.
- Tables in flash are `static`, not `const` (one copy).
- `core::fmt` only on cold paths: the panic handler, crash record, and `diag` lines. The scan → engine → report path never formats.
- No `{:?}` in firmware code. Write the fields with `{}` or as numbers. Reason: `Debug` for library types pulls in large formatting code (`battery-test` links 1.9 KB for one ATT type).
- A change that adds more than 4 KiB of flash or 1 KiB of static RAM names the cause in its commit message and mission report.

## 10. Comments and documentation

- Every module starts with `//!` whose first sentence says what the module owns: `//! Matrix scanning: idle sense wait and 1 ms active scan for one half.`
- Every public item in `totem-core` has `///` docs. The first sentence says what it is or does. Add `# Errors` for `Result` functions in the core.
- Comments say why, not what. Name the source of every hardware number: `// nRF52840 PS v1.7, 6.9.2: pull-down 13 kΩ typical`.
- Write comments in short, plain sentences, using the glossary terms. One fact per sentence.
- No commented-out code. No `TODO` without a mission tag: `// TODO(M8): try 2M PHY`.
- Generated files start with `// @generated by build.rs from <path>. Do not edit.`

## 11. Tests

- Follow `11-testing.md`. Write the failing test first for every core change (red, then green, then refactor).
- One behaviour per test. Arrange, act, assert, in that order, with a blank line between the parts when the test is longer than five lines.
- Table-driven tests for name tables and decode errors: an array of `(input, expected)` and one loop, with the input in the assertion message.
- Scenario helpers (`press`, `release`, `assert_report`) live in `tests/common/mod.rs`.
- No sleeps, no real clocks, no randomness without a fixed seed.

## 12. Dependencies

- `totem-core`: none.
- `totem-config`: `toml`, `serde`, `totem-core`.
- `totem-firmware`: the crates in `10-build-and-tooling.md`. Adding one needs a spec change that states its flash and RAM cost and the rejected alternative.
- Enable the fewest features. `default-features = false` on every embedded dependency that has defaults.
- Upgrading a dependency is its own commit with no other change, and its own mission if the API changes.

## 13. Commits and mission hygiene

- One mission, one branch, one logical change per commit.
- Commit subject: `<area>: <imperative summary>`, at most 72 characters. Areas: `core`, `config`, `fw`, `ble`, `usb`, `build`, `docs`, `spec`. Example: `core: add eager per-key debouncer`.
- The body says why, and lists size changes when section 9 asks for them.
- A spec change and the code that follows it land in the same commit.
- `just ci` passes on every commit that a mission reports as done.

## 14. Review checklist

A reviewer (human or agent) checks each item and notes any miss in the review:

1. Behaviour logic sits in `totem-core` with a host test.
2. Names follow section 4 and the glossary.
3. No `unwrap`, and `expect` only in init.
4. Every `unsafe` block has a one-operation `// SAFETY:` justification, and sits in an allowed file.
5. Every loop awaits an event or a deadline; no flag polling.
6. Cross-task state lives in `channels.rs` with a capacity reason.
7. No `{:?}` and no formatting on the hot path.
8. Hardware numbers cite their source.
9. Size report included; growth above the section 9 thresholds explained.
10. Spec updated when a **proposed** statement changed.
