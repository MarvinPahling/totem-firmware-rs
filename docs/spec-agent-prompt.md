# Prompt: architectural spec for the TOTEM Rust firmware

Paste everything below the line into a new agent session. Use a frontier model.

---

You are a senior embedded Rust architect. Write the full architectural specification for custom firmware for the TOTEM split keyboard. Write the spec only. Write no firmware code.

## Read first, in this order

1. `docs/decisions.md`: settled decisions. Treat each as a constraint. Challenge one only with a written reason and a proposed alternative.
2. `README.md`: the target board, the bootloader, and the BLE stack already working in this repo.
3. `totem-firmware/` (`Cargo.toml`, `justfile`, `src/`, `build.rs`, `memory.x`): the working Embassy + TrouBLE + nrf-sdc code you build on.
4. `docs/hardware/totem_0_3.net`: the KiCad netlist. Read the XIAO pin to net mapping from it.
5. `TOTEM/README.md` and `TOTEM/docs/`: the keyboard.

Verify facts against the sources and the crate documentation. Use the web for crate APIs (Embassy, TrouBLE, nrf-sdc, `usbd-hid` or the `embassy-usb` HID class). Cite versions. State every assumption you could not verify.

## Write the spec to `docs/spec/`

Split it into files by topic. Add `docs/spec/README.md` as an index with one line per file. Cover:

1. **Architecture overview**: crates and modules, the dependency direction, a diagram of tasks and channels for each half.
2. **Core crate** (`no_std`, hardware-free): public interfaces for debounce, layer resolution, key actions, and HID report building. Define the types. Show how each is tested on the host.
3. **Configuration pipeline**: the TOML schema, the full list of key names for v1, the `build.rs` stages, the generated Rust, the error messages. Include the default QWERTZ keymap and the nav/num layer. Explain the German-layout keycode rules.
4. **Hardware map**: matrix pin table per half, taken from the netlist, with the diode direction and the scan method. Say which pins wake the MCU from sleep.
5. **Scan and power**: the event-driven scan design with GPIOTE or an equivalent, the sleep strategy, the debounce algorithm, and the worst-case latency budget from key switch to host report. Propose latency and idle-current targets and show the reasoning.
6. **USB HID**: report descriptors (keyboard, consumer), polling interval, remote wakeup, and how this coexists with the 1200 baud bootloader touch in the existing code.
7. **BLE**: roles, GATT layout, HID over GATT, connection parameters, bonding and where bonds live in flash, security level, reconnect behaviour, and the interaction with USB when both are present.
8. **Split link**: the protocol between the halves (message format, acks, loss and reconnect handling, latency), and which half owns what state.
9. **Memory**: flash layout (app, bonds, config), RAM budget per task, stack sizes, and how the no-heap rule holds.
10. **Build and tooling**: Cargo features `left` and `right`, workspace layout, `just` recipes, the UF2 flow, CI checks.
11. **Testing plan**: host tests, build checks, and a manual hardware test checklist for each mission.
12. **Mission plan**: split the work into missions. Each mission is one narrow item. Each has a goal, scope, constraints, exact check commands, an exit gate, and report items. These follow the format in `~/.agents/skills/missions/brief.md`. Keep the order from `docs/decisions.md` and refine it.
13. **Risks and open questions**: each with the decision it blocks and a recommended answer. Include the open items from `docs/decisions.md`.

## Rules for the spec

- Write for an agent reader. Use short sentences, one fact per sentence, and concrete names, types, and numbers.
- Give each decision a reason in one sentence. Give the rejected alternative when the choice is not obvious.
- Define every term once, then use it the same way everywhere.
- Mark each statement as **decided** (from `docs/decisions.md`), **proposed** (your recommendation), or **unverified** (needs a check on hardware).
- Keep the minimal, performant goal visible. Reject features and dependencies that do not earn their flash, RAM, or power cost.
- Do not edit `totem-firmware/` or `docs/decisions.md`. Write only under `docs/spec/`.

## Done when

- Every section above exists and has no placeholder text.
- Every pin in the hardware map traces to a net in the netlist.
- Every mission in the plan has all six brief items.
- You list the questions you need the human to answer, ranked by what they block.
