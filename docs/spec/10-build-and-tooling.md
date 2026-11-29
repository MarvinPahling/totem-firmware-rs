# 10 Build and tooling

**Decided:** one codebase with Cargo features `left` and `right`; features select the matrix pins, the keymap half and the BLE role. `just` recipes take a side argument. The existing `totem-firmware` (hello world) and `battery-test` binaries stay. Checks: `cargo check`, `cargo clippy -D warnings`, `cargo build --release` for `thumbv7em-none-eabihf`. Missions cannot flash hardware.

All else in this file is **proposed**.

## Packages

Three Cargo packages, no workspace (reason in `01-architecture.md`):

| Package | Path | Default target | Lockfile |
| ------- | ---- | -------------- | -------- |
| `totem-core` | `totem-core/` | host | `totem-core/Cargo.lock`, committed |
| `totem-config` | `totem-config/` | host only (uses `std`) | `totem-config/Cargo.lock`, committed |
| `totem-firmware` | `totem-firmware/` | `thumbv7em-none-eabihf` (from `.cargo/config.toml`) | `totem-firmware/Cargo.lock`, committed |

Both lockfiles are committed. Reason: reproducible builds and tests from any commit, which missions rely on.

## `totem-firmware/Cargo.toml` changes

```toml
[features]
left  = ["_side", "nrf-sdc/central", "trouble-host/central", "trouble-host/scan"]
right = ["_side"]
_side = []          # internal: set by exactly one of left/right; gates the `totem` binary
erase-bonds = []    # test builds only: erase both bond store pages at boot (M5)

[[bin]]
name = "totem"
path = "src/bin/totem/main.rs"
required-features = ["_side"]

[dependencies]
# existing dependencies stay; changes:
totem-core = { path = "../totem-core" }
embassy-sync = "0.8"     # already in Cargo.lock through trouble-host; now named directly for Channel/Signal
trouble-host = { version = "0.8", default-features = false, features = ["derive", "gatt", "peripheral", "default-packet-pool", "security"] }

[build-dependencies]
totem-config = { path = "../totem-config" }
```

Rules:

- `required-features = ["_side"]` makes `cargo build --bins` without a side build only the two existing binaries. Reason: the existing `just check` keeps working, and a side-less keyboard build is impossible.
- `src/bin/totem/main.rs` starts with:

  ```rust
  #[cfg(all(feature = "left", feature = "right"))]
  compile_error!("enable exactly one of the features `left` and `right`");
  ```

- Never pass `--all-features`. The `compile_error!` makes it fail on purpose.
- Side-specific code is gated at module level (`#[cfg(feature = "left")] mod keys;`), not inside function bodies. Reason: one `cfg` per module keeps both sides readable and makes clippy check each side's whole module.
- `board.rs` exposes `pub const SIDE: Side` from the features. Shared code branches on `SIDE` in plain `if` where both branches compile on both sides. Reason: the compiler removes the dead branch, and both branches stay type-checked.
- New dependency justification: `embassy-sync` is already compiled; `security` adds `p256`, `aes`, `cmac`, `rand_chacha` (needed for BLE HID pairing, `07-ble.md`); `toml` and `serde` are dependencies of the host-only `totem-config`. No other dependency is added in v1 without a spec change.

## `totem-core/Cargo.toml`

```toml
[package]
name = "totem-core"
version = "0.1.0"
edition = "2024"
rust-version = "1.100"

[dependencies]
# none, by rule (02-core-crate.md)

[lints]
# see 14-style-guide.md
```

## Toolchain

`totem-firmware/rust-toolchain.toml`, with an identical copy in `totem-core/` and `totem-config/`:

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy", "llvm-tools"]
targets = ["thumbv7em-none-eabihf"]
```

Reason: `stable` changes under a mission between two runs; a pinned version makes a red check mean a code change. `llvm-tools` provides `llvm-size` and `llvm-nm` for the size recipe. The pin moves forward in its own commit.

Formatting: one `rustfmt.toml` at the repo root (rustfmt searches parent directories):

```toml
edition = "2024"
max_width = 100
use_field_init_shorthand = true
use_try_shorthand = true
```

Only stable rustfmt options. Reason: nightly-only options would make `cargo fmt --check` depend on the toolchain channel.

## `just` recipes (`totem-firmware/justfile`)

The first argument `target` is `left`, `right`, or the name of an existing binary. A private helper maps it to Cargo arguments:

| `target` | Cargo arguments | UF2 file |
| -------- | --------------- | -------- |
| `left` | `--bin totem --features left` | `target/totem-left.uf2` |
| `right` | `--bin totem --features right` | `target/totem-right.uf2` |
| `totem-firmware`, `battery-test` | `--bin <target>` | `target/<target>.uf2` |

Reason: `just flash battery-test` keeps working as documented in `README.md`, and `just flash left` is the new path.

| Recipe | Does |
| ------ | ---- |
| `just setup` | `rustup target add thumbv7em-none-eabihf`; `cargo install flip-link` (once flip-link is adopted, `09-memory.md`). |
| `just test` | `cd ../totem-core && cargo test`, then `cd ../totem-config && cargo test`. |
| `just check` | `cargo fmt --check` in all three packages; core and config: `cargo clippy --all-targets -- -D warnings`; core: `cargo check --target thumbv7em-none-eabihf`; firmware: `cargo check` and `cargo clippy -- -D warnings` for `--bins`, `--features left`, `--features right`. |
| `just build <target>` | `cargo build --release` with the mapped arguments. |
| `just size <target>` | Build, then `llvm-size` and the top 5 flash and RAM symbols (`llvm-nm --print-size --size-sort -C`). |
| `just uf2 <target>` | Build, then `uv run --script scripts/elf2uf2.py <elf> <uf2>`. |
| `just flash <target>` | `uf2`, then copy to the bootloader volume (existing `_flash-file`, which first tries the 1200 baud touch). |
| `just monitor` | Existing: print the CDC output. |
| `just bootloader` | Existing: 1200 baud touch. |
| `just restore-zmk <side>` | Existing: flash the prebuilt ZMK UF2. |
| `just ci` | `test`, `check`, then `build left`, `build right`, `size left`, `size right`. Exit 0 only if all pass. |

`just ci` is the one command a mission runs before it reports. Reason: a single gate, the same for every mission and for the human.

## UF2 flow

1. `cargo build --release` produces the ELF at `target/thumbv7em-none-eabihf/release/totem` (debug info stays in the ELF, not in the UF2; existing profile).
2. `scripts/elf2uf2.py` converts the loadable sections to UF2 blocks with family ID `0xADA52840` (nRF52840). The image starts at `0x27000`.
3. `_flash-file` finds the volume whose `INFO_UF2.TXT` mentions nRF52840. If none, it sends the 1200 baud touch to the `TOTEM Rust` serial port, else prints the double-tap hint, and waits up to 60 s.
4. Copy the UF2. The bootloader resets the board after the last block.

Both halves can be plugged in at once. `_port` and `_volume` pick the first match. Flash one half at a time. **Proposed** improvement in M3: `_port` matches the product string for the side (`TOTEM Rust left`) when the target is `left` or `right`.

## Release profile

The existing profile stays: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `debug = 2`. Reason: size-optimised, and LTO lets the linker drop the key-name table and unused SDC code. A mission that wants `opt-level = 3` for a hot path must report the size change.

## CI checks

There is no git remote yet, so `just ci` is the CI. When a remote exists, add `.github/workflows/ci.yml` that installs the pinned toolchain with the target, installs `just` and `flip-link`, and runs `just ci` on `ubuntu-latest`. Reason: the same gate locally and remotely; no second definition of "green".
