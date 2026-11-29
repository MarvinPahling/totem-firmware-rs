# TOTEM Rust firmware: architecture spec

This spec turns `docs/decisions.md` into a buildable design. Read `00-conventions.md` first: it defines the status markers and every term the other files use.

| File | Content |
| ---- | ------- |
| [00-conventions.md](00-conventions.md) | Status markers, glossary, verified sources and crate versions. |
| [01-architecture.md](01-architecture.md) | Crates, modules, dependency direction, task and channel diagrams per half. |
| [02-core-crate.md](02-core-crate.md) | `totem-core`: types and public interfaces for debounce, layers, actions, engine, HID reports, split codec, bond store. |
| [03-configuration.md](03-configuration.md) | TOML schema, v1 key names, German-layout rules, `build.rs` stages, generated Rust, error messages, default keymap. |
| [04-hardware-map.md](04-hardware-map.md) | Matrix pin table per half from the netlist, diode direction, scan method, wake pins, other board pins. |
| [05-scan-and-power.md](05-scan-and-power.md) | Event-driven scan, debounce algorithm, sleep strategy, latency budget, latency and current targets. |
| [06-usb-hid.md](06-usb-hid.md) | USB composite device, report descriptors, polling, remote wakeup, bootloader touch. |
| [07-ble.md](07-ble.md) | BLE roles, host HID over GATT, connection parameters, security, bonding, reconnect, USB/BLE output routing. |
| [08-split-link.md](08-split-link.md) | Protocol between the halves, state ownership, loss and reconnect handling, latency. |
| [09-memory.md](09-memory.md) | Flash layout, bond store pages, RAM budget, stack, the no-heap rule. |
| [10-build-and-tooling.md](10-build-and-tooling.md) | Repo layout, Cargo features, `just` recipes, UF2 flow, toolchain, CI checks. |
| [11-testing.md](11-testing.md) | Host tests, build checks, manual hardware checklist per mission. |
| [12-mission-plan.md](12-mission-plan.md) | Mission chain with goal, scope, constraints, checks, exit gate and report for each. |
| [13-risks-and-questions.md](13-risks-and-questions.md) | Risks, open questions with recommended answers, ranked questions for the human. |
| [14-style-guide.md](14-style-guide.md) | Rust and embedded coding rules, lint set, naming, errors, `unsafe`, async, tests, docs, commits. |

## How to use this spec

- A mission brief points at the sections it implements. The mission reads those sections and `14-style-guide.md`.
- A statement marked **decided** changes only through `docs/decisions.md`.
- A statement marked **proposed** may change in a mission when the mission report gives the reason.
- A statement marked **unverified** needs the check named next to it before code depends on it.
