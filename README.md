# totem-firmware-rust

Rust firmware for the [TOTEM](TOTEM/README.md) split keyboard.

## Target microcontroller

The connected board is a **Seeed Studio XIAO nRF52840 BLE** (Nordic nRF52840, ARM Cortex-M4F), not the XIAO RP2040 variant that the TOTEM also supports.

How it was identified (macOS `ioreg -p IOUSB`):

| Field          | Value                    |
| -------------- | ------------------------ |
| Product name   | `TOTEM`                  |
| Vendor name    | `ZMK Project`            |
| Vendor ID      | `0x1D50` (7504)          |
| Product ID     | `0x615E` (24926)         |

The board currently runs the prebuilt ZMK firmware (see `TOTEM/firmware/ZMK/`). The TOTEM docs pair ZMK with the XIAO BLE. The RP2040 build runs QMK/VIAL and would enumerate with a different vendor ID. `probe-rs list` finds no debug probe, so flashing goes through the UF2 bootloader (double-tap reset).

Rust target: `thumbv7em-none-eabihf`. Chip for `probe-rs`: `nRF52840_xxAA`.

> The USB IDs come from the running firmware, not from the chip. Confirm the chip against the silkscreen on the module before flashing.

The UF2 bootloader (`INFO_UF2.TXT`) reports `Board-ID: Seeed_XIAO_nRF52840_Sense`, bootloader 0.6.1, with the S140 SoftDevice layout: the application starts at `0x27000`.

## Firmware project (`totem-firmware/`)

Embassy-based `no_std` firmware with two binaries:

- `totem-firmware` (default, `src/main.rs`): hello world. Blinks the green LED and prints `Hello, world! #n` once per second over USB serial.
- `battery-test` (`src/bin/battery-test/`): BLE battery check, see below.

```sh
cd totem-firmware
just setup        # add the thumbv7em-none-eabihf target
just flash        # build, convert to UF2, copy to the bootloader drive
just flash battery-test   # same for another binary
just monitor      # read the USB serial output
just restore-zmk left   # put the prebuilt ZMK back (left|right)
```

### Battery test (`just flash battery-test`)

The board advertises over BLE as `TOTEM BAT 3.91V 78%`: power source (`USB` or `BAT`), battery voltage and estimated charge. The name refreshes every 5 s, so a BLE scanner app (nRF Connect, LightBlue) shows the live value without connecting. A connection exposes the standard Battery Service (level in %, notify) and a voltage characteristic in mV (`6e4b0001-7a3c-4d2b-9f1e-546f74656d00`, u16 LE, notify).

- LED: short blue blink = advertising, green = connected, red = battery below 3.5 V, fast red = safe mode.
- USB serial (`just monitor`): `battery 4171 mV (97%), usb on, ble advertising` once per second.
- With USB plugged in, the reading is the charger voltage (about 4.17 V), not the battery's own. Unplug USB to test the battery.
- If the firmware panics or hard-faults, it reboots once into a USB-only safe mode and prints the reason on the serial port.

The BLE stack is TrouBLE on Nordic's SoftDevice Controller (`nrf-sdc`), like ZMK's. The S140 SoftDevice in flash stays unused. The MPSL owns the `CLOCK_POWER` interrupt, so VBUS is polled. The firmware also disables the POWER USB interrupts that the UF2 bootloader leaves enabled, because nothing would clear them otherwise and the interrupt would starve the executor.

The first flash over ZMK needs a reset double-tap. After that, `just flash` reboots the board into the bootloader with a 1200 baud touch on the serial port, so no button press is needed.
