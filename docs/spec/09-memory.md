# 09 Memory

**Decided:** no heap, no `alloc`. Each mission reports flash and RAM size. A hard budget is set after the first measurement.

## Flash layout

nRF52840: 1 MiB flash, 4 KiB pages. The Adafruit UF2 bootloader with the S140 v7 layout fixes the regions outside the application (`memory.x` comment, Adafruit bootloader linker script, `README.md`).

| Start | End | Size | Content | Status |
| ----- | --- | ---- | ------- | ------ |
| `0x00000` | `0x01000` | 4 KiB | MBR | fixed by bootloader |
| `0x01000` | `0x27000` | 152 KiB | S140 SoftDevice v7, unused but kept | fixed; **decided** to keep |
| `0x27000` | `0xED000` | 792 KiB | Application (`memory.x` `FLASH`) | unchanged |
| `0xED000` | `0xEE000` | 4 KiB | Bond store page 0 | **proposed** |
| `0xEE000` | `0xEF000` | 4 KiB | Bond store page 1 | **proposed** |
| `0xEF000` | `0xF4000` | 20 KiB | User data, unused, reserved | **proposed** |
| `0xF4000` | `0x100000` | 48 KiB | UF2 bootloader, its settings, MBR parameters | fixed by bootloader |

Reasons:

- `0xED000..0xF4000` is the bootloader's user-data region (Arduino uses it for its internal filesystem). The bootloader writes only the blocks a UF2 file contains, so a firmware flash keeps the bonds (**unverified**: the M5 checklist checks that a bond survives `just flash`).
- `memory.x` stays as it is. Reason: the application region already ends at `0xED000`, so the store pages are outside the linker's reach without a change.
- No config region in flash. Reason: all configuration is compiled in (**decided**).
- The pages may hold old ZMK settings data from the previously installed firmware. `StoreImage::decode` rejects it (`BadMagic`), and the store treats it as empty.

## Bond store

Two flash pages, A/B. Each page holds at most one `StoreImage`, written at the page start.

### Image layout (`totem_core::bond::StoreImage`, 240 bytes, little endian)

| Offset | Size | Field |
| ------ | ---- | ----- |
| 0 | 4 | magic `0x3153_4254` (bytes `"TBS1"`) |
| 4 | 4 | generation, `u32` |
| 8 | 1 | flags: bit 0 host record present, bit 1 split record present |
| 9 | 3 | reserved, 0 |
| 12 | 112 | host record (zeros if absent) |
| 124 | 112 | split record (zeros if absent) |
| 236 | 4 | CRC-32 of bytes 0..236 |

### Record layout (112 bytes)

| Offset | Size | Field |
| ------ | ---- | ----- |
| 0 | 1 | security: 1 Encrypted, 2 Authenticated |
| 1 | 1 | address kind: 0 public, 1 random |
| 2 | 1 | flags: bit 0 IRK present |
| 3 | 1 | reserved, 0 |
| 4 | 6 | peer identity address |
| 10 | 2 | reserved, 0 |
| 12 | 16 | LTK |
| 28 | 16 | peer IRK (zeros if absent) |
| 44 | 64 | TrouBLE client attribute table raw bytes (CCCDs; `CLIENT_ATT_TABLE_SIZE` default 64) |
| 108 | 4 | reserved, 0 |

The sizes are multiples of 4. Reason: the nRF52840 NVMC writes 32-bit words.

### Algorithm

Load at boot:

1. Read both pages. Decode each with `StoreImage::decode`.
2. `pick_current` returns the valid image with the higher generation, and its page.
3. No valid image: start with `StoreImage::default()` (no bonds, generation 0). If a page is not erased (`BadMagic`, `BadCrc`), erase it in the background before the first write.

Write (only when the content changes):

1. `next = current.next()` with the change applied (generation + 1).
2. Target page = the page that does not hold `current`.
3. Erase the target page. Write `next.encode()`. Read it back and decode it.
4. On success, `next` becomes `current`. The old page stays valid until the next write.

Reasons: a power loss during step 3 leaves the old page valid, so a bond is never half-written. A write happens only on pairing, `BT_CLR` or a CCCD change, so wear is far below the 10,000 erase cycles per page of the nRF52840. Rejected alternative: the `sequential-storage` crate. It handles many keys and wear levelling; two fixed records need neither, and the A/B scheme is about 100 lines with host tests.

Flash access goes through `nrf_mpsl::Flash` with MPSL timeslots (`nrf-mpsl` 0.4, `MultiprotocolServiceLayer::with_timeslots`). Reason: direct NVMC access stalls the CPU and breaks radio timing; the timeslot driver runs erase and write between radio events and uses partial page erase on the nRF52840 (`src/flash.rs`). **Unverified:** that both BLE links survive a page erase without a supervision timeout; the M5 and M6 checklists cover it.

## RAM

nRF52840: 256 KiB RAM. `memory.x` starts RAM at `0x20000008` (the MBR reserves 8 bytes). The unused SoftDevice reserves no RAM, because it is never enabled.

### Measured baseline

`battery-test` today (release build, `llvm-size`, measured 2026-11-29): `.text` 144,944 bytes, `.data` 4,192 bytes, `.bss` 26,432 bytes. Largest RAM items: `SDC_MEM` 16,392 bytes, the main task future 5,976 bytes, `trouble_host::packet_pool::DEFAULT_POOL` 4,036 bytes (in `.data`, so it also takes flash).

### Budget per item (proposed estimate; M3 to M6 measure and replace)

| Item | Left | Right | Notes |
| ---- | ---- | ----- | ----- |
| SDC memory (`sdc::Mem<N>`) | 20 KiB | 12 KiB | Set `N` from `required_memory()` plus 1 KiB, rounded up. Left has two links and scanning. |
| TrouBLE packet pool | 4 KiB | 4 KiB | Default 16 x 251. Smaller pool tried in M6. |
| TrouBLE host resources, GATT tables | 3 KiB | 2 KiB | |
| Task futures (all tasks, `.bss`) | 16 KiB | 10 KiB | Embassy allocates each task statically. `nm --size-sort` shows each one. |
| USB (descriptors, control buffer, class state) | 2 KiB | 1.5 KiB | |
| Channels and engine | 1 KiB | 0.5 KiB | `KEY_EVENTS` 32 x 8 bytes; engine about 300 bytes. |
| Bond store buffer | 0.5 KiB | 0.5 KiB | |
| **Static total** | **about 47 KiB** | **about 31 KiB** | |
| Stack (everything left over) | about 200 KiB | about 220 KiB | |

### Stack

- One stack (MSP) serves the executor and all interrupt handlers. Embassy tasks are state machines in statics, so only the call chain inside one `poll`, plus nested interrupts, uses the stack.
- `flip-link` (a linker wrapper, not a crate dependency) places the stack below `.data`/`.bss`, so an overflow hits the RAM start and faults instead of corrupting statics (**proposed**, M3). Reason: a silent stack overflow into a bond buffer is the worst failure mode of a no-heap firmware. Install with `cargo install flip-link`; `.cargo/config.toml` sets `linker = "flip-link"`. **Unverified:** that `flip-link` handles `ORIGIN = 0x20000008`; if it does not, M3 records that and keeps the default layout.
- `diag.rs` paints the unused stack with `0xAA` at boot (before `embassy_nrf::init`) and reports the high-water mark on CDC. Reason: the only way to measure real stack use without a probe.
- Budget rule: measured peak stack use stays under 16 KiB. Exceeding it means a future that should be a task is being polled inside another one.

## The no-heap rule

- No crate in the dependency tree defines a `#[global_allocator]`, and neither does the firmware. Any use of `alloc` then fails at link time. Reason: the rule enforces itself, with no lint needed.
- Fixed-capacity containers only: arrays with a length field (`PressOrder`), `heapless` where a dependency already uses it, `embassy_sync::Channel` with a constant capacity.
- `StaticCell` for every `'static` resource created at init (MPSL, SDC memory, RNG, VBUS detect, USB buffers).
- `core::fmt` only on cold paths: crash records and `diag` lines. Reason: formatting code is large; the hot path (scan → engine → report) never formats. `battery-test` already links 1.9 KB of `Debug` code for one ATT type, so `{:?}` on library types is banned in firmware code (see `14-style-guide.md`).

## Budgets (decided procedure, proposed numbers)

Each mission report includes, for each side it builds:

```text
just size <side>       # llvm-size of target/thumbv7em-none-eabihf/release/totem
text  data  bss  dec
```

and the five largest RAM symbols and the five largest flash symbols (`llvm-nm --print-size --size-sort -C`).

Initial ceilings until M3 measures (then the human sets the hard budget, **decided**):

| Side | Flash (`text + data`) | Static RAM (`data + bss`) |
| ---- | --------------------- | ------------------------- |
| left | 320 KiB | 64 KiB |
| right | 256 KiB | 48 KiB |

Reason: `battery-test` is 149 KiB with a peripheral-only stack. The left half adds central, scanning, security and USB HID. These ceilings leave about 30 % headroom over the estimate and still use under half of the application region.
