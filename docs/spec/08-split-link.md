# 08 Split link

**Decided:** BLE link between the halves on the same TrouBLE/SDC stack. The left half is the central; the right half is the peripheral.

All of this file is **proposed** unless marked.

## Who owns what

| State | Owner | Mirror |
| ----- | ----- | ------ |
| Right matrix scan and debounce | right | none |
| Right stable state (`MatrixBits`) | right (source of truth) | left, in `SplitReceiver` |
| Keymap, layer state, engine, reports | left | none |
| Host bond | left | none |
| Split bond | each half stores the other half's identity and key | |

Reason: the right half is a remote scanner. All interpretation happens in one place, so the halves never disagree on layer state, and the right half's firmware does not change when the keymap changes. ZMK uses the same split on this board.

## GATT layout (right half server)

| Item | UUID | Properties | Permission |
| ---- | ---- | ---------- | ---------- |
| Split service | `6e4b1000-7a3c-4d2b-9f1e-546f74656d00` | | |
| Key state characteristic | `6e4b1001-7a3c-4d2b-9f1e-546f74656d00` | read, notify | encrypted |

The UUID base is the one `battery-test` already uses for its custom characteristic (`6e4b0001-...`), with `1xxx` for the split service. Reason: one project-owned base, and no clash with the battery-test UUID.

## Message format (`totem_core::split::SplitMessage`)

The key state characteristic value and every notification are one 5-byte message:

| Byte | Field | Value |
| ---- | ----- | ----- |
| 0 | version | `SPLIT_PROTOCOL_VERSION` = 1 |
| 1 | seq | `u8`, +1 (wrapping) for every message the right half produces |
| 2 | state bits 0..7 | matrix index 0..7 |
| 3 | state bits 8..15 | matrix index 8..15 |
| 4 | state bits 16..23 | matrix index 16..19; bit 16 and bits 20..23 must be 0 |

The message carries the full stable state of the right matrix, not a delta. Reason: any single message brings the left half fully up to date, so a missed message or a reconnect needs no replay.

Decode rules: wrong length → `WrongLength`; version ≠ 1 → `UnknownVersion`; reserved bits set → `ReservedBitsSet`. The left half disconnects on `UnknownVersion` and shows `split: version mismatch` in `diag`. Reason: two firmware versions on the halves must fail loudly, not type wrong keys.

## Message flow

```text
right matrix_task ──MatrixBits──▶ SPLIT_TX (Channel, 32) ──▶ split peripheral future
                                                               │ seq += 1
                                                               │ notify(SplitMessage)
                                                               ▼  (BLE link layer: acked, retransmitted, in order)
left split central future ── decode ── SplitReceiver::accept ── geometry::diff_events(Right, old, new, now)
                                                               ▼
                                                           KEY_EVENTS ──▶ keys_task
```

- One notification per stable-state change. Every change is queued, never merged. Reason: a press and a release inside one 7.5 ms interval must both reach the engine, or a fast tap disappears.
- No application-level acks. Reason: the BLE link layer acknowledges and retransmits every packet, and delivers in order. A message can only be lost when the link drops, and resync after reconnect covers that.
- The left half timestamps right-half events on arrival (`Millis` from the left clock). Reason: the halves share no clock. Later timing features (mod-tap) see the true order of arrival, which is the order the user experiences.
- The left half counts sequence gaps (`SplitReceiver::gaps`) for `diag`. A gap means a bug or a reconnect, never normal operation.

## Connection

| Parameter | Value | Reason |
| --------- | ----- | ------ |
| Interval | 7.5 ms (min = max) | Lowest BLE interval; sets right-key latency. ZMK default for split. |
| Peripheral latency | 30 | The right half wakes at least every 31 x 7.5 = 232.5 ms when idle. It still sends at the next event when a key changes. |
| Supervision timeout | 2 s | Must exceed 2 x 232.5 ms. 2 s bounds how long a right key can stay stuck when the right half loses power. |
| PHY | 1M | Default. 2M halves radio-on time; evaluate in the power mission (**unverified** saving and range). |
| Connection event length | 2.5 ms | Leaves room for the host link on the same radio (**unverified**: setting via an SDC vendor command; not exposed by the `nrf-sdc` 0.4 builder). |

Central-to-peripheral data can wait up to 232.5 ms because of peripheral latency. v1 sends nothing in that direction, so this costs nothing now. A later left-to-right feature must account for it.

## Advertising and discovery

Right half:

| State | Advertising |
| ----- | ----------- |
| Not connected | Connectable undirected. Data: Flags; complete 128-bit UUID list `[split service]`; shortened name `TOTEM R`. Interval 30 ms for 30 s after boot or disconnect, then 250 ms. |
| Connected | None. Reason: `peripheral_count(1)`; no second central can connect. |

The 250 ms slow interval keeps reconnect after a left-half reboot under about 1 s, at about 20 µA average while the left half is off. The left half is rarely off while the right is on.

Left half:

| State | Action |
| ----- | ------ |
| No split bond | Scan (passive) for the split service UUID. Connect to the first match. Pair. |
| Split bond stored | Connect with `filter_accept_list = [bonded right address]`. No scan. |
| Connect attempt | Scan interval 60 ms, window 30 ms for 30 s; then interval 1.28 s, window 30 ms. Repeat until connected. Reason: fast reconnect after a short drop, low current when the right half is off. |

## Pairing and bonds

- Both halves use the same security settings as the host link: LESC only, `NoInputNoOutput`, level `Encrypted` (`07-ble.md`).
- The left half initiates security after connect (`request_security()` as central sends the pairing request).
- Each half stores the other's bond as `PeerRole::SplitPeer` in its bond store.
- **Pairing window:** a half that already holds a split bond accepts a new split pairing only during its first 60 s after boot. Outside the window, pairing from an unknown peer is refused. Reason: re-pairing needs physical presence (power-switch toggle), so a nearby device cannot take over the right half while the left half is off.
- To re-pair the halves: switch both halves off and on within 60 s of each other. The left half, failing encryption with its stored right address, falls back to the scan-and-pair path inside its window and replaces the bond.

## Subscription

The left half writes the key state CCCD after every connect, then reads the characteristic once. Reason: the GATT client controls its own subscription, so the right half need not persist CCCD state; the read gives the current state even if no key changes.

The left half discovers the split service and characteristic handles on every connect. Reason: discovery takes a few connection events (tens of ms) and avoids a handle cache that could go stale after a firmware update.

## Loss and reconnect handling

| Event | Right half | Left half |
| ----- | ---------- | --------- |
| Link drops | Restart fast advertising. While not connected, drain `SPLIT_TX` and keep only the latest state. | `SplitReceiver::reset()` returns the pressed bits; `Engine::release_side(Right)` releases those keys and the router sends the reports. Start the connect loop. |
| Link restored | After the left subscribes, notify only on new changes. | Subscribe, read the key state, `accept()` it. Keys held during the drop appear as fresh presses. |
| Right half reboots | Same as link drops, plus `seq` restarts at 0. | `SplitReceiver` resets `last_seq` on every reconnect, so the restart is not counted as a gap. |
| `SPLIT_TX` full while connected | `matrix_task` waits on `send().await`. A 32-deep queue full means the link is stalled; the scan slows instead of dropping events. | none |

## Latency

Right key to left `KEY_EVENTS`: detection (up to 1 ms) + up to one split interval (7.5 ms) + decode (under 0.1 ms). Worst case without packet loss: about 8.6 ms. Each retransmission adds 7.5 ms. Full budget in `05-scan-and-power.md`.
