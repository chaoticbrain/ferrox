# Ferrox UI Walkthrough

This document shows every screen that the Ferrox firmware draws, as ASCII screenshots.
Each mockup is based on the drawing code in `crates/ferrox-core/src/ui/`,
`calib.rs`, `runtime.rs`, and `board/`. It follows the code's text strings, layout order,
and widgets.

> **Reference target:** FlySky FS-i6X (128 x 64 monochrome ST7567 LCD, AFHDS 2A
> internal RF). Other radios use the same screens. The labels that differ per board
> (switch names, pin names, menu entries behind feature flags) are noted where they occur.

---

## Contents

- [How to Read the Screenshots](#how-to-read-the-screenshots)
- [Screen Map](#screen-map)
- [1. Boot and System Screens](#1-boot-and-system-screens)
- [2. Flight Dashboard](#2-flight-dashboard)
- [3. Dashboard Overlays](#3-dashboard-overlays)
- [4. Settings Menu](#4-settings-menu)
- [5. Model Setup Submenus](#5-model-setup-submenus)
- [6. Protocol and Receiver Setup](#6-protocol-and-receiver-setup)
- [7. Mixer Screens](#7-mixer-screens)
- [8. Channel and Output Screens](#8-channel-and-output-screens)
- [9. Radio Setup Submenus](#9-radio-setup-submenus)
- [10. Monitor, Diagnostics, and System Info](#10-monitor-diagnostics-and-system-info)

---

## How to Read the Screenshots

Each screenshot is a 32-column frame that stands for the 128 x 64 pixel LCD.
One column is about 4 px, the width of the small `4x6` font. Text in the large `6x10`
font is drawn at its normal string length, so the proportions are close but not exact.

| Symbol | Meaning |
| :--- | :--- |
| `+----+` / `\|` | LCD edge |
| `\|----\|` | 1 px horizontal divider (header line at y = 11, footer line at y = 55) |
| `>...<` | Highlighted (inverted) list row, the current cursor |
| `[...]` around a value | Value in edit mode |
| `[----#----]` | Bipolar channel gauge. `#` is the 3 px cursor and the center tick is under it. |
| `[####.....]` | Bar gauge or progress bar (filled part is `#`) |
| `\|\|..` | 4 RX signal bars (`\|` active, `.` baseline dot) |
| `[#]` | Battery glyph |
| `^` `-` `v` | Switch position glyph (up, middle, down) |
| `\|. . . . .\|` | Scroll fold. Rows above it are visible when the screen opens; rows below it are reached by scrolling. |

**Standard screen structure (menus):**

```
+--------------------------------+
|            TITLE               |  <- draw_header(): 6x10 centered, y = 2
|--------------------------------|  <- divider y = 11
| Row 0                          |  <- draw_list_row(): 4 rows, 9 px each, y = 14
| Row 1                          |
| Row 2                          |
| Row 3                          |
|--------------------------------|  <- divider y = 55
|Footer hint text (4x6)          |  <- draw_footer(): y = 57
+--------------------------------+
```

**Tall screenshots:** when a list holds more rows than fit on the LCD (4 list rows, or 3 icon
rows on the main menu), the screenshot is drawn taller to show every row. The scroll fold
marks where the physical screen ends when the list first opens.

**Keys:** `OK` selects, edits, or confirms. `ESC` (Cancel) goes back. `UP` / `DN` move the
cursor or change a value. Hold `OK` on the dashboard to open the menu. Rotary-encoder radios
swap UP and DN while editing, so a clockwise turn always increases the value.

---

## Screen Map

```
Power on
 ├─ Splash ─────────────────────────────────────────┐
 ├─ (hold OK at boot) Calibration Wizard 1/2 → 2/2 → OK
 ├─ Safety Warning (throttle / switches not safe)   │
 └─ (bootloader keys) DFU Bootloader                │
                                                    ▼
Flight Dashboard  P1 … P5  (+ Touch Trim, + MultiSwitch pages, + F5J page)
 │   overlays: Timer Reset, Shutdown, Bind footer
 │
 └─ Hold OK ─► SETTINGS MENU
     ├─ Model Select
     ├─ Model Setup
     │   ├─ Timers: [SETUP] ────► TIMER n SETUP
     │   ├─ Protocol ───────────► PROTOCOL SETUP
     │   │                          ├─ [Configure Module] ─► CRSF DEVICES ─► CRSF CONFIG
     │   │                          └─ [Forward Prog] ─────► DSM FORWARD PROG
     │   ├─ Telemetry: [SETUP] ─► TELEM DASH SETUP
     │   ├─ Vario: [SETUP] ─────► VARIO SETUP
     │   ├─ Soaring ────────────► SOARING / F5J SETUP        (feature: soaring)
     │   └─ Logic Sw: [L1..L8] ─► LOGICAL SWITCHES
     ├─ Dual Rate/Expo ─────────► INPUTS / D/R EXPO
     ├─ Throttle Curve ─────────► THROTTLE CURVE
     ├─ Mixer ──────────────────► MIXER
     │                             ├─ GVars ─► GLOBAL VARIABLES
     │                             └─ M01..  ─► EDIT MIX nn
     ├─ MultiSwitch ────────────► MULTISWITCH ─► MULTISWITCH n ─► MULTISWITCH BUTTON  (feature: multiswitch)
     ├─ Channels ───────────────► CHANNELS (1..18)
     ├─ Outputs ────────────────► OUTPUTS ─► OUTPUT CHn
     ├─ Radio Setup ────────────► RADIO SETUP
     │                             ├─ USB Passthru ─► USB PASSTHROUGH   (feature: usb-passthrough)
     │                             ├─ Flash Multi ──► FLASH MULTI (SD)  (feature: sd-logging, F4)
     │                             ├─ Hardware Ext ─► HARDWARE EXT
     │                             └─ Input Modes ──► INPUT MODES
     ├─ Channel Monitor ────────► CHANNELS (1-6 / 7-12 / 13-18)
     ├─ Calibration ────────────► Calibration Wizard
     ├─ Diagnostics ────────────► ANALOG / EXT SW / EXT ANALOG / STORAGE / RF-UART
     └─ System Info ────────────► SYSTEM INFORMATION ─► (OK) DFU Bootloader
```

---

## 1. Boot and System Screens

### 1.1 Splash Screen

Source: `ui/splash.rs` → `draw_splash()`. The screen shows the 28 x 27 Ferrox delta emblem,
the brand name, the board firmware ID, and the version with its git hash.

```
+--------------------------------+
|                                |
|              /\                |
|             /  \               |
|            / /\ \              |
|           / /  \ \             |
|          /_/____\_\            |
|                                |
|           FERROX-RC            |
|                                |
|       ferrox-flysky-i6x        |
|                                |
|        v1.0.0 (ae036ba)        |
+--------------------------------+
```

### 1.2 DFU Bootloader Screen

Source: `ui/splash.rs` → `draw_bootloader()`. It appears when the radio enters STM32 DFU
mode, including from **System Info → [OK] DFU Mode**.

```
+--------------------------------+
|              /\                |
|             /  \               |
|            / /\ \              |
|           / /  \ \             |
|          /_/____\_\            |
|                                |
|           BOOTLOADER           |
|    ------------------------    |
|     STM32 DFU MODE ACTIVE      |
|    Waiting for USB host...     |
+--------------------------------+
```

### 1.3 Pre-flight Safety Warning

Source: `runtime.rs` → `run_preflight_check()`. It blocks start-up while the throttle is
not safe or a switch (SA to SD) is out of position. RF sends only safe idle values.
`ESC` skips the check.

```
+--------------------------------+
|        SAFETY WARNING!         |
|--------------------------------|
| THROTTLE NOT AT IDLE!          |
|                                |
| SWITCH WARNING:                |
| [SA] [SC]                      |
|                                |
|--------------------------------|
|Lower Thr/Safe SW  [ESC]Skip    |
+--------------------------------+
```

The throttle line and the footer depend on the error:

| Condition | Throttle line | Footer |
| :--- | :--- | :--- |
| Throttle high | `THROTTLE NOT AT IDLE!` | `Lower Thr/Safe SW  [ESC]Skip` |
| Throttle not centered (center-throttle models) | `CENTER THROTTLE STICK!` | `Center Thr/Safe SW [ESC]Skip` |
| Heli throttle hold off (SA must be down) | `THROTTLE HOLD OFF!` | `Hold Thr/Safe SW   [ESC]Skip` |

### 1.4 Calibration Wizard: Step 1 (Center)

Source: `calib.rs` → `CalibWizard::update()`. Open it by holding `OK` at boot, or from
**Settings → Calibration**.

```
+--------------------------------+
|       CALIBRATION (1/2)        |
|--------------------------------|
| 1. Center all sticks           |
|    & rotary pots.              |
|                                |
| 2. Move THR to middle!         |
|                                |
|--------------------------------|
|[OK] Next             [ESC] Exit|
+--------------------------------+
```

While the `OK` key is still held from the previous step, the footer reads
`Release [OK] key...`.

### 1.5 Calibration Wizard: Step 2 (Limits)

Each stick has an extent gauge. The fill grows from the center as you move the stick
toward each end, and `|` shows the live position. A stick reads `OK` once it has covered
enough travel. Configured pots appear on the right.

```
+--------------------------------+
|       CALIBRATION (2/2)        |
|--------------------------------|
|A [=======|========]  OK  V1 OK |
|E [=====|=======   ]  OK  [-|--]|
|T [   ===|======   ]  --  V2 -- |
|R [  ======|====   ]  --  [-|  ]|
|                                |
|--------------------------------|
|Stir sticks & pots    [ESC] Exit|
+--------------------------------+
```

* GENERAL models label the sticks `1 2 3 4` instead of `A E T R`.
* When every stick and pot is ready, the footer changes to `[OK] Save   ...   [ESC] Exit`.

### 1.6 Calibration Wizard: Complete

```
+--------------------------------+
|        CALIBRATION (OK)        |
|--------------------------------|
|                                |
|   CALIBRATION SAVED!           |
|                                |
|    Flash updated OK            |
|                                |
|--------------------------------|
|Ready                           |
+--------------------------------+
```

---

## 2. Flight Dashboard

Source: `ui/dashboard/`. The dashboard has 5 base pages. Touch radios add a 6th page
(Touch Trim). CRSF models can add one page per enabled MultiSwitch slot, and models with
soaring enabled add one F5J page. `UP` / `DN` (or the scroll wheel) cycle through the
pages. Hold `OK` to open the menu.

### 2.0 Status Bar (all dashboard pages)

Source: `ui/dashboard/status_bar.rs`. It shows the model name (or `M01` to `M20` if the
name is empty), 4 RX signal bars, the link status, the TX battery voltage, and the battery
glyph.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
```

The link status field shows one of the following:

| State | Text |
| :--- | :--- |
| RF chip fault (non-CRSF) | `E:xx` (last chip ID in hex) |
| Binding | `BIND` |
| USB simulator mode | `U:SIM` |
| PPM output enabled | `PPM` |
| CRSF connected | `L:87%` (link quality) |
| MPM / CC2500 connected | `87dB` |
| AFHDS 2A / DSM connected | `R:87%` |
| No telemetry | `NO RX` |

When the battery drops below the warning level, the voltage text blinks inverted
(`[6.02V]` drawn white on black).

### 2.1 P1/5: Sticks, Trims, Switches, Pots

Source: `pages/gimbals.rs` and `board/i6x.rs::render_default_layout()`.
Aileron, elevator, and rudder use centered gauges, and the 1 px tick marks the trim.
Throttle uses a left-to-right progress bar. The switch row shows SA to SD, and the
VRA / VRB split pot bar sits on the right.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
|A [---------#---------]      0% |
|E [-------|----#------]     18% |
|T [#######            ]     35% |
|R [------#---|--------]    -22% |
|                                |
| A ^  B -  C v  D ^  VR [--#--] |
|                        [----#] |
|--------------------------------|
|P1/5                Hold OK:Menu|
+--------------------------------+
```

**Variants:**

* **GENERAL model type**: the rows use raw gimbal axes, labeled `RH RV LV LH`, and all
  four are bipolar gauges.
* **Ext switches enabled (SE/SF mod)**: the switch row shows six slots, `A B C D E F`.
* **Custom ADC modes / P7 analog**: an adaptive row packs any number of 2-pos, 3-pos,
  and 6-pos switches (6-pos shows its position number) plus a stacked pot cluster.

Footer variants:

```
|--------------------------------|
|P1/5                Hold OK:Menu|   normal
|--------------------------------|
|P1/5        05:32   Hold OK:Menu|   timer running (inverts and blinks when it expires)
|--------------------------------|
|TRM E:+12           Hold OK:Menu|   right after a trim key press
|--------------------------------|
|              [ESC] Finish Bind |   binding (every dashboard page)
```

### 2.2 P2/5: Channel Monitor, CH 1-10

Source: `pages/channels.rs`. The page has two columns of 5 channels. Each row has a bar
gauge and the pulse width in microseconds.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
| 1:[####   ]1500| 6:[#     ]1000|
| 2:[####   ]1500| 7:[#     ]1000|
| 3:[#      ]1000| 8:[#     ]1000|
| 4:[####   ]1500| 9:[#     ]1000|
| 5:[#      ]1000|10:[#     ]1000|
|                |               |
|--------------------------------|
|P2/5             CH 1-10 MONITOR|
+--------------------------------+
```

### 2.3 P3/5: Channel Monitor, CH 11-18

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
|11:[####   ]1500|15:[###   ]1500|
|12:[####   ]1500|16:[###   ]1500|
|13:[####   ]1500|17:[###   ]1500|
|14:[####   ]1500|18:[###   ]1500|
|                                |
|                                |
|--------------------------------|
|P3/5            CH 11-18 MONITOR|
+--------------------------------+
```

### 2.4 P4/5: Model Dashboard

Source: `pages/model.rs`. The page shows the model name and type, receiver ID, throttle
curve summary, and live RX voltage plus RSSI (LQ on CRSF). A trailing `*` marks a value
older than 2.5 s.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
|MODEL 01      AIRPLANE          |
|RxID: 1A2B3C4D                  |
|TCrv: 5-PT    LINEAR            |
|RX:5.12V      RSSI: 92%         |
|                                |
|--------------------------------|
|P4/5             MODEL DASHBOARD|
+--------------------------------+
```

With no telemetry, the last line shows the protocol state instead, for example
`AFHDS2A: DISCONNECTED`, `CRSF: DISCONNECTED`, `MPM: NO TELEM`, `CC2500: NO TELEM`, or
`DSM: NO TELEM`. On CRSF the RSSI field becomes `LQ: 98%`.

### 2.5 P5/5: Telemetry Sensors (AFHDS 2A / MPM / DSM)

Source: `pages/telemetry.rs`, default slot layout.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
|RSSI: 92%      |RX:  5.12V      |
|LINK: OK       |TX:  6.02V      |
|TX: 001234     |mRSS: 71%       |
|RX: 001198     |mRX: 4.98V      |
|               |                |
|--------------------------------|
|P5/5           TELEMETRY SENSORS|
+--------------------------------+
```

`mRSS` and `mRX` are the session minimums. MPM / CC2500 show RSSI in `dB`.
The link line reads `LINK: DISC` when the receiver is lost.

### 2.6 P5/5: CRSF Link Diagnostics (CRSF / ELRS)

```
+--------------------------------+
|MODEL 01    ||||  L:98% 7.81V[#]|
|--------------------------------|
|LQ: 98%        |PWR: 250mW      |
|RS: -62dB      |RATE: 250Hz     |
|SNR: 9dB       |4S:  15.8V      |
|ANT: 1         |CAP: 0420       |
|               |                |
|--------------------------------|
|P5/5              CRSF LINK DIAG|
+--------------------------------+
```

If the flight pack reports a cell count, the battery label shows it (`4S:`). Otherwise
it reads `BAT:`.

### 2.7 P5/5: Custom Telemetry Tiles

The page switches to a 2 x 2 tile grid when you pick custom sensors in
**Model Setup → Telemetry: [SETUP]**. Each tile has a small label and a large value.
A `*` marks stale data, and an unused slot shows `SLOT OFF`.

```
+--------------------------------+
|MODEL 01    ||||  L:98% 7.81V[#]|
|--------------------------------|
| CAP mAh       | PWR mW         |
| 420           | 250            |
|---------------+----------------|
| SNR dB        | TIMER          |
| 9dB           | 05:32          |
|--------------------------------|
|P5/5                CUSTOM TELEM|
+--------------------------------+
```

Available sensors: RX BAT, LINK Q / RSSI, TX BAT, CURRENT, CAP mAh, PWR mW, SNR dB, RATE,
ANTENNA, PKTS TX, PKTS RX, TIMER, VSPD, ALT, CELLS, RPM, TEMP, GSPD, SATS, HDG, PITCH,
ROLL, 1RSS, 2RSS, GALT, TRSS, TQLY, TSNR.

### 2.8 Touch Trim Page (i6S / touch radios only)

Source: `pages/touch_trim.rs`. A 3 x 2 grid of large tap targets, made to be used without
looking. A tile inverts while you press it. Tap the status bar to go back to P1.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|----------+----------+----------|
|  < AIL   |  ^ ELE   |  AIL >   |
|          |          |          |
|   -7     |   +12    |   -7     |
|----------+----------+----------|
|  < RUD   |  v ELE   |  RUD >   |
|          |          |          |
|   +0     |   +12    |   +0     |
+----------+----------+----------+
```

### 2.9 MultiSwitch Page (CRSF + `multiswitch` feature)

Source: `pages/multiswitch.rs`. The page has 8 toggle tiles. An ON tile is filled black,
the selected tile (key radios) has an inner frame, and a momentary button has a second
inner frame. Labels come from presets (`NAV`, `HEAD`, `FOG`, ...) or default to `SW1` to `SW8`.

```
+--------------------------------+
|MODEL 01    ||||  L:98% 7.81V[#]|
|--------------------------------|
|+------++------++------++------+|
||#NAV##||[HEAD]|| FOG  || BEAC ||
|+------++------++------++------+|
|+------++------++------++------+|
|| STRB ||##SW6#|| SW7  || SW8  ||
|+------++------++------++------+|
|--------------------------------|
|P6/7           MS 32 OK:Switch  |
+--------------------------------+
```

On touch radios the footer reads `Hold:Menu`. Without CRSF the page shows only
`CRSF REQUIRED` (or `USB SIM: NO RF` in simulator mode).

### 2.10 F5J / F3K Soaring Page (`soaring` feature)

Source: `pages/f5j.rs`. The top row shows the start height, max and min altitude, and a
phase/time badge (`RDY` `MOT` `ZOOM` `GLD`). The badge inverts during the motor and zoom
phases and after landing. Below it is an auto-scaling altitude graph over a 15-minute
time axis.

```
+--------------------------------+
|MODEL 01    ||||  L:98% 7.81V[#]|
|--------------------------------|
|F5J:182 M:204 m:96      GLD 4:37|
|210               :    R:4.02V  |
|  |     /\__      :             |
|  |    /    \___  :             |
|  |   /         \_:__           |
|  |  /          .  :            |
|0 | /              :            |
|  +-------+--------+-------+    |
|          5m      10m      15m  |
+--------------------------------+
```

After landing, the right-hand overlay shows the landing bonus and net score, for example
`B:50 S:982.4`. A `!` after the start height marks a restart.

---

## 3. Dashboard Overlays

### 3.1 Timer Reset (hold progress, then confirmation)

Source: `runtime.rs` → `draw_timer_reset_modal()`.

```
+--------------------------------+
|MODEL 01    ||||  R:92% 6.02V[#]|
|--------------------------------|
|A [----+--------------------+   |
|E [----|    RESET TIMER     |   |
|T [####| [##########      ] |   |
|R [----+--------------------+   |
|                                |
|--------------------------------|
|P1/5        05:32   Hold OK:Menu|
+--------------------------------+
```

```
|    +--------------------+      |
|    |                    |      |
|    |    TIMER RESET!    |      |
|    +--------------------+      |
```

### 3.2 Shutdown Guard and Shutdown Progress

Source: `board/mod.rs` → `draw_shutdown_overlay()`. If the model is armed or the RF link
is active, the radio asks for a second deliberate hold before it powers off.

```
+--------------------------------+
|MODEL 01    ||||  L:98% 7.81V[#]|
|-+----------------------------+-|
| |     ARMED & LINK ACT!      | |
| |                            | |
| |    RELEASE, THEN HOLD      | |
| |        TO CONFIRM          | |
| +----------------------------+ |
|--------------------------------|
|P1/5                Hold OK:Menu|
+--------------------------------+
```

The title changes to `MODEL ARMED!` or `LINK ACTIVE!` when only one guard applies.
During a normal power-off hold:

```
|    +--------------------+      |
|    |    SHUTDOWN...     |      |
|    | [###########     ] |      |
|    +--------------------+      |
```

---

## 4. Settings Menu

### 4.1 Settings Menu (Main Menu)

Source: `menu/screens/main_menu.rs`. The menu shows 3 rows at a time with 12 x 12 icons,
a scrollbar on the right, and a position counter in the footer.

```
+--------------------------------+
|         SETTINGS MENU          |
|--------------------------------|
|>[ic] Model Select             <|
| [ic] Model Setup               |
| [ic] Dual Rate/Expo            |
|. . . . . . . . . . . . . . . . |
| [ic] Throttle Curve            |
| [ic] Mixer                     |
| [ic] MultiSwitch      (feature)|
| [ic] Channels                  |
| [ic] Outputs                   |
| [ic] Radio Setup               |
| [ic] Channel Monitor           |
| [ic] Calibration               |
| [ic] Diagnostics               |
| [ic] System Info               |
|--------------------------------|
|[OK] Select   [ESC] Exit    1/13|
+--------------------------------+
```

On the LCD each item is a 14 px row with a 12 x 12 icon, and a scrollbar runs down the right
edge. The footer counter (`1/13`) follows the cursor. Without the `multiswitch` feature
the list has 12 items.

### 4.2 Model Select

Source: `menu/screens/model.rs` → `update_select()`. The list has 20 model slots, and
`[*]` marks the active model.

```
+--------------------------------+
|      SELECT MODEL (1-20)       |
|--------------------------------|
| M01:MODEL 01 [*]               |
|>M02:WING                      <|
| M03:QUAD 5IN                   |
| M04:MODEL 04                   |
|. . . . . . . . . . . . . . . . |
| M05:MODEL 05                   |
| M06:MODEL 06                   |
| M07:MODEL 07                   |
| M08:MODEL 08                   |
| M09:MODEL 09                   |
| M10:MODEL 10                   |
| M11:MODEL 11                   |
| M12:MODEL 12                   |
| M13:MODEL 13                   |
| M14:MODEL 14                   |
| M15:MODEL 15                   |
| M16:MODEL 16                   |
| M17:MODEL 17                   |
| M18:MODEL 18                   |
| M19:MODEL 19                   |
| M20:MODEL 20                   |
|--------------------------------|
|[OK] Load     [ESC] Back        |
+--------------------------------+
```

### 4.3 Model Setup

Source: `menu/screens/model.rs` → `update_setup()`.

```
+--------------------------------+
|          MODEL SETUP           |
|--------------------------------|
|>Name:     MODEL 01            <|
| Type:     AIRPLANE             |
| Arm Sw:   NONE                 |
| Timers: [SETUP]                |
|. . . . . . . . . . . . . . . . |
| Copy: [OK Duplicate]           |
| Protocol:       AFHDS 2A       |
| Telemetry: [SETUP]             |
| Vario: [SETUP]                 |
| SD Log:   ARMED   (sd-logging) |
| Soaring:  F5J     (soaring)    |
| Logic Sw: [L1..L8]             |
| Reset: [OK Defaults]           |
|--------------------------------|
|[OK] Select    [ESC] Back       |
+--------------------------------+
```

The `SD Log` and `Soaring` rows only exist when the `sd-logging` and `soaring` features are
compiled in.

**Name editing:** the current character gets its own inverted cursor block, and each `OK`
moves to the next character.

```
|>Name:     MOD#L 01            <|
|--------------------------------|
|[OK] Next Char [ESC] Done       |
```

**Copy:** while editing, the row reads `Copy -> M05` and the footer reads
`[OK] Duplicate [ESC] Cancel`.

Model types: `AIRPLANE` `GLIDER` `HELICOPTER` `MULTI / QUAD` `GENERAL` (and `BAIT BOAT`
with the `baitboat` feature).

---

## 5. Model Setup Submenus

### 5.1 Timer Setup

Source: `menu/screens/model.rs` → `update_timer_setup()`. The header follows the selected
timer (`TIMER 1 SETUP`, `TIMER 2 SETUP`, ...).

```
+--------------------------------+
|         TIMER 1 SETUP          |
|--------------------------------|
|>Timer:                TIMER 1 <|
| Target:            00:00 (UP)  |
| Mode:                   LEVEL  |
| Start:              THs (RUN)  |
|. . . . . . . . . . . . . . . . |
| Stop:                    NONE  |
| Reset:                   NONE  |
| Beeps:                     ON  |
| Action:               [Reset]  |
|--------------------------------|
|[OK] Edit/Cycle    [ESC] Back   |
+--------------------------------+
```

Start triggers: `OFF` `THs (RUN)` `THt (LTCH)` `ALWAYS` or a switch condition.

### 5.2 Telemetry Dashboard Setup

Source: `menu/screens/setup.rs` → `update_telem_setup()`. It picks the four P5 tiles and
the RSSI / LQ alarm levels.

```
+--------------------------------+
|        TELEM DASH SETUP        |
|--------------------------------|
|>Top-L:                 RX BAT <|
| Top-R:                 RSSI %  |
| Btm-L:                 TX BAT  |
| Btm-R:                CURRENT  |
|. . . . . . . . . . . . . . . . |
| Reset Sw:                NONE  |
| Action:               [Reset]  |
| RSSI Low:             AUTO 45  |
| RSSI Crit:            AUTO 30  |
|--------------------------------|
|[OK] Edit/Cycle    [ESC] Back   |
+--------------------------------+
```

On CRSF the last two labels read `LQ Low:` and `LQ Crit:`.

### 5.3 Vario Setup

Source: `menu/screens/model.rs` → `update_vario_setup()`.

```
+--------------------------------+
|          VARIO SETUP           |
|--------------------------------|
|>Switch:                   OFF <|
| Climb Dead:           +0.2m/s  |
| Sink Dead:            -1.0m/s  |
| Sink Mode:              PULSE  |
|. . . . . . . . . . . . . . . . |
| Motor Mute:           ENABLED  |
|--------------------------------|
|[OK] Edit/Cycle    [ESC] Back   |
+--------------------------------+
```

Sink modes are `MUTE` `PULSE` `DRONE`.

### 5.4 Soaring / F5J Setup (`soaring` feature)

Source: `menu/screens/soaring.rs`.

```
+--------------------------------+
|      SOARING / F5J SETUP       |
|--------------------------------|
|>Mode:            F5J          <|
| Motor Ch:        CH3           |
| Work Time:       10m           |
| On Thr:          10%           |
|. . . . . . . . . . . . . . . . |
| Off Thr:         5%            |
| Min Climb:       2s            |
| Land Alt:        5m            |
| Hold Secs:       3s            |
| Audio Cues:      ON            |
|--------------------------------|
|[OK] Edit    [ESC] Back         |
+--------------------------------+
```

Modes are `OFF` `F5J` `F3K`. With the mode set to `OFF`, only the `Mode` row is shown. The edit footer reads `[UP/DN] Val   [OK] Done`.

### 5.5 Logical Switches

Source: `menu/screens/mixer.rs` → `update_logical_switches()`. `[ON]` shows the live state
of the switch being edited.

```
+--------------------------------+
|        LOGICAL SWITCHES        |
|--------------------------------|
|>Switch:         L1 [ON]       <|
| Func:           a>x            |
| V1:             Thr            |
| V2:             +50            |
|. . . . . . . . . . . . . . . . |
| AND Sw:         ---            |
| Delay:          0.0s           |
| Durat:          Cont.          |
|--------------------------------|
|[OK] Edit   [ESC] Back          |
+--------------------------------+
```

For `STKY` and `EDGE` the `Delay:` row becomes `Max:`. `Durat:` is `Cont.` or a time in seconds.
Functions are `OFF a>x a<x |a|>x |a|<x AND OR XOR a=b a>b a<b STKY EDGE`.
The V2 label changes with the function (`V2:`, `Min:`, `Reset:`).

---

## 6. Protocol and Receiver Setup

Source: `menu/screens/setup.rs` → `update_rx_setup()`. Open it from
**Model Setup → Protocol**. The rows depend on the model's protocol.

### 6.1 AFHDS 2A (FS-i6X internal)

```
+--------------------------------+
|         PROTOCOL SETUP         |
|--------------------------------|
| Proto:               AFHDS 2A  |
|>[Bind: 1A2B3C4D]              <|
| Link:             2-Way (Tlm)  |
| Power:             100mW (HI)  |
|. . . . . . . . . . . . . . . . |
| Servo Hz:                50Hz  |
| RX Out:                   PWM  |
| Serial:                 i-BUS  |
| Range Test:               OFF  |
|--------------------------------|
|[OK] Start Bind   [ESC] Exit    |
+--------------------------------+
```

Power levels are `100mW (HI)`, `10mW (MID)`, `1mW (LOW)`, and `100uW (TST)`. When no receiver
is bound, the bind row reads `[Bind: 1-Way A3]`.

### 6.2 CRSF / ExpressLRS

```
+--------------------------------+
|         PROTOCOL SETUP         |
|--------------------------------|
| Proto:                   CRSF  |
| Module:        External (Bay)  |
| Baud:             420k (ELRS)  |
|>Duplex:             Half (1W) <|
|. . . . . . . . . . . . . . . . |
| Arm Mode:           CH5 (Std)  |
| RX Num:                    00  |
| [Configure Module]             |
|--------------------------------|
|[OK] Toggle Mode  [ESC] Exit    |
+--------------------------------+
```

Radios without an external bay have no `Module:` row.
Baud rates are `115.2k (Low)`, `416.6k (TBS)`, `420k (ELRS)`, `921.6k (Fast)`, and `1.875M (Max)`.

### 6.3 MPM 4-in-1 / CC2500

```
+--------------------------------+
|         PROTOCOL SETUP         |
|--------------------------------|
| Proto:             MPM 4-in-1  |
| Module:        External (Bay)  |
| Status:                    OK  |
|>Mode:                   FrSky <|
|. . . . . . . . . . . . . . . . |
| Sub:                      D16  |
| Ch. Mode:        CH_16 (1-16)  |
| Bind Opt:               Telem  |
| [Bind Receiver]                |
| RX Num:                    00  |
| Freq Tune:                 +0  |
| AutoBind:                 OFF  |
| Low Pwr:                  OFF  |
| Range Check:              OFF  |
| Failsafe:                Hold  |
| FS Thr:                1000us  |
| DSM Tools:         [Fwd Prog]  |
|--------------------------------|
|[OK] Edit         [ESC] Exit    |
+--------------------------------+
```

Some rows depend on the selected mode: `Sub:` appears only for modes with sub-protocols,
`Ch. Mode:` and `Bind Opt:` only for modes with a D16 option, `FS Thr:` only when failsafe is
supported, and `DSM Tools:` only for DSM over MPM (`dsm-fwd-prog` feature).

### 6.4 Spektrum DSM

```
+--------------------------------+
|         PROTOCOL SETUP         |
|--------------------------------|
| Proto:           SPEKTRUM DSM  |
| Module:        External (Bay)  |
|>Mode:               DSMX 11ms <|
| Bus:              Native 125k  |
|. . . . . . . . . . . . . . . . |
| RX Num:                    00  |
| [Bind DSM Receiver]            |
| Power:                 NORMAL  |
| [Forward Prog]                 |
|--------------------------------|
|[OK] Cycle Mode   [ESC] Exit    |
+--------------------------------+
```

`Power:` toggles between `NORMAL` and `RANGE TEST`.

### 6.5 CRSF Devices (device discovery)

Source: `menu/screens/crsf.rs`. Open it from **[Configure Module]**.

```
+--------------------------------+
|          CRSF DEVICES          |
|--------------------------------|
|                                |
| Searching for devices...       |
|                                |
| Listening for pings (1Hz)      |
|                                |
|--------------------------------|
|[OK] Scan   [ESC] Back          |
+--------------------------------+
```

```
+--------------------------------+
|          CRSF DEVICES          |
|--------------------------------|
|>ExpressLRS TX           [TX]  <|
| ExpressLRS RX           [RX]   |
| BetaFlight              [FC]   |
|                                |
|--------------------------------|
|[OK] Select   [ESC] Back        |
+--------------------------------+
```

### 6.6 CRSF Config (device parameters)

The screen loads first:

```
+--------------------------------+
|          CRSF CONFIG           |
|--------------------------------|
|                                |
|   Loading...                   |
|                                |
|                                |
|--------------------------------|
|Please wait...  [ESC] Abort     |
+--------------------------------+
```

Then it shows the parameter tree, titled with the device name. Folders end in `>`, and
selections, numbers, and info fields are right-aligned:

```
+--------------------------------+
|       ExpressLRS TX            |
|--------------------------------|
|>Packet Rate          250Hz    <|
| Telem Ratio          1:64      |
| TX Power                   >   |
| WiFi Connectivity          >   |
|--------------------------------|
|[OK] Edit     [ESC] Devices     |
+--------------------------------+
```

A command parameter opens a confirmation box:

```
+--------------------------------+
|       ExpressLRS TX            |
|--------------------------------|
|  +--------------------------+  |
|  |    Run: [Bind]?          |  |
|  |                          |  |
|  |   [OK] Yes  [ESC] No     |  |
|  +--------------------------+  |
|--------------------------------|
|[OK] Confirm   [ESC] Cancel     |
+--------------------------------+
```

Other states: `Loading items...`, `No parameters found` (`[OK] Retry   [ESC] Devices`), and
`Empty folder` (`[ESC] Up`).

### 6.7 DSM Forward Programming (`dsm-fwd-prog` feature)

Source: `menu/screens/dsm.rs`.

```
+--------------------------------+
|        DSM FORWARD PROG        |
|--------------------------------|
|                                |
| Connecting to RX...            |
|                                |
| Ensure DSMX telemetry RX is bou|
|                                |
|--------------------------------|
|[OK] Retry   [ESC] Back         |
+--------------------------------+
```

After the receiver answers, its menu pages are shown. Editable lines show their value,
and links show `>`:

```
+--------------------------------+
|      FORWARD PROGRAMMING       |
|--------------------------------|
|>Gyro settings               > <|
| Other settings              >  |
| Relearn Servo Settings      >  |
| Fail-safe                   >  |
|--------------------------------|
|[OK] Select  [ESC] Back         |
+--------------------------------+
```

Text-generator pages (receiver-drawn info screens) show 5 lines of 4x6 text with the
footer `[UP/DN/OK] Nav  [ESC] Exit`.

---

## 7. Mixer Screens

### 7.1 Inputs / Dual Rate and Expo

Source: `menu/screens/mixer.rs` → `update_dual_rate()`.

```
+--------------------------------+
|       INPUTS / D/R EXPO        |
|--------------------------------|
|>Switch:        ALWAYS         <|
| Input:         Roll            |
| Hi Rate:       100             |
| Lo Rate:       70              |
|. . . . . . . . . . . . . . . . |
| Hi Expo:       +0%             |
| Lo Expo:       +0%             |
|--------------------------------|
|[OK] Edit   [ESC] Exit          |
+--------------------------------+
```

The input axis cycles through `Roll`, `Pitch`, and `Yaw`.

### 7.2 Throttle Curve

Source: `menu/screens/mixer.rs` → `update_throttle_curve()`. The left side holds the
settings, and the right side plots the live curve. A 3 x 3 dot marks the selected point.

```
+--------------------------------+
|         THROTTLE CURVE         |
|--------------------------------|
|Pts: 5-PT           +----------+|
|Crv: LINEAR         |        .#||
|                    |      ..  ||
|+-----------------+ |    ..    ||
|| P04:  75%       | |  ..      ||
|+-----------------+ |..        ||
|                    +----------+|
|--------------------------------|
|[OK] Edit Pt   [ESC] Back       |
+--------------------------------+
```

* With the cursor on `Pts` or `Crv`, the box shows `Pts: 1..5` and the footer reads
  `[OK] Toggle    [ESC] Back`.
* In point edit mode the `P04` box inverts and the footer reads `[OK] Next Pt   [ESC] Done`.
* Point modes are `5-PT`, `7-PT`, and `9-PT`. Curve modes are `LINEAR` and `SMOOTH`.

### 7.3 Mixer

Source: `menu/screens/mixer.rs` → `update_wing_mixer()`. The screen shows the preset
mixer type, its parameter (if it has one), a link to the global variables, and 32
free mix lines.

```
+--------------------------------+
|             MIXER              |
|--------------------------------|
|>Type:  DELTA/ELEVON           <|
| Diff   +20                     |
| GVars: [Edit GV1..5]           |
| M01: CH5   <-  SA              |
|. . . . . . . . . . . . . . . . |
| M02: [DISABLED]                |
| M03: [DISABLED]                |
| M04: [DISABLED]                |
| M05: [DISABLED]                |
| M06: [DISABLED]                |
| M07: [DISABLED]                |
| M08: [DISABLED]                |
| M09: [DISABLED]                |
| M10: [DISABLED]                |
| M11: [DISABLED]                |
| M12: [DISABLED]                |
| M13: [DISABLED]                |
| M14: [DISABLED]                |
| M15: [DISABLED]                |
| M16: [DISABLED]                |
| M17: [DISABLED]                |
| M18: [DISABLED]                |
| M19: [DISABLED]                |
| M20: [DISABLED]                |
| M21: [DISABLED]                |
| M22: [DISABLED]                |
| M23: [DISABLED]                |
| M24: [DISABLED]                |
| M25: [DISABLED]                |
| M26: [DISABLED]                |
| M27: [DISABLED]                |
| M28: [DISABLED]                |
| M29: [DISABLED]                |
| M30: [DISABLED]                |
| M31: [DISABLED]                |
| M32: [DISABLED]                |
|--------------------------------|
|[OK] Select/Edit   [ESC] Back   |
+--------------------------------+
```

The parameter row (`Diff` here) only appears for preset types that take a parameter, so the
list has 34 or 35 rows. Preset types: `OFF`, `DELTA/ELEVON`, `V-TAIL`,
`FLAPERON`, `DIFF THRUST`, `TANK`, `M-TAIL`, `CROW/BFLY`.

### 7.4 Edit Mix Line

Source: `menu/screens/mixer.rs` → `update_mixer_line_edit()`.

```
+--------------------------------+
|          EDIT MIX 01           |
|--------------------------------|
|>Target:         CH5           <|
| Source:         SA             |
| Wt Src:         None           |
| Weight:         +100%          |
|. . . . . . . . . . . . . . . . |
| Offset:         +0%            |
| Switch:         ON             |
| Mode:           ADD (+)        |
|--------------------------------|
|[OK] Edit   [ESC] Back          |
+--------------------------------+
```

Modes are `ADD (+)`, `MULT (*)`, and `REPL (:=)`.
While a source is being edited, moving a stick, switch, or pot selects it automatically.

### 7.5 Global Variables

```
+--------------------------------+
|        GLOBAL VARIABLES        |
|--------------------------------|
|>GV1:            +0            <|
| GV2:            +0             |
| GV3:            +0             |
| GV4:            +0             |
|. . . . . . . . . . . . . . . . |
| GV5:            +0             |
|--------------------------------|
|[OK] Edit   [ESC] Back          |
+--------------------------------+
```

### 7.6 MultiSwitch Setup (`multiswitch` feature)

Source: `menu/screens/multiswitch.rs`. Each model has 4 slots, one CRSF address each.

```
+--------------------------------+
|          MULTISWITCH           |
|--------------------------------|
|>MS 1                32        <|
| MS 2                OFF        |
| MS 3                OFF        |
| MS 4                OFF        |
|--------------------------------|
|[OK] Select  [ESC] Back         |
+--------------------------------+
```

The slot page sets the address and the 8 button labels. `S` means toggle and `T` means
momentary.

```
+--------------------------------+
|         MULTISWITCH 1          |
|--------------------------------|
|>Address:            32        <|
| F1:  NAV                 S     |
| F2:  HEAD                S     |
| F3:  HORN                T     |
|. . . . . . . . . . . . . . . . |
| F4:  FOG                 S     |
| F5:  BEAC                S     |
| F6:  STRB                S     |
| F7:  SW7                 S     |
| F8:  SW8                 S     |
|--------------------------------|
|[OK] Select  [ESC] Back         |
+--------------------------------+
```

```
+--------------------------------+
|       MULTISWITCH BUTTON       |
|--------------------------------|
|>Label:          HORN          <|
| Type:           MOMENTARY      |
|                                |
|                                |
|--------------------------------|
|[UP/DN] Edit  [ESC] Done        |
+--------------------------------+
```

---

## 8. Channel and Output Screens

### 8.1 Channels (source assignment)

Source: `menu/screens/channels.rs` → `update_aux_channels()`.

```
+--------------------------------+
|        CHANNELS (1..18)        |
|--------------------------------|
| CH1 :   Roll                   |
| CH2 :   Pitch                  |
| CH3 :   ThC                    |
| CH4 :   Yaw                    |
|. . . . . . . . . . . . . . . . |
|>CH5 :   SA                    <|
| CH6 :   SB                     |
| CH7 :   VRA                    |
| CH8 :   VRB                    |
| CH9 :   SC                     |
| CH10:   SD                     |
| CH11:   None                   |
| CH12:   None                   |
| CH13:   None                   |
| CH14:   None                   |
| CH15:   None                   |
| CH16:   None                   |
| CH17:   None                   |
| CH18:   None                   |
|--------------------------------|
|[OK] Edit   [ESC] Exit          |
+--------------------------------+
```

While editing, the footer reads `[OK] Done   [UP/DN] Source`. Moving a pot or switch
assigns it directly.

### 8.2 Outputs

Source: `menu/screens/channels.rs` → `update_channel_reverse()`. Each row summarizes
`direction subtrim min/max`.

```
+--------------------------------+
|            OUTPUTS             |
|--------------------------------|
|>1:Roll           N +0 100/100 <|
| 2:Pitch          R +5 100/100  |
| 3:THC            N +0 100/100  |
| 4:Yaw            N +0 100/100  |
|. . . . . . . . . . . . . . . . |
| 5:SA             N +0 100/100  |
| 6:SB             N +0 100/100  |
| 7:VRA            N +0 100/100  |
| 8:VRB            N +0 100/100  |
| 9:SC             N +0 100/100  |
| 10:SD            N +0 100/100  |
| 11:None          N +0 100/100  |
| 12:None          N +0 100/100  |
| 13:None          N +0 100/100  |
| 14:None          N +0 100/100  |
| 15:None          N +0 100/100  |
| 16:None          N +0 100/100  |
| 17:None          N +0 100/100  |
| 18:None          N +0 100/100  |
|--------------------------------|
|[OK] Edit Ch   [ESC] Back       |
+--------------------------------+
```

### 8.3 Output Channel Edit

```
+--------------------------------+
|          OUTPUT CH2            |
|--------------------------------|
| Direction:          REVERSE    |
|>Subtrim:             [+5%]    <|
| Min Limit:           100%      |
| Max Limit:           100%      |
|--------------------------------|
|[OK] Save   [UP/DN] Adjust      |
+--------------------------------+
```

---

## 9. Radio Setup Submenus

### 9.1 Radio Setup

Source: `menu/screens/setup.rs` → `update_radio_setup()`. Each board defines its own row
list. The FS-i6X rows are shown here.

```
+--------------------------------+
|          RADIO SETUP           |
|--------------------------------|
|>Thr Trim:                IDLE <|
| Beeper:               ENABLED  |
| Beep Vol:                   5  |
| Tones:                   RICH  |
|. . . . . . . . . . . . . . . . |
| BL Timer:              30 SEC  |
| BL Level:                   8  |
| Contrast:                  20  |
| Bat Warn:                4.4V  |
| USB Mode:            JOYSTICK  |
| USB Passthru                >  |
| Hardware Ext                >  |
| Stick Mode:            MODE 2  |
| Gimbals:                  POT  |
| Units:                 METRIC  |
| Input Modes                 >  |
|--------------------------------|
|[OK] Toggle/Cycle   [ESC] Back  |
+--------------------------------+
```

Value options: `Thr Trim` (`OFF (Lock)` / `IDLE` / `LINEAR`), `Tones` (`SIMPLE` / `RICH`),
`BL Timer` (`15/30/60 SEC` / `ALWAYS ON`), `USB Mode` (`OFF` / `JOYSTICK` / `SERIAL` /
`COMPOSITE`), `Stick Mode` (`MODE 1` to `MODE 4`), `Gimbals` (`POT` / `HALL`), and `Units`
(`METRIC` / `IMPERIAL`). `USB Passthru` only appears with the `usb-passthrough` feature.

Rows that appear on other boards: `Voice Vol`, `Voice Intv`, `Voice Lang` (voice audio),
`Flash Multi >` (F4 + SD), `Rear L (SWE)` and `Rear R (SWF)` (rear buttons),
`Touch Scr` (i6S), and `Switch Beep`.

### 9.2 Hardware Ext (FS-i6X hardware mods)

```
+--------------------------------+
|          HARDWARE EXT          |
|--------------------------------|
|>PC13 Pwr:            HIGH (N) <|
| Ext Sw:                   OFF  |
| P7 Analog:                OFF  |
| PPM Out:                  OFF  |
|. . . . . . . . . . . . . . . . |
| Trainer In:               OFF  |
|--------------------------------|
|[OK] Toggle/Cycle   [ESC] Back  |
+--------------------------------+
```

When enabled, the values read `Ext Sw: PC12+PC15`, `P7 Analog: AD12-15`,
`PPM Out: PF10 (ON)`, and `Trainer In: PF9 (ON)` (or `DSMX SAT`).

### 9.3 Input Modes

Source: `menu/screens/setup.rs` → `update_input_setup()`. It sets the mode and direction
of each analog or aux input. An `R` suffix means reversed.

```
+--------------------------------+
|          INPUT MODES           |
|--------------------------------|
|>SA (PA4):             DEFAULT <|
| SB (PA5):             DEFAULT  |
| SC (PB0):               3-POS  |
| SD (PB1):             2-POS R  |
|. . . . . . . . . . . . . . . . |
| VRA (PA6):            DEFAULT  |
| VRB (PA7):            DEFAULT  |
| VRC (PC2):                POT  |
| VRD (PC3):                POT  |
| VRE (PC4):                OFF  |
| VRF (PC5):                OFF  |
| SE:                      NORM  |
| SF:                      NORM  |
|--------------------------------|
|[OK] Mode/Rev     [ESC] Back    |
+--------------------------------+
```

Modes are `DEFAULT`, `OFF`, `2-POS`, `3-POS`, `6-POS`, `POT`, `POT-D`, and `INST-TRIM`.
The `VRC` to `VRF` rows appear only when **P7 Analog** is enabled, and `SE:` / `SF:` only
when **Ext Sw** is enabled (both in Hardware Ext). Without the mods the list has 6 rows.
Editing has two steps: `[UP/DN] Mode  [OK] Dir`, then `[UP/DN] Rev   [OK] Save`.

### 9.4 USB Passthrough (`usb-passthrough` feature)

Source: `menu/screens/setup.rs` → `update_usb_passthrough()`. It bridges USB CDC to the RF
module UART so you can flash or configure the module.

```
+--------------------------------+
|        USB PASSTHROUGH         |
|--------------------------------|
|>Port:              INT UART   <|
|                                |
| Int ELRS / MPM Direct          |
|                                |
| RF paused while active         |
|--------------------------------|
|[OK] Start   [ESC] Back         |
+--------------------------------+
```

While the bridge runs:

```
+--------------------------------+
|        USB PASSTHROUGH         |
|--------------------------------|
| PORT:  INT UART                |
|                                |
| STAT:  ACTIVE                  |
|                                |
| LINE:  420000  8N1             |
|                                |
| TX: 12034    RX: 11872         |
|--------------------------------|
|[OK] Reboot  [ESC] Stop         |
+--------------------------------+
```

Status values are `IDLE`, `WAIT USB`, `ACTIVE`, and `BOOTING...`.

### 9.5 Flash Multi from SD (F4 radios, `sd-logging` feature)

Source: `menu/screens/setup.rs` → `update_multi_flash()`. The flow is pick file → confirm
→ progress → done or failed.

```
+--------------------------------+
|        FLASH MULTI (SD)        |
|--------------------------------|
|>mm-stm-serial-v1.3.4.bin      <|
| mm-stm-ppm-v1.3.4.bin          |
|                                |
|                                |
|--------------------------------|
|[OK] Select  [ESC] Back         |
+--------------------------------+
```

```
+--------------------------------+
|         CONFIRM FLASH          |
|--------------------------------|
| mm-stm-serial-v1.3.4.bin       |
|                                |
| SIZE:  118 KB                  |
|>Bay:                EXT BAY   <|
|                                |
|--------------------------------|
|[OK] Flash   [ESC] Back         |
+--------------------------------+
```

```
+--------------------------------+
|         FLASHING MULTI         |
|--------------------------------|
| BAY: EXT BAY                   |
|                                |
| PROG:  62 %                    |
|                                |
|[##################            ]|
|--------------------------------|
|DO NOT POWER OFF!               |
+--------------------------------+
```

```
+--------------------------------+      +--------------------------------+
|         FLASH COMPLETE         |      |          FLASH FAILED          |
|--------------------------------|      |--------------------------------|
|                                |      |                                |
| Multi-Module Updated!          |      | Verify mismatch                |
|                                |      |                                |
| CHIP: STM32 (256B)             |      | Check bay & .bin file          |
|                                |      |                                |
|--------------------------------|      |--------------------------------|
|[OK/ESC] Done                   |      |[OK/ESC] Back                   |
+--------------------------------+      +--------------------------------+
```

SD scan errors replace the list with two hint lines and `[OK] Retry   [ESC] Back`, for
example `No .bin in /FIRMWARE` / `Copy MPM .bin to SD`, or `SD card not ready` /
`Check SD & retry`.

---

## 10. Monitor, Diagnostics, and System Info

### 10.1 Channel Monitor (menu)

Source: `menu/screens/channels.rs` → `update_channel_monitor()`. It has three pages of 6
channels, each labeled with the channel's function.

```
+--------------------------------+
|         CHANNELS (1-6)         |
|--------------------------------|
|1:Roll     [##########    ] 1500|
|2:Pitch    [##########    ] 1500|
|3:THC      [#             ] 1000|
|4:Yaw      [##########    ] 1500|
|5:SA       [#             ] 1000|
|6:SB       [##########    ] 1500|
|--------------------------------|
|[UP/DN] Page  [ESC] Back        |
+--------------------------------+
```

Pages: `CHANNELS (1-6)` → `CHANNELS (7-12)` → `CHANNELS (13-18)`.

### 10.2 Diagnostics: Analog (1-6)

Source: `menu/screens/diag.rs` → `update_diag_anas()`. It shows raw 12-bit ADC values.
The stick labels follow the stick mode (this example is Mode 2).

```
+--------------------------------+
|          ANALOG (1-6)          |
|--------------------------------|
|RH:AIL     [#########    ]  2048|
|RV:ELE     [#########    ]  2051|
|LV:THR     [##           ]   402|
|LH:RUD     [#########    ]  2040|
|SW:SA      [             ]  0012|
|SW:SB      [#############]  4090|
|--------------------------------|
|[UP/DN/OK] Page  [ESC] Back     |
+--------------------------------+
```

### 10.3 Diagnostics: Analog (7-11)

```
+--------------------------------+
|         ANALOG (7-11)          |
|--------------------------------|
|POT:V1     [#######      ]  1980|
|POT:V2     [#########    ]  2300|
|SW:SC      [######       ]  2047|
|SW:SD      [             ]  0008|
|VBAT       [##########   ]  3110|
|                                |
|--------------------------------|
|[UP/DN/OK] Page  [ESC] Back     |
+--------------------------------+
```

### 10.4 Diagnostics: Ext Switches (SE/SF)

```
+--------------------------------+
|      EXT SWITCHES (SE/SF)      |
|--------------------------------|
|EXT SW: ENABLED (PC12/15)       |
|                                |
|SW:SE   [        ]  UP (HIGH)   |
|                                |
|SW:SF   [########]  DN (LOW)    |
|                                |
|Active-LOW mod to GND           |
|--------------------------------|
|[UP/DN/OK] Page  [ESC] Back     |
+--------------------------------+
```

Other boards title this page with their own switch set (SE to SH) and add an `FS1-6:`
row of function-switch boxes.

### 10.5 Diagnostics: Ext Analog (P7)

```
+--------------------------------+
|        EXT ANALOG (P7)         |
|--------------------------------|
|P7 ADC: DISABLED (OFF)          |
|VRC:AD12   [             ]   OFF|
|VRD:AD13   [             ]   OFF|
|VRE:AD14   [             ]   OFF|
|VRF:AD15   [             ]   OFF|
|--------------------------------|
|[UP/DN/OK] Page  [ESC] Back     |
+--------------------------------+
```

### 10.6 Diagnostics: Storage (EEPROM)

```
+--------------------------------+
|        STORAGE (EEPROM)        |
|--------------------------------|
|BUS: I2C2 (PB10/PB11 Fm+)       |
|                                |
|ADDR: 0x50 (FT24C128A 16KB)     |
|                                |
|STATUS: HEALTHY (OK)            |
|                                |
|--------------------------------|
|[UP/DN/OK] Page  [ESC] Back     |
+--------------------------------+
```

Failure states: `STATUS: READ ERR (FAIL)`, `STATUS: WRITE ERR (FAIL)`, and
`STATUS: NO EEPROM FOUND`.

### 10.7 Diagnostics: RF / UART Status

```
+--------------------------------+
|        RF / UART STATUS        |
|--------------------------------|
|TARGET: EXT    AUX              |
|BUS: AUX UART 1W HD             |
|FRAME: 420k     8N1  NRM        |
|RXB: 1834     TXE: 0000         |
|                                |
|--------------------------------|
|[UP/DN/OK] Page  [ESC] Back     |
+--------------------------------+
```

### 10.8 System Information

Source: `menu/screens/diag.rs` → `update_system_info()`. `OK` reboots into the DFU
bootloader (screen 1.2).

```
+--------------------------------+
|       SYSTEM INFORMATION       |
|--------------------------------|
| MCU:       STM32F072VB         |
| Firmware:  v1.0.0|ae036ba      |
| Flash: 128KB | SRAM: 16KB      |
| Storage:  I2C2 @ 0x50 (OK)     |
| Profiles: 20 Models (16KB)     |
| Feat: A2 CR LS                 |
|--------------------------------|
|[OK] DFU Mode  [ESC] Back       |
+--------------------------------+
```

`Feat:` lists the compiled-in features: `A2` AFHDS 2A, `CR` CRSF, `CC` CC2500, `MP` MPM,
`DS` DSM, `FP` DSM Forward Prog, `SR` Soaring, `LS` Logical Switches, `MS` MultiSwitch,
`VX` Voice, `SD` SD logging, `TC` Touch.
