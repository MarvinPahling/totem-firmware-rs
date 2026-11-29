# 04 Hardware map

Source: `docs/hardware/totem_0_3.net` (KiCad netlist of PCB rev 0.3). `U1` is the left XIAO, `U2` the right XIAO. Each half has its own copy of every net, with suffix `_L` or `_R`.

## XIAO pin to nRF pin

The netlist symbol `xiao-ble` labels each pad with both functions, for example pad 5 = `A8_SDA/0.04_H`. The `0.04` part is the nRF52840 pin. The Dn names come from the Seeed XIAO pinout (TinyGo and NuttX board docs agree). Both sources give the same nRF pin for every pad below.

## Matrix pin table (decided by the PCB; table verified from the netlist)

Both halves use the same XIAO pads for the same net index. The `board.rs` pin map is therefore one table; only the matrix-to-key-index mapping differs between sides.

| Net (left / right) | XIAO pad (U1 / U2) | XIAO name | nRF pin | Direction in firmware |
| ------------------ | ------------------ | --------- | ------- | --------------------- |
| `ROW0_L` / `ROW0_R` | 1 | D0 | P0.02 | input, pull-down, sense high |
| `ROW1_L` / `ROW1_R` | 2 | D1 | P0.03 | input, pull-down, sense high |
| `ROW2_L` / `ROW2_R` | 3 | D2 | P0.28 | input, pull-down, sense high |
| `ROW3_L` / `ROW3_R` | 4 | D3 | P0.29 | input, pull-down, sense high |
| `COL0_L` / `COL0_R` | 5 | D4 | P0.04 | output, standard drive |
| `COL1_L` / `COL1_R` | 6 | D5 | P0.05 | output, standard drive |
| `COL2_L` / `COL2_R` | 11 | D10 | P1.15 | output, standard drive |
| `COL3_L` / `COL3_R` | 10 | D9 | P1.14 | output, standard drive |
| `COL4_L` / `COL4_R` | 9 | D8 | P1.13 | output, standard drive |

Cross-check: QMK's `keyboard.json` for the XIAO RP2040 build lists rows `GP26..GP29` (= D0..D3) and columns `GP6, GP7, GP3, GP4, GP2` (= D4, D5, D10, D9, D8). This is the same pad order as the netlist.

## Diode direction and scan method

- Each switch pin 1 is on a `COLn` net. Switch pin 2 goes to the diode anode (`Dxn` pin 2, `A`). The diode cathode (`Dxn` pin 1, `K`) is on a `ROWn` net. Example: `SWL1` pin 1 = `COL0_L`, pin 2 = `Net-(DL1-A)`, `DL1` pin 1 (K) = `ROW0_L`.
- Current flows from column to row: **COL2ROW**. QMK `keyboard.json` (`"diode_direction": "COL2ROW"`) and ZMK `totem.dtsi` (`diode-direction = "col2row"`) agree.
- Scan method (proposed): drive one column high, read all four rows. A row reads high when the switch at that column and row is closed. Rows use the internal pull-down. ZMK configures the same (`GPIO_ACTIVE_HIGH | GPIO_PULL_DOWN` on the rows).
- Diodes block current from a driven column into other columns, so there is no ghosting with any number of keys pressed.
- Diode part: the netlist says only `D_Small`, footprint SOD-123 (**unverified**: the part number; the TOTEM build guide is the place to check). A high row sits at about 3.3 V minus the diode drop. With a 1N4148W-class diode at the pull-down current (about 250 µA), the drop is about 0.6 V, so the row reads about 2.7 V. The nRF52840 input-high threshold is 0.7 x VDD = 2.31 V. The margin is about 0.4 V (**unverified** on hardware: the M3 key test covers it).

## Switch to matrix position

The netlist gives this wiring for both halves. `SWx` stands for `SWL` on the left and `SWR` on the right.

| Row \ Col | 0 | 1 | 2 | 3 | 4 |
| --------- | - | - | - | - | - |
| 0 | SWx1 | SWx2 | SWx3 | SWx4 | SWx5 |
| 1 | SWx6 | SWx7 | SWx8 | SWx9 | SWx10 |
| 2 | SWx11 | SWx12 | SWx13 | SWx14 | SWx15 |
| 3 | SWx16 | none | SWx17 | SWx18 | SWx19 |

Matrix position `(3, 1)` (matrix index 16) has no switch on either half.

## Key index table (proposed order; physical placement unverified)

The key index follows ZMK's TOTEM numbering (`zmk-config-totem` issue 5). The physical placement comes from QMK's `keyboard.json` layout, which maps each matrix position to an x/y position. On the right half, column 0 is the outer (pinky) column, because the right PCB is mirrored. **Unverified:** that each switch sits where QMK says. The M3 and M4 hardware checklists press every key and compares the reported key index with this table.

| Key index | Half | Row, col | Switch | Physical place |
| --------- | ---- | -------- | ------ | -------------- |
| 0 .. 4 | left | (0, 0) .. (0, 4) | SWL1 .. SWL5 | top row, outer to inner |
| 5 .. 9 | right | (0, 4) .. (0, 0) | SWR5 .. SWR1 | top row, inner to outer |
| 10 .. 14 | left | (1, 0) .. (1, 4) | SWL6 .. SWL10 | home row, outer to inner |
| 15 .. 19 | right | (1, 4) .. (1, 0) | SWR10 .. SWR6 | home row, inner to outer |
| 20 | left | (3, 0) | SWL16 | outer pinky key, left of the bottom row |
| 21 .. 25 | left | (2, 0) .. (2, 4) | SWL11 .. SWL15 | bottom row, outer to inner |
| 26 .. 30 | right | (2, 4) .. (2, 0) | SWR15 .. SWR11 | bottom row, inner to outer |
| 31 | right | (3, 0) | SWR16 | outer pinky key, right of the bottom row |
| 32, 33, 34 | left | (3, 2), (3, 3), (3, 4) | SWL17, SWL18, SWL19 | thumbs, outer to inner |
| 35, 36, 37 | right | (3, 4), (3, 3), (3, 2) | SWR19, SWR18, SWR17 | thumbs, inner to outer |

`totem_core::geometry::LAYOUT` encodes exactly this table.

## Wake pins (proposed)

- All four row pins (P0.02, P0.03, P0.28, P0.29) wake the MCU. In idle scan, all five columns are driven high and each row has `SENSE = High`. Any key press pulls its row high, which sets the GPIO `DETECT` signal and raises the GPIOTE `PORT` event.
- `embassy-nrf` 0.11 implements this in `Input::wait_for_high()` (`src/gpiote.rs`: it sets `SENSE` on the pin and wakes on the latched `PORT` event). It uses no GPIOTE channel. Reason to prefer it over GPIOTE `IN` channels: `PORT` events add almost no idle current, while each active `IN` channel adds a steady current in the order of 10 µA (nRF52840 product spec, GPIOTE electrical specification; **unverified**: exact figure).
- The same row configuration would wake the chip from System OFF. System OFF is not in v1 (see `05-scan-and-power.md`).

## Other board pins

None of these is part of the matrix. Firmware rules for each:

| Signal | Pin | Source | Firmware rule |
| ------ | --- | ------ | ------------- |
| `TX_L` / `TX_R` | P1.11 (pad 7, D6) | netlist: to TRRS jack `J1`/`J2` pin A | Unused in v1. Leave disconnected (reset default). Reason: v1 uses BLE between halves. |
| `RX_L` / `RX_R` | P1.12 (pad 8, D7) | netlist: to TRRS jack pin B | Unused in v1. Leave disconnected. |
| `VCC_L` / `VCC_R` | 3V3 (pad 12) | netlist: to TRRS jack pin D | Hardware only. The build guide warns that TRRS plus battery can damage the board. Never connect a TRRS cable. |
| `RESET_L` / `RESET_R` | RESET (pad 17) | netlist: to reset button `RSW1`/`RSW2` | Hardware. Double-tap enters the UF2 bootloader. |
| `BAT+_L` / `BAT+_R` | BAT (pad 19) | netlist: via power switch `PSW1`/`PSW2` | Hardware. |
| Red LED | P0.26 | `README.md`, Zephyr board file | Active low. Off in v1 (output high, or left disconnected). |
| Green LED | P0.30 | same | Active low. Off in v1. |
| Blue LED | P0.06 | same | Active low. Off in v1. |
| VBAT divider enable | P0.14 | `battery-test` code comment | Drive low at boot and keep low. Reason: driven high, P0.31 sees more than VDD. Cost: about 2.8 µA through the 1.51 MΩ divider at 4.2 V. |
| VBAT sense | P0.31 (AIN7) | `battery-test` | SAADC input for the BLE Battery Service (left half, M6). |
| Charge rate | P0.13 | Seeed wiki (**unverified**) | Leave untouched. |
| QSPI flash P25Q16H | QSPI pins | Zephyr `xiao_ble_common.dtsi` | Unused. Put into deep power-down at boot (M8, **unverified** current saving). |
| NFC1 / NFC2 | P0.09 / P0.10 | netlist: unconnected | Unused. |
| SWDIO / SWCLK | pads 15 / 16 | netlist: unconnected | No debug probe on the PCB. |
