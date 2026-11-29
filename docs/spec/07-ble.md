# 07 BLE

**Decided:** BLE HID to the host with one bonded host and no profile switching. A BLE link between the halves on the same TrouBLE/SDC stack. The left half is the central of the split link and talks to the host. The right half is the peripheral. The S140 SoftDevice in flash stays unused.

All of this file is **proposed** unless marked. The split link protocol is in `08-split-link.md`; this file covers the stack, the host link, security and output routing.

## Roles and stack configuration

| Half | Host link role | Split link role | `nrf-sdc` features | `trouble-host` features |
| ---- | -------------- | --------------- | ------------------ | ----------------------- |
| left | peripheral (GATT server: HID) | central (GATT client) | `peripheral`, `central` | `peripheral`, `central`, `scan`, `gatt`, `derive`, `security`, `default-packet-pool` |
| right | none | peripheral (GATT server: split service) | `peripheral` | `peripheral`, `gatt`, `derive`, `security`, `default-packet-pool` |

The Cargo features `left` and `right` turn on the side-specific dependency features (see `10-build-and-tooling.md`). Reason: the right half links the smaller peripheral-only SDC library.

SDC builder per side:

```text
left:  Builder::new()?.support_adv().support_peripheral().support_scan().support_central()
           .peripheral_count(1)?.central_count(1)?.buffer_cfg(MTU, MTU, 3, 3)?
right: Builder::new()?.support_adv().support_peripheral()
           .peripheral_count(1)?.buffer_cfg(MTU, MTU, 3, 3)?
```

`build_sdc` checks `required_memory()` against the `sdc::Mem<N>` size and panics with both numbers if it is too small. Reason: `battery-test` only logs this; on the keyboard a too-small buffer must stop the boot visibly.

TrouBLE resources:

| Half | `HostResources<P, CONNS, CHANNELS, ADV_SETS, BONDS>` |
| ---- | ---------------------------------------------------- |
| left | `<DefaultPacketPool, 2, 2, 1, 2>` |
| right | `<DefaultPacketPool, 1, 2, 1, 1>` |

Packet pool: start with the `trouble-host` default (16 packets x 251 bytes, about 4 KiB). Reports are at most 8 bytes, so M6 tries `default-packet-pool-mtu-128` and `default-packet-pool-size-8` and keeps them if the host still reads the 92-byte report map (long reads) (**unverified**).

## Device address

Each half uses a static random address from its FICR `DEVICEADDR`, with the two top bits set (existing `device_address()` in `battery-test`). Reason: the address is stable across reflashes, so bonds stay valid; it differs between the halves without configuration.

No resolvable private address for the keyboard in v1. Reason: privacy adds an IRK exchange and address rotation for little gain on a desktop keyboard. The host's own RPA is resolved by TrouBLE from the host IRK in the bond.

## Host link GATT layout (left half)

| Service | Characteristic | UUID | Properties | Permission | Value |
| ------- | -------------- | ---- | ---------- | ---------- | ----- |
| GAP (by TrouBLE `GapConfig::Peripheral`) | Device Name, Appearance | 0x2A00, 0x2A01 | read | open | `DEVICE_NAME`; `appearance::human_interface_device::KEYBOARD` (0x03C1) |
| Device Information 0x180A | PnP ID | 0x2A50 | read | open | `[0x02, 0x09, 0x12, 0x01, 0x00, 0x00, 0x01]`: vendor ID source USB, VID 0x1209, PID 0x0001, version 0x0100 (little endian) |
| Battery 0x180F | Battery Level | 0x2A19 | read, notify | encrypted | percent, from SAADC every 60 s |
| HID 0x1812 | HID Information | 0x2A4A | read | encrypted | `[0x11, 0x01, 0x00, 0x02]`: bcdHID 1.11, country 0, flags NormallyConnectable |
| HID | Report Map | 0x2A4B | read | encrypted | `BLE_REPORT_MAP` (92 bytes) |
| HID | HID Control Point | 0x2A4C | write without response | encrypted | ignored (suspend hints) |
| HID | Report: keyboard input | 0x2A4D + Report Reference 0x2908 `[0x01, 0x01]` | read, notify | encrypted | `KeyboardReport::to_bytes()` |
| HID | Report: keyboard LED output | 0x2A4D + Report Reference 0x2908 `[0x01, 0x02]` | read, write, write without response | encrypted | 1 byte, ignored in v1 |
| HID | Report: consumer input | 0x2A4D + Report Reference 0x2908 `[0x02, 0x01]` | read, notify | encrypted | `ConsumerReport::to_bytes()` |

Reasons:

- The HID over GATT profile requires the HID, Battery and Device Information services. Battery Service is therefore in v1 even though battery reporting is not a v1 feature.
- No Protocol Mode characteristic and no boot report characteristics. Reason: the profile requires them only for boot-protocol support, and BLE hosts use report protocol (**unverified** across hosts: M6 tests macOS, Windows, Linux; if one fails, add Protocol Mode 0x2A4E with value 1).
- Every HID characteristic requires encryption (TrouBLE macro attribute `encrypted`). Reason: hosts expect HID over an encrypted link, and an open report characteristic would let any central read keystrokes.

`BLE_REPORT_MAP` is the two USB descriptors from `06-usb-hid.md` with a Report ID item after each top-level `Collection (Application)`: `0x85, 0x01` for the keyboard and `0x85, 0x02` for the consumer collection. Length: 65 + 2 + 23 + 2 = 92 bytes.

## Advertising (host link)

| Field | Value |
| ----- | ----- |
| Type | Connectable scannable undirected (legacy) |
| Data | Flags `LE_GENERAL_DISCOVERABLE \| BR_EDR_NOT_SUPPORTED`; Appearance 0x03C1; complete 16-bit UUIDs `[0x1812]`; Complete Local Name `DEVICE_NAME` |
| Interval | 30 to 45 ms for 30 s after boot or disconnect, then 1022.5 ms |
| When | Whenever no host is connected |

Reason for the two intervals: a fast window makes pairing and reconnect quick; the slow interval is one of Apple's recommended values (QA1931) and costs little.

## Connection parameters (host link)

After the link is encrypted, the keyboard requests:

| Parameter | Value |
| --------- | ----- |
| Interval | 7.5 to 15 ms |
| Peripheral latency | 30 |
| Supervision timeout | 4 s |

Reason: these are ZMK's defaults, proven with this module on macOS, Windows and Linux. Apple's QA1931 asks for a 15 ms gap between interval min and max; Apple hosts pick 15 ms in practice. Latency 30 lets the keyboard sleep through idle events (at most 31 x 15 ms = 465 ms between radio events when idle). Sending a report does not wait for the latency: the peripheral may transmit at any connection event.

## Security and pairing

| Setting | Value | Reason |
| ------- | ----- | ------ |
| `trouble-host` feature | `security` | Needed for HID. It pulls in `p256`, `aes`, `cmac` and `rand_chacha` (justified dependency growth; size reported in M6). |
| Secure Connections only | `set_secure_connections_only(true)` | LE Secure Connections is supported by every current host. Legacy pairing (`legacy-pairing` feature) adds code and weaker keys. |
| IO capabilities | `NoInputNoOutput` | Just Works pairing. Passkey entry would need the keymap to route digits to the security manager during pairing; not in v1. |
| Resulting level | `SecurityLevel::Encrypted` (unauthenticated) | Risk accepted in `13-risks-and-questions.md` R5. |
| Security request | `conn.request_security()` right after connect | A bonded host then encrypts at once with the stored key, so reports can flow without waiting for the host to hit a protected characteristic. |
| Bondable | `true` while no host bond exists; `false` while one exists, except for the bonded host | One bonded host (**decided**). A second host cannot replace the bond without `BT_CLR`. |

Pairing flow:

1. The host connects and pairs (Just Works, LESC).
2. `ConnectionEvent::PairingComplete { bond: Some(info), .. }` arrives.
3. `ble/host.rs` converts `info` into a `BondRecord` (`PeerRole::Host`) and asks `storage.rs` to write a new store image.
4. The host writes the CCCDs of the input reports. When the client attribute table changes, `ble/host.rs` saves `get_client_att_table()` into the host record. Writes are coalesced: at most one store write per 5 s. Reason: hosts write several CCCDs in a burst.

Reconnect flow (bonded host):

1. At boot, `storage.rs` loads the store; `ble_task` calls `stack.add_bond_information()` for the host record.
2. The host connects. The keyboard requests security; the link encrypts with the stored LTK.
3. On encryption, `ble/host.rs` restores the CCCDs with `set_client_att_table()` from the record, before the first notification. Reason: a host that reconnects does not rewrite CCCDs; without the restore, every notification would be dropped as unsubscribed.
4. `HOST_BLE_STATE` becomes `Ready`.

`BT_CLR` (`Command::ClearHostBond`):

1. `keys_task` sends the command to `ble_task` on `COMMANDS`.
2. `ble_task` disconnects the host if connected, calls `stack.remove_bond_information()`, and writes a store image without the host record.
3. Advertising restarts in the fast window, bondable.

## Reconnect behaviour

| Event | Action |
| ----- | ------ |
| Host disconnects or supervision timeout | `HOST_BLE_STATE` = `Advertising`. The router releases all keys on BLE (no host to receive it, so it only resets router state). Advertising restarts in the fast window. |
| Encryption fails (host lost its bond) | Disconnect. Keep the stored bond. Reason: the user may have paired the host again with a new keyboard bond only on the host side; `BT_CLR` is the explicit reset. Documented in the manual checklist. |
| Non-bonded central connects while a bond exists | Allow GATT discovery, refuse pairing (`set_bondable(false)`), disconnect after 10 s without encryption. |

## Output routing between USB and BLE (proposed)

Both host links can be present: USB cable plugged in and a BLE host connected. `keys_task` owns a `Router` that picks one transport.

```text
transport = if USB_STATE in {Configured, Suspended}      → Usb
            else if HOST_BLE_STATE == Ready               → Ble
            else                                          → None
```

Rules:

- USB wins when configured. Reason: a cable is an explicit user choice, has lower latency, and costs no battery.
- `Suspended` counts as USB. Reason: the host is asleep on the cable; a key press must wake it (remote wakeup), not jump to BLE.
- On a change from transport A to transport B: send `KeyboardReport::EMPTY` and an empty `ConsumerReport` on A (if A can still receive), then `Engine::current()` on B. Reason: a key held during the switch must not stick on A, and must appear on B.
- With transport `None`, the engine keeps running and reports are dropped. When a transport appears, it gets `Engine::current()`.
- The BLE host link stays connected while USB is active. Reason: unplugging the cable then switches to BLE without a reconnect delay.

`Router` is pure logic over two state enums. It lives in `totem-core` as `totem_core::route` (interface in `02-core-crate.md`) so its transition rules are host-tested.

## Battery Service source

The left half samples VBAT on P0.31 every 60 s with the SAADC code from `battery-test` (`raw_to_battery_mv`, `lipo_percent`). These two functions move into `totem_core::battery` so they are host-tested. While VBUS is present the reading is the charger voltage (about 4.17 V, `README.md`); the service then reports 100 %.
