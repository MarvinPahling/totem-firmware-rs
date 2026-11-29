# 05 Scan and power

**Decided:** event-driven scan, the MCU sleeps between key events, no fixed polling loop while idle. Eager per-key debounce, about 5 ms, set in the TOML.

## Matrix driver (proposed)

`matrix.rs` owns 5 column `Output`s and 4 row `Input`s (pins in `04-hardware-map.md`). It has two modes.

```text
            any row senses high
   ┌──────┐ ─────────────────────▶ ┌────────┐
   │ Idle │                        │ Active │──▶ every 1 ms: scan, debounce, send changes
   └──────┘ ◀───────────────────── └────────┘
            debouncer.is_settled()
```

### Idle scan

1. Drive all 5 columns high.
2. Await `select4` over `row[i].wait_for_high()` for the 4 rows.
3. On wake: drive all columns low, switch to active scan, and scan at once (no wait for the first tick).

The CPU sleeps in the executor's `WFE` while it waits. Row inputs with pull-downs and high columns draw no current while no key is pressed.

### Active scan

`Timer::after_millis(1).await` between scans paces the active scan. Each scan:

```text
for col in 0..5:
    columns[col].set_high()
    cortex_m::asm::delay(SETTLE_CYCLES)      // 2 µs at 64 MHz = 128 cycles
    read rows 0..3 into MatrixBits at (row, col)
    columns[col].set_low()
    cortex_m::asm::delay(DISCHARGE_CYCLES)   // 2 µs: the row pull-down drains the line
```

Then:

1. `changed = debouncer.update(raw)`.
2. If `changed` is not empty, send `debouncer.stable()` on the side's channel (left: turned into `KeyEvent`s by `geometry::diff_events` and sent on `KEY_EVENTS`; right: sent on `SPLIT_TX`).
3. If `debouncer.is_settled()`, return to idle scan.

Rules:

- Busy-wait with `cortex_m::asm::delay`, not `embassy_time`. Reason: the time driver ticks at 32.768 kHz (about 30.5 µs per tick), so `Timer` and `block_for` cannot express 2 µs.
- One full scan takes about 20 µs of CPU. At 1 kHz that is a 2 % duty cycle, only while a key is held or a lockout runs.
- The settle and discharge delays are **unverified**. The row line is a 13 kΩ pull-down (nRF52840 typical) against a few tens of pF; the RC constant is under 1 µs, so 2 µs leaves margin. If the hardware test shows a key reported in the wrong column, raise both to 5 µs.
- The debounce lockout counts scans. `lockout_scans = DEBOUNCE_MS`, because one scan is at least 1 ms apart. If the executor delays a scan, the lockout gets longer in real time, never shorter. That is the safe direction.
- Use `Timer::after_millis(1)`, not `Ticker`. Reason: `Ticker::next` in `embassy-time` 0.5.1 fires at once for every missed tick (`src/timer.rs`: it adds one period per call while `expires_at <= now`). After an executor stall, several scans would run back to back, and a lockout counted in scans would end early in real time. `Timer::after` only drifts later.
- A delayed scan costs latency, never a lost event, because the debouncer compares levels, not edges.

## Debounce algorithm

Eager per-key debounce, specified in `02-core-crate.md` (`Debouncer`). Summary: the first scan that sees a change reports it; that key then ignores its input for `debounce_ms` scans. Press latency added by debounce: 0 ms. Minimum time between two reported changes of one key: `debounce_ms + 1` ms.

## Clocks and regulators (proposed)

| Item | Setting | Reason | Status |
| ---- | ------- | ------ | ------ |
| CPU | 64 MHz from HFINT when idle-woken; HFXO only on request | The CPU does not need the crystal. MPSL starts HFXO for radio events; `vbus.rs` holds it while USB is powered. | proposed |
| LFCLK | RC oscillator with MPSL calibration (`MPSL_RECOMMENDED_RC_CTIV`) | Works today in `battery-test`. A Seeed forum thread reports intermittent boot failures with the 32 kHz crystal under Zephyr. | proposed |
| LFCLK crystal | Evaluate in the power mission | The crystal saves RC calibration wakeups and allows tighter BLE window widening (20 ppm against 500 ppm). | unverified |
| DC/DC `reg1` | `config.dcdc.reg1 = true` | The Zephyr board file for this module enables it, so the inductor exists. It cuts radio current by about 40 % against the LDO (nRF52840 product spec). | proposed; unverified until M3 boots with it |
| DC/DC `reg0` | Off | `reg0` regulates VDDH to VDD. The XIAO feeds VDD from its own 3.3 V regulator. | proposed |

## Interrupt priorities (proposed)

| Priority | Users | Rule |
| -------- | ----- | ---- |
| 0 | MPSL: RADIO, RTC0, TIMER0 | Set by `nrf-mpsl`. Never assign anything else here. |
| 1 | none | Reserved, so MPSL timing never competes. |
| 2 | GPIOTE, RTC1 (`embassy-time`), USBD, RNG | Set in `embassy_nrf::config::Config` and with `set_priority` before use. |
| 3 | SAADC | Battery sampling can wait. |
| 4 | MPSL low-priority SWI (`EGU0_SWI0`), CLOCK_POWER | Set by `nrf-mpsl`. |

## Sleep strategy (proposed)

- The CPU sleeps whenever no task is ready. The Embassy thread-mode executor does this with `WFE`.
- No task loops on a timer to check a flag. A task that waits for data awaits a `Channel` or `Signal`.
- Two timer loops are allowed while idle, each with a stated cost:
  - `vbus_task` polls VBUS every 100 ms. Reason: MPSL owns the `CLOCK_POWER` interrupt (see `README.md`). Cost: about 10 µs of CPU per wake, under 1 µA average.
  - The left half samples the battery every 60 s for the BLE Battery Service (M6). Cost: under 1 µA average.
- Radio: peripheral latency on both links lets a peripheral skip idle connection events (see `07-ble.md`, `08-split-link.md`).
- USBD is enabled only while VBUS is present. `embassy-usb` does this through the VBUS detect object.
- LEDs stay off.
- System OFF (deep sleep, wake by a key, then reboot and reconnect) is out of v1. It is a later mission, because it needs reconnect-time measurements first.

## Latency budget (proposed)

From the switch closing to the report leaving the keyboard. `Ti` is the host BLE connection interval, chosen by the host within the keyboard's requested range (7.5 to 15 ms; Apple hosts typically use 15 ms).

| Stage | Left key | Right key | Notes |
| ----- | -------- | --------- | ----- |
| Detection from idle scan | under 0.05 ms | under 0.05 ms | PORT event, interrupt, executor wake. |
| Detection during active scan | up to 1 ms | up to 1 ms | Waits for the next tick. Worst case below uses this. |
| Debounce | 0 | 0 | Eager. |
| Split link | none | up to 7.5 ms | Notification waits for the next connection event. Peripheral latency does not delay peripheral-to-central data. |
| Engine and channels | under 0.1 ms | under 0.1 ms | |
| USB | up to 1 ms | up to 1 ms | `bInterval` = 1 ms. |
| BLE host link (instead of USB) | up to `Ti` | up to `Ti` | |
| **Worst case, USB** | **about 2.1 ms** | **about 9.6 ms** | |
| **Worst case, BLE host, `Ti` = 15 ms** | **about 16.1 ms** | **about 23.6 ms** | |

The worst cases assume no radio packet loss. Each lost packet adds one connection interval on that link.

A second worst case on the left: both links share one radio. The MPSL scheduler can push one link's event back by one interval when the two collide. The split link connection event length is kept short (2.5 ms) to make this rare (**unverified**: SDC event-length setting name in `nrf-sdc` 0.4).

## Targets (proposed)

These answer the open items "latency target" and "idle-current target" in `docs/decisions.md`.

Latency, worst case without packet loss, measured from switch close to report sent:

| Path | Target | Reasoning |
| ---- | ------ | --------- |
| Left key, USB | ≤ 3 ms | Budget 2.1 ms plus margin. Matches a polled 1 kHz USB keyboard. |
| Right key, USB | ≤ 12 ms | Budget 9.6 ms plus margin. One split-link interval is the floor. |
| Left key, BLE | ≤ `Ti` + 3 ms | The host link interval is outside firmware control. |
| Right key, BLE | ≤ `Ti` + 12 ms | Same. |

Average current, battery powered, links connected, no typing, DC/DC on:

| Half | Target | Reasoning |
| ---- | ------ | --------- |
| Right (split peripheral, latency 30) | ≤ 30 µA | About 10 to 15 µA of radio (one connection event per 232.5 ms), about 3 µA system idle, 2.8 µA divider, QSPI flash standby until it is put in deep power-down. |
| Left (host peripheral + split central at 7.5 ms) | ≤ 400 µA | The central must attend every split-link event; at about 2 to 3 µC per event that is 270 to 400 µA. The host link with latency adds about 10 µA. |
| Either half, advertising after the 30 s fast window | ≤ 60 µA | Advertising every 1 s with three channels. |

What this means for battery life (battery size **unverified**: the case fits 15 x 22 x 7.5 mm, about 110 to 180 mAh): right half months, left half about 2 weeks of continuous on-time. The split interval is the main lever: 15 ms halves the left half's radio current and adds 7.5 ms to right-key latency. That trade is question Q2 in `13-risks-and-questions.md`.

Measurement: the human measures currents with a Power Profiler Kit II or similar on the battery pads. Missions cannot measure current. Each mission that touches power reports the expected effect only.

Latency measurement: `diag.rs` reports the largest time from `KeyEvent.at` to the report being handed to the transport, in µs. Radio stages stay analytical, because the halves share no clock.
