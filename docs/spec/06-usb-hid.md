# 06 USB HID

**Decided:** USB HID to the host in v1. The `just flash` 1200 baud touch keeps working.

All of this file is **proposed** unless marked.

## Device

| Field | Value | Reason |
| ----- | ----- | ------ |
| VID:PID | `0x1209:0x0001` | pid.codes test ID, already used by the existing binaries. A real pid.codes PID is question Q9. |
| Manufacturer | `TOTEM` | Same as the existing binaries. |
| Product | `TOTEM Rust left` / `TOTEM Rust right` | The `justfile` helper `_port` finds the serial port by the prefix `TOTEM Rust`. The TOML `device.name` is for BLE only. |
| Serial number | `totem-rs-left` / `totem-rs-right` | Distinct per half, so a host that sees both halves keeps two device entries. |
| `max_power` | 100 mA | Same as existing binaries; the battery charger draws from VBUS separately. |
| `supports_remote_wakeup` | `true` (left), `false` (right) | Only the left half sends keys over USB. |
| `composite_with_iads` | `true`, with device class `0xEF/0x02/0x01` | Required by `embassy-usb` 0.6 for a composite with CDC-ACM (`builder.rs` asserts the class triple). |

## Interfaces

| Half | Interface | Class | Endpoints | Notes |
| ---- | --------- | ----- | --------- | ----- |
| left | 0 | HID keyboard, subclass Boot (1), protocol Keyboard (1) | 1 interrupt IN, 8 bytes, `bInterval` 1 | Boot protocol keyboard, no report ID. |
| left | 1 | HID consumer, subclass None (0) | 1 interrupt IN, 2 bytes, `bInterval` 10 | Media keys are rare; 10 ms is imperceptible for them. |
| both | 2, 3 | CDC-ACM (with IAD) | 1 interrupt IN, 2 bulk | Bootloader touch and `diag` output. |

Both HID interfaces use `embassy_usb::class::hid::HidWriter` (IN only). The keyboard LED output report arrives as a `SET_REPORT` control request, handled by a `RequestHandler`; there is no OUT endpoint. Reason: one endpoint fewer, and v1 ignores LED state.

Two interfaces instead of one interface with report IDs. Reason: a boot keyboard must not use report IDs, and BIOS or boot-loader screens only read the boot interface.

The right half exposes only CDC-ACM. Reason: the right half never talks to the host in v1; CDC keeps `just flash right` and `diag` working.

## Keyboard report descriptor (`totem_core::hid::USB_KEYBOARD_DESCRIPTOR`, 65 bytes)

Boot-compatible: 8-byte input report `[mods, reserved, k0..k5]`, 1-byte LED output report. The key array declares usages 0x00..=0xFF (instead of the classic 0x00..=0x65) so F13..F24 and other usages above 0x65 are valid in report protocol. Boot-protocol hosts ignore the descriptor and assume the same 8-byte layout.

```text
0x05, 0x01,        // Usage Page (Generic Desktop)
0x09, 0x06,        // Usage (Keyboard)
0xA1, 0x01,        // Collection (Application)
0x05, 0x07,        //   Usage Page (Keyboard/Keypad)
0x19, 0xE0,        //   Usage Minimum (Left Control)
0x29, 0xE7,        //   Usage Maximum (Right GUI)
0x15, 0x00,        //   Logical Minimum (0)
0x25, 0x01,        //   Logical Maximum (1)
0x75, 0x01,        //   Report Size (1)
0x95, 0x08,        //   Report Count (8)
0x81, 0x02,        //   Input (Data, Variable, Absolute)      modifier byte
0x95, 0x01,        //   Report Count (1)
0x75, 0x08,        //   Report Size (8)
0x81, 0x01,        //   Input (Constant)                      reserved byte
0x95, 0x05,        //   Report Count (5)
0x75, 0x01,        //   Report Size (1)
0x05, 0x08,        //   Usage Page (LEDs)
0x19, 0x01,        //   Usage Minimum (Num Lock)
0x29, 0x05,        //   Usage Maximum (Kana)
0x91, 0x02,        //   Output (Data, Variable, Absolute)     LED bits
0x95, 0x01,        //   Report Count (1)
0x75, 0x03,        //   Report Size (3)
0x91, 0x01,        //   Output (Constant)                     LED padding
0x95, 0x06,        //   Report Count (6)
0x75, 0x08,        //   Report Size (8)
0x15, 0x00,        //   Logical Minimum (0)
0x26, 0xFF, 0x00,  //   Logical Maximum (255)
0x05, 0x07,        //   Usage Page (Keyboard/Keypad)
0x19, 0x00,        //   Usage Minimum (0)
0x2A, 0xFF, 0x00,  //   Usage Maximum (255)
0x81, 0x00,        //   Input (Data, Array, Absolute)         6 key slots
0xC0,              // End Collection
```

`Logical Maximum (255)` uses the 2-byte form `0x26, 0xFF, 0x00`. Reason: the 1-byte form `0x25, 0xFF` is signed and means -1.

## Consumer report descriptor (`totem_core::hid::USB_CONSUMER_DESCRIPTOR`, 23 bytes)

One 16-bit usage, little endian. 0 means no key.

```text
0x05, 0x0C,        // Usage Page (Consumer)
0x09, 0x01,        // Usage (Consumer Control)
0xA1, 0x01,        // Collection (Application)
0x15, 0x00,        //   Logical Minimum (0)
0x26, 0xFF, 0x03,  //   Logical Maximum (0x3FF)
0x19, 0x00,        //   Usage Minimum (0)
0x2A, 0xFF, 0x03,  //   Usage Maximum (0x3FF)
0x75, 0x10,        //   Report Size (16)
0x95, 0x01,        //   Report Count (1)
0x81, 0x00,        //   Input (Data, Array, Absolute)
0xC0,              // End Collection
```

## Request handler (keyboard interface)

| Request | Response | Reason |
| ------- | -------- | ------ |
| `SET_REPORT` (output, LEDs) | Accept, discard | v1 has no LEDs to show lock state. |
| `GET_REPORT` (input) | Current `KeyboardReport` bytes | Some hosts poll it after enumeration. |
| `SET_PROTOCOL` Boot or Report | Accept both, store the value | The report layout is the same in both protocols. The `embassy-usb` default rejects Boot, so the handler overrides `set_protocol`. |
| `GET_PROTOCOL` | Stored value | |
| `SET_IDLE` / `GET_IDLE` | `embassy-usb` default | The firmware sends reports only on change; idle repeat is unused. |

## Polling interval

`bInterval` = 1 ms for the keyboard. Reason: the host polls every 1 ms at full speed, so the USB stage of the latency budget is at most 1 ms. The cost is zero on battery (USB is only active on VBUS) and negligible on USB power.

## Report flow

- `keys_task` sends `HidReport`s on `USB_REPORTS` when the transport is `Usb` (`07-ble.md`, output routing).
- `usb_hid_task` awaits `USB_REPORTS` and calls `HidWriter::write` on the matching interface.
- A write error (`EndpointError::Disabled`, host not configured) drops the report. The router resyncs with `Engine::current()` when the transport becomes `Usb` again.

## Suspend and remote wakeup

`usb_device_task` runs the device with this loop (the pattern of the `embassy` nRF52840 `usb_hid_keyboard` example):

```text
loop {
    usb.run_until_suspend().await;               // USB_STATE ← Suspended
    match select(usb.wait_resume(), USB_WAKE.wait()).await {
        First(())  => {}                          // host resumed us
        Second(()) => { let _ = usb.remote_wakeup().await; }   // key pressed while suspended
    }
    // USB_STATE ← Configured
}
```

- `keys_task` signals `USB_WAKE` on any key press while `USB_STATE` is `Suspended`.
- `remote_wakeup` returns an error when the host has not enabled remote wakeup. The task ignores that error: the host stays asleep, by its own choice.
- The key that wakes the host is still processed. Its report is dropped if the host is not yet resumed. Reason: hosts commonly ignore the first key after wake anyway, and queuing reports across a suspend adds state for no benefit.

## Coexistence with the bootloader touch

The CDC-ACM part is the same as in the existing binaries:

- `cdc_task` awaits `ControlChanged`. When the line coding is 1200 baud, it waits 50 ms, writes `0x57` (`DFU_MAGIC_UF2_RESET`) to `GPREGRET`, and calls `SCB::sys_reset()`.
- The product string prefix `TOTEM Rust` keeps `just _port` working, so `just flash <side>` needs no reset double-tap once this firmware runs.
- `QK_BOOT` in the keymap reaches the same reset path through `Command::EnterBootloader`. Reason: a way into the bootloader that needs neither a terminal nor the reset button.
- The HID interfaces and CDC share one `UsbDevice`. The control buffer stays 64 bytes. Descriptor buffers stay as in the existing binaries: config 256 bytes, BOS 256 bytes, MSOS 256 bytes. The mission that adds HID confirms on hardware that the device enumerates. A buffer that is too small fails during `Builder` setup at boot, and `crash.rs` reports it on the next boot.

## VBUS and clocks

`vbus.rs` is the `battery-test` `vbus_task`: poll `POWER.USBREGSTATUS` every 100 ms, request HFCLK from MPSL while VBUS is present, and feed `SoftwareVbusDetect`. Reason: MPSL owns the `CLOCK_POWER` interrupt (see `README.md`). The POWER USB interrupt fixup from `README.md` runs at init (step 3 in `01-architecture.md`).
