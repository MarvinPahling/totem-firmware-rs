# AGENTS.md

Rust firmware for the TOTEM split keyboard (two Seeed XIAO nRF52840 boards, Embassy + TrouBLE). The design lives in `docs/spec/`; this file tells you how to work inside it.

## Sources of truth

1. `docs/decisions.md`: settled constraints, marked **decided** in the spec. Treat each line as binding. Only the human edits this file.
2. `docs/spec/`: the architecture. Statements marked **proposed** are binding until a mission changes them with a written reason. Statements marked **unverified** need the named check before code depends on them.
3. The code and its config files (`Cargo.toml`, `justfile`, `memory.x`) are the truth for what exists today. When the spec and the code disagree, follow the spec and name the gap in your report.

## Before you write code

Read, in this order:

1. `docs/spec/00-conventions.md`: status markers and the glossary. Use its terms in code, comments and reports.
2. `docs/spec/14-style-guide.md`: the coding rules and the review checklist.
3. The spec files for your task:

| Task touches | Read |
| ------------ | ---- |
| crate layout, tasks, channels, init order | `01-architecture.md` |
| `totem-core` (debounce, keymap, engine, HID, split, bond, route) | `02-core-crate.md` |
| TOML, key names, `build.rs`, `totem-config`, default keymap | `03-configuration.md` |
| pins, matrix wiring, key index order | `04-hardware-map.md` |
| scanning, clocks, priorities, latency, power | `05-scan-and-power.md` |
| USB descriptors, CDC, bootloader touch | `06-usb-hid.md` |
| BLE stack, host HID, pairing, USB/BLE routing | `07-ble.md` |
| link between the halves | `08-split-link.md` |
| flash layout, bond store, RAM, stack | `09-memory.md` |
| Cargo features, toolchain, `just` recipes | `10-build-and-tooling.md` |
| tests and hardware checklists | `11-testing.md` |
| mission scope and order | `12-mission-plan.md` |
| known risks, open questions | `13-risks-and-questions.md` |

The step is done when you can name the spec sections your change implements.

## Rules that hold for every change

- Put every piece of keyboard logic in `totem-core`, with a host test written first. Keep `totem-firmware` to pins, tasks, drivers and glue.
- `totem-core` stays `no_std`, without dependencies and without `unsafe`.
- No heap and no `alloc` anywhere in firmware code. Use fixed capacities with named constants.
- `unsafe` only in `src/bin/totem/crash.rs` and `src/bin/totem/board.rs`, one operation per block, each with a `// SAFETY:` comment.
- Leave `totem-firmware/src/main.rs` and `src/bin/battery-test/` as they are. They are reference code, and the style guide does not apply to them.
- Add a dependency only with a spec change that states its flash and RAM cost.
- Never pass `--all-features`: the `left` and `right` features exclude each other.
- When you change a **proposed** statement, update the spec file in the same commit.

## Checks

Run the checks from `totem-firmware/`:

- Once `just ci` exists (mission M2 adds it), run `just ci`. It must exit 0.
- Before that, run `just test && just check`.

Report `just size left` and `just size right` for every change to the firmware.

## Hardware

You cannot flash or measure the keyboard. Do not run `just flash`, `just bootloader` or `just restore-zmk`. When your change affects the firmware, list the matching checklist from `docs/spec/11-testing.md` in your report, so the human can run it.

## Commits

Subject `<area>: <imperative summary>`, with areas and rules as in `14-style-guide.md` section 13. One logical change per commit.

## Done

The work is done when all of these hold:

1. The checks above exit 0.
2. Every new core behaviour has a passing test.
3. The review checklist in `14-style-guide.md` section 14 passes for your diff.
4. Your report lists: files changed, each check with its exit code, sizes, assumptions, spec statements you changed and why, skipped work, and the hardware checklist to run.
