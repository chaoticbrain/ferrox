# Ferrox User Guide

This manual explains controls, dashboard pages, menus, RF setup, and flashing for Ferrox on STM32F4 (RadioMaster, Jumper, FrSky, RadioLink) and STM32F0 (FlySky FS-i6X, FS-i6S, Turnigy i6S, Turnigy Evolution) transmitters.

For an ASCII screenshot of every screen mentioned here, see the [UI Walkthrough](UI_WALKTHROUGH.md).

---

## 1. Controls and Navigation

| Radio Family | Navigation Input | Open Menu | Confirm / Edit | Back / Cancel | Cycle Dashboard |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **STM32F4 Rotary** (TX12 MKII, T-Pro V2, Pocket, Boxer, Zorro, GX12, T12, QX7, X9D+, X9E, AT9S Pro) | Scroll wheel and push buttons (`MDL`, `SYS`, `RTN`) | Press `MDL` or `SYS`, or hold wheel | Press wheel or `ENT` | `RTN` or `EXIT` | Scroll wheel on dashboard |
| **FlySky FS-i6X** | 4-key keypad (`UP`, `DN`, `OK`, `CANCEL`) | Hold `OK` | Press `OK` | `CANCEL` | Press `UP` or `DOWN` on dashboard |
| **FlySky FS-i6S / Turnigy Evolution** | Capacitive touch and rear/front buttons (`PA9`, `PA10`) | Tap center or hold `OK` | Tap row or press `OK` | Swipe left or press `CANCEL` | Swipe up/down or tap screen edges |

### Power-On and Pre-Flight Interlock

Hold the power button until the Ferrox splash screen appears, then release. If the throttle is not at minimum or a switch (SA to SD) is out of its safe position, Ferrox sends only safe idle values and shows `SAFETY WARNING!` until you clear the control. Press `CANCEL` to skip the check. Center-throttle models ask you to center the stick instead, and helicopters require SA down (throttle hold).

See [Splash Screen](UI_WALKTHROUGH.md#11-splash-screen) and [Pre-flight Safety Warning](UI_WALKTHROUGH.md#13-pre-flight-safety-warning) in the UI Walkthrough.

---

## 2. Flight Dashboard Pages

Every page shares a status bar: model name, 4 RX signal bars, link status (`R:92%`, `L:98%`, `NO RX`, `BIND`, `PPM`, `U:SIM`), TX battery voltage (blinks when low), and a battery icon. See [Status Bar](UI_WALKTHROUGH.md#20-status-bar-all-dashboard-pages).

Cycle through the standard dashboard pages during flight:

1. **P1/5 (Sticks, Trims, Switches, Pots):** Horizontal gauges for aileron, elevator, and rudder with a trim tick, a throttle fill bar, and percentages. Below them are the switch positions and pot bars. The footer shows the flight timer, or the last trim value right after a trim press. GENERAL models show raw gimbal axes (`RH RV LV LH`). See [§2.1](UI_WALKTHROUGH.md#21-p15-sticks-trims-switches-pots).
2. **P2/5 (Channels `CH1..CH10`):** Two columns of bar graphs with the output in microseconds, after mixing, reversing, and safety overrides. See [§2.2](UI_WALKTHROUGH.md#22-p25-channel-monitor-ch-1-10).
3. **P3/5 (Channels `CH11..CH18`):** The same bar graphs for channels 11 through 18. See [§2.3](UI_WALKTHROUGH.md#23-p35-channel-monitor-ch-11-18).
4. **P4/5 (Flight View / Model Dashboard):** On STM32F4 (and STM32F0 builds with `advanced-telem`), defaults to the customizable large-font **Flight View** (`8x12` bold hero tiles for any two sensors/timers — default Timer 1 and RX Battery — plus compact trims, Arm/Safe badge, and live switch/pot strip). Switch between `FLIGHT` and classic `MODEL` view and pick `P4 Left` / `P4 Rght` sensors in `Model Setup -> Telemetry: [SETUP]`. Default STM32F0 builds show the compact classic **Model Dashboard**. The classic view shows the model name and type, receiver ID, throttle curve mode (`5/7/9-PT`, `LINEAR`/`SMOOTH`), and live RX voltage with RSSI (LQ on CRSF), or the protocol state (for example `AFHDS2A: DISCONNECTED`) without telemetry. See [§2.4](UI_WALKTHROUGH.md#24-p45-model-dashboard-and-flight-view).
5. **P5/5 (Telemetry):** Shows protocol-filtered signal, battery, GPS, vario, and individual **Timers 1–4** (`TIMER 1`..`TIMER 4`) across 4 tiles on all radios, expanding to `6-TILE` (2x3) and `8-TILE` (2x4) layouts plus **Session Min/Max** (`OK` / `ENT` short-press cycles `LIVE`, `MIN`, `MAX`) on STM32F4 and `advanced-telem` STM32F0 builds. Configure in `Model Setup -> Telemetry: [SETUP]` ([setup screen](UI_WALKTHROUGH.md#52-telemetry-dashboard-setup)). Stale live telemetry (> 2.5 s without packets) displays a `*` marker. See [§2.5](UI_WALKTHROUGH.md#25-p55-telemetry-sensors-afhds-2a--mpm--dsm), [§2.6](UI_WALKTHROUGH.md#26-p55-crsf-link-diagnostics-crsf--elrs), and [§2.7](UI_WALKTHROUGH.md#27-p55-custom-telemetry-tiles).
6. **Configurable Startup Page:** Choose which dashboard page (`P1 GIMBALS` through `P5 TELEM`) opens automatically at power-on in `Radio Setup -> Start Pg`.
7. **Optional Extra Pages:**
   - **Touch Trim Page (FS-i6S / Evolution):** Blind-tappable 3x2 grid for direct trim steps. Tap the status bar to return to P1. See [§2.8](UI_WALKTHROUGH.md#28-touch-trim-page-i6s--touch-radios-only).
   - **MultiSwitch Page (CRSF models with `multiswitch`):** Grid of 8 toggle or momentary buttons per enabled MultiSwitch slot. See [§2.9](UI_WALKTHROUGH.md#29-multiswitch-page-crsf--multiswitch-feature).
   - **F5J / F3K Page (models with `Soaring` enabled):** Competition HUD or 15-minute altitude graph (short-press `OK`/`ENT` to toggle). The graph view shows start height, max/min altitude, a phase and time badge (`RDY`, `MOT`, `ZOOM`, `GLD`), and the landing bonus and net score after landing. See [§2.10](UI_WALKTHROUGH.md#210-f5j--f3k-soaring-page-soaring-feature) and [§10](#10-soaring-and-f5j-tools).

Overlays appear on top of any page: timer reset progress, and the shutdown guard when the model is armed or the link is active. See [Timer Reset](UI_WALKTHROUGH.md#31-timer-reset-hold-progress-then-confirmation) and [Shutdown Guard](UI_WALKTHROUGH.md#32-shutdown-guard-and-shutdown-progress).

---

## 3. Digital Trims, Audio, Voice, and Variometer

- **Digital Trims:** Tone pitch shifts with trim offset, plays a center chirp at `0`, and sounds a low buzz at travel limits (`+/-25` steps). Trim changes auto-save after a 2-second idle delay when disarmed.
- **Throttle Trim (`Radio Setup -> Thr Trim`):** Choose `OFF` (locked), `IDLE` (adjusts low end only), or `LINEAR` (shifts full throttle travel).
- **Volume Controls (`Radio Setup`):** Set `Beep Vol` (10% to 100%), `Vario Vol` (`OFF` or 10% to 100%), and `Voice Vol` (STM32F4) independently, plus assign `Vol Pot` to any active potentiometer or slider for live master volume control across beeps, variometer tones, and voice prompts. Set `Voice Intv` to control how often periodic telemetry callouts repeat.
- **Voice Packs (STM32F4 with `voice-audio`):** Place standard EdgeTX voice files under `/SOUNDS/<lang>/` on the microSD card and pick the language in `Radio Setup`. Timer and telemetry readouts announce spoken units and labels (`minute0/1.wav`, `second0/1.wav`, `meter0/1.wav`, `foot0/1.wav`, `volt0/1.wav`, `percent0/1.wav`, `db0/1.wav`, `timovr1..3.wav`) with decimal voltage support (`0167..0176.wav`).
- **Variometer (`Model Setup -> Vario: [SETUP]`):** Uses telemetry vertical speed or altitude delta. Configure climb/sink deadbands, sink mode (`MUTE`, `PULSE`, `DRONE`), switch trigger, and motor-run mute. See [Vario Setup](UI_WALKTHROUGH.md#53-vario-setup).

---

## 4. Menu Reference

Hold `OK` (or press `MDL` / `SYS`) on the dashboard to open `SETTINGS MENU`. Items are listed in on-screen order. Indented entries are submenus. See [Settings Menu](UI_WALKTHROUGH.md#41-settings-menu-main-menu) for the menu screenshot and the [Screen Map](UI_WALKTHROUGH.md#screen-map) for the full tree.

| Menu | Main Functions | Screenshot |
| :--- | :--- | :--- |
| **Model Select** | Switch among 20 CRC16-protected model slots (`SCHEMA_VERSION = 3`). `[*]` marks the active model. | [§4.2](UI_WALKTHROUGH.md#42-model-select) |
| **Model Setup** | Set the model name, model type, and arm switch. Copy the model to another slot or reset it to defaults. Open the submenus below, plus the SD log trigger (`sd-logging`) and soaring options (`soaring`). | [§4.3](UI_WALKTHROUGH.md#43-model-setup) |
| &nbsp;&nbsp;↳ Timers | Configure timers 1 to 4: target time (or count up), latch/level mode, start/stop/reset sources, and beeps. | [§5.1](UI_WALKTHROUGH.md#51-timer-setup) |
| &nbsp;&nbsp;↳ Protocol | Open **Protocol Setup** (see the row below). | [§6.1](UI_WALKTHROUGH.md#61-afhds-2a-fs-i6x-internal) |
| &nbsp;&nbsp;↳ Telemetry | Pick the P5 tile layout and sensors, the P4 Flight View sensors (where available), the telemetry reset switch, and RSSI/LQ low and critical thresholds. | [§5.2](UI_WALKTHROUGH.md#52-telemetry-dashboard-setup) |
| &nbsp;&nbsp;↳ Vario | Configure the variometer switch, deadbands, sink mode, and motor mute. | [§5.3](UI_WALKTHROUGH.md#53-vario-setup) |
| &nbsp;&nbsp;↳ SD Backup | (STM32F4 with `sd-logging`) Export or import models (`.FXM`) and radio settings (`.FXR`) on the microSD card. See [Model and Radio Backup](#model-and-radio-backup--transfer-fxm--fxr). | [§5.6](UI_WALKTHROUGH.md#56-sd-model-backup-sd-logging-feature) |
| &nbsp;&nbsp;↳ Soaring | Set F5J/F3K mode, motor channel, working time, motor on/off throttle thresholds, minimum climb, landing detection (altitude and hold time), and audio cues. | [§5.4](UI_WALKTHROUGH.md#54-soaring--f5j-setup-soaring-feature) |
| &nbsp;&nbsp;↳ Logic Sw | Configure 8 logical switches (`L1..L8`) with comparators, `AND`/`OR`/`XOR`, `STKY`, `EDGE`, delay/duration timers, and an AND gate. | [§5.5](UI_WALKTHROUGH.md#55-logical-switches) |
| **Protocol Setup** | Per-protocol settings. **AFHDS 2A**: bind, 1-way/2-way link, power, servo rate, RX output, range test. **CRSF / ELRS**: internal or external module, baud, duplex, arm mode, and the native configurator (`[Configure Module]`). **CC2500** (16 protocols) / **MPM 4-in-1** (85 protocols): mode, sub-protocol, bind, RX number, frequency tune, failsafe, and optional DSM Forward Prog, FrSky ACCESS RX Options, FrSky Gyro Suite, and HoTT RX Menu. **Spektrum DSM**: DSMX/DSM2 mode, 125k native or MPM bus, bind, range test, Forward Prog, and `[VTX Setup]` on the MPM bus. **FrSky ISRM (PXX2)**: ACCESS or ACCST mode, registration and bind, RX number, range check, and ISRM / RX tools (region, RX slots, ACCESS RX settings and pin mapping). Every protocol also has the per-model **Failsafe** submenu (`Hold` / `Custom` / `No Pulses` / `Receiver`, with per-channel `850..2150 us` and stick latch where supported over the air, or direct RX/FC shortcuts on CRSF/DSM). | [§6](UI_WALKTHROUGH.md#61-afhds-2a-fs-i6x-internal), [DSM VTX](UI_WALKTHROUGH.md#68-dsm-vtx-dsm-vtx-feature), [ISRM](UI_WALKTHROUGH.md#69-frsky-isrm-pxx2-rf-pxx2-feature), [Failsafe](UI_WALKTHROUGH.md#611-failsafe-setup), [RX tools](UI_WALKTHROUGH.md#612-receiver-config-tools-rx-config-features) |
| **Dual Rate/Expo** | Configure High and Low rates (`10..100%`), expo (`-100..+100%`), and the D/R switch per axis (Roll, Pitch, Yaw). | [§7.1](UI_WALKTHROUGH.md#71-inputs--dual-rate-and-expo) |
| **Throttle Curve** | Edit 5-, 7-, or 9-point linear or Catmull-Rom spline curves (`ThC`, source ID `58`) with a live curve graph. | [§7.2](UI_WALKTHROUGH.md#72-throttle-curve) |
| **Mixer** | Pick a predefined template (`DELTA/ELEVON`, `V-TAIL`, `FLAPERON`, `DIFF THRUST`, `TANK`, `M-TAIL`, `CROW/BFLY`), edit global variables `GV1..GV5`, and configure up to 32 freeform mix lines (`ADD`, `MULT`, `REPL`). | [§7.3](UI_WALKTHROUGH.md#73-mixer), [§7.4](UI_WALKTHROUGH.md#74-edit-mix-line), [§7.5](UI_WALKTHROUGH.md#75-global-variables) |
| **MultiSwitch** | (`multiswitch` feature) Assign CRSF addresses to 4 slots and set each slot's 8 button labels and toggle/momentary type. | [§7.6](UI_WALKTHROUGH.md#76-multiswitch-setup-multiswitch-feature) |
| **Channels** | Map channels `CH1..CH18` to sticks, `ThC`, pots, sliders, 6-pos arrays, physical switches, logical switches (`L1..L8`), or `None`. | [§8.1](UI_WALKTHROUGH.md#81-channels-source-assignment) |
| **Outputs** | Set per-channel direction, subtrim, and min/max endpoints. Safety-after-reverse keeps disarmed throttle safe even when CH3 is reversed. | [§8.2](UI_WALKTHROUGH.md#82-outputs), [§8.3](UI_WALKTHROUGH.md#83-output-channel-edit) |
| **Radio Setup** | Set throttle trim mode, beeper and tones, backlight and contrast, battery warning voltage, beep/vario volume and `Vol Pot`, USB mode, stick mode (1 to 4), gimbal type, `METRIC` / `IMPERIAL` units, and the dashboard `Start Pg` (`P1..P5`). Voice settings appear on STM32F4 with `voice-audio`. Submenus: **USB Passthru** (`usb-passthrough`), **USB Storage** (STM32F4 with `usb-msc`, see [§9.6](UI_WALKTHROUGH.md#96-usb-storage-stm32f4-usb-msc-feature)), **Flash Multi** (STM32F4 with SD), **Hardware Ext** (FS-i6X mods: ext switches, P7 analog, PPM out, trainer in), and **Input Modes** (board-aware switch/pot/6-button modes and `NORM`/`REV`). | [§9.1](UI_WALKTHROUGH.md#91-radio-setup) |
| **Channel Monitor** | Three pages of live output bars for `CH1..CH18`, labeled with each channel's function. | [§10.1](UI_WALKTHROUGH.md#101-channel-monitor-menu) |
| **Calibration** | Run the 2-step center and endpoint calibration wizard for gimbals and pots. | [§1.4](UI_WALKTHROUGH.md#14-calibration-wizard-step-1-center) |
| **Diagnostics** | Page through raw ADC values (`ANALOG (1-6)` and `ANALOG (7-11)`), extra switches, extended analog inputs, EEPROM storage health, and **RF / UART** routing (target, bus, baud/framing, `RXB`/`TXE` counters). | [§10.2-10.7](UI_WALKTHROUGH.md#102-diagnostics-analog-1-6) |
| **System Info** | View MCU name, firmware version and git hash, flash/SRAM size, storage health, model profile count, and enabled feature tags. Press `OK` to reboot into DFU. | [§10.8](UI_WALKTHROUGH.md#108-system-information) |

---

## 5. Gimbal and Potentiometer Calibration

1. Open `Settings Menu -> Calibration` (or hold `OK` at power-on on FlySky radios).
2. **Step 1 (Center):** Center all gimbals and center-detent pots. Set the throttle stick to 50%. Press `OK`.
3. **Step 2 (Endpoints):** Move both sticks in full circles touching all corners. Sweep every active pot and slider from stop to stop. Confirm all 4 sticks show `OK`, then press `OK` to save.
4. Press `CANCEL` / `RTN` at any time to exit without saving.

See [Calibration Wizard](UI_WALKTHROUGH.md#14-calibration-wizard-step-1-center) for screenshots of each step.

---

## 6. RF Protocols and Module Bay Routing

### Supported Protocols
- **CRSF / ExpressLRS:** Runs from `115.2k` up to `2.25M` (STM32F0), `3.75M` (STM32F4 external 1-wire S.Port), and `5.25M` (STM32F4 internal / external 2-wire) 8N1. Open `Protocol Setup -> Configure Module` to edit ELRS/Crossfire settings without Lua scripts. Exposes `LQ`, `1RSS`, `2RSS`, `SNR`, `TX PWR`, `PKT RATE`, `TRSS`, `TQLY`, `TSNR`, and auto-zeroed GPS altitude (`GAlt`).
- **CC2500 (`rf-cc2500`):** 16 native TI CC2500 protocols over `100k 8E2` with RX Num, Freq Tune, Failsafe, and Range Check.
- **MPM 4-in-1 (`rf-mpm`):** 85 protocols aligned with DIY-Multiprotocol-TX-Module v1.3.4+, including extended IDs (`>= 64`), FrSky S.Port (`RSSI`, `TRSS`, `TQLY`), HoTT, and DSM telemetry. Supports **DSM Forward Programming** directly over MPM in `DSMX`/`DSM2` mode, plus optional native receiver configuration tools (`rx-config` umbrella or individually toggleable Cargo features):
  - **`[ACCESS RX Opts]` (`rx-cfg-access`):** Over-the-air telemetry/F.Port/S.Bus24/power options and CH1..CH8 pin mapping on `FrSkyA` receivers via MPM `LuaPipe` (`0x12`).
  - **`[FrSky Gyro Suite]` (`rx-cfg-frsky-gyro`):** Auto-detecting S.Port (`0x30`/`0x31`/`0x32`, `0x0C30`) stabilizer setup and 6-axis accelerometer calibration wizard for `S6R`/`S8R` and `SRx`/`Archer Plus` receivers on `FrSkyX`, `FrSkyX2`, and `FrSkyA`.
  - **`[HoTT RX Menu]` (`rx-cfg-hott`):** Graupner HoTT `8x21` text-mode receiver and sensor (`RX`, `Vario`, `GPS`, `Cust`, `ESC`, `GAM`, `EAM`) programming over MPM `0x0E`.
- **Spektrum DSM (`rf-dsm`, `dsm-fwd-prog`):** Supports native `125k 8N1` serial modules and `100k 8E2` MPM buses with on-radio Forward Programming.
  - **`[VTX Setup]` (`dsm-vtx`, STM32F4):** Sets a video transmitter's band, channel, power and mode (Race or Pit), then **Send**. It's the same menu as the Spektrum radios and the `DSM VTX` EdgeTX Lua script. It works with Spektrum's own VTXs (for example the SPMVT1000) and with IRC Tramp, SmartAudio or MCP VTXs on a Betaflight flight controller that has a Spektrum receiver. The row shows in `Protocol Setup` for **Spektrum DSM on the MPM bus** and for **MPM `DSMX`/`DSM2`**. A native 125k module can't carry VTX commands, so the row is hidden there. The MULTI-Module puts the settings in 4 frames, 264 ms apart. When the receiver sends VTX telemetry, the screen shows the VTX's own settings and starts the menu from them. **Needs a MULTI-Module firmware built with DSM and `DSM_VTX`**: older firmware ignores the command.
- **FlySky AFHDS 2A (`rf-afhds2a`):** Native internal A7105 driver on STM32F0 radios with 18-channel i-BUS output, 2-way telemetry (`FS-iA6B`, `FS-iA10B`), 1-way mode (`FS-A3`), configurable failsafe, and range test.

### STM32F4 Internal and External UART Routing
Ferrox configures UART peripherals automatically for both **8-pin Nano** (Pocket, Zorro, GX12, T-Pro V2) and **5-pin JR** (TX12 MKII, Boxer, QX7, T12, X9D+, X9E, AT9S Pro) bays:
- **Internal RF:** `USART1` (`PB6`/`PB7`) on most STM32F4 boards; `USART3` (`PB10`/`PB11`, `PC6` power) on Jumper T-Pro V2 and Jumper T12 / T12 Pro.
- **External CRSF Half-Duplex (S.Port / Pin 5):** `USART2` (`PD5`/`PD6` + `PD4` direction pin).
- **External CRSF Full-Duplex:** `USART6` (`PC6`/`PC7`).
- **External MPM / CC2500 / DSM:** Split TX (`USART6` `PC6` or `TIM8_CH1N` `PA7` inverted soft-serial on T-Pro V2 / T12) + `USART2` RX (`PD6`).

Check live route state, baud rate, and byte counters in `Diagnostics -> RF / UART`.

---

## 7. Flashing, Backup, and Recovery

> [!NOTE]
> `SCHEMA_VERSION = 3` automatically migrates `SCHEMA_VERSION = 2` (`rc12` to `rc14`) radio and model slots on first boot. Upgrading from `rc11` or earlier resets models to factory defaults.

### Option A: Ferrox Web Flasher (Recommended)
1. Open [ferroxrc.com/flasher](https://ferroxrc.com/flasher) in Chrome, Edge, or Opera.
2. Put the transmitter into DFU mode and connect the top USB data port.
3. Back up stock flash if desired, select your radio (enable the Experimental toggle for experimental targets), and click **Flash**.

### Option B: EdgeTX SD Bootloader (STM32F4)
1. Download or build `ferrox-<board>-sd.bin`:
   ```bash
   ./tools/build-sd-bin.sh tx12
   ```
2. Copy the file to `/FIRMWARE/` on the microSD card alongside your stock EdgeTX `.bin`.
3. Hold both horizontal trims inward and press Power.
4. Select **Write Firmware** and pick `ferrox-<board>-sd.bin`.

### Option C: Direct USB DFU (`dfu-util`)
1. Enter DFU mode and connect USB.
2. Back up stock flash first:
   ```bash
   # STM32F4 (512 KB; use 1048576 for 1 MB GX12)
   dfu-util -a 0 -s 0x08000000:524288 -U stock_backup.bin

   # FlySky STM32F0 (128 KB)
   dfu-util -a 0 -s 0x08000000:131072 -U stock_backup.bin
   ```
3. Flash Ferrox:
   ```bash
   dfu-util -a 0 -s 0x08000000:leave -D ferrox-<board>.bin
   ```

### Model and Radio Backup & Transfer (`.FXM` / `.FXR`)
Ferrox exports models (`FXM3`, 768 B) and radio settings (`FXR3`, 168 B) in a portable, CRC-16/CCITT-FALSE validated format so models transfer cleanly between any Ferrox transmitters (e.g., FS-i6X, FS-i6S, RadioMaster Pocket, TX12, Boxer, Zorro, QX7, GX12). Target RF protocols and out-of-range settings are automatically adapted on import, and imports are locked out while armed.

- **Via microSD (STM32F4 with `sd-logging`):** Open `Model Setup -> SD Backup`:
  - `Export Model -> SD`: Saves the active model to `/MODELS/M01.FXM`..`M20.FXM`.
  - `Import Model <- SD`: Picks any `.FXM` file in `/MODELS/` and imports it into the active slot.
  - `Export Radio -> SD` / `Import Radio <- SD`: Saves or restores `/MODELS/RADIO.FXR` while preserving local stick/pot calibration and USB mode.
- **Via USB Serial CLI (All STM32F0 & STM32F4 targets):** Set `Radio Setup -> USB Mode` to `SERIAL` or `COMPOSITE`, connect at `115200 8N1`, and run:
  - `models` — list all 20 model slots (`M01..M20`).
  - `model export <1-20>` / `model import <1-20>` — stream or paste `BEGIN FXM3 ... D <hex> ... END`.
  - `radio export` / `radio import [raw]` — export or restore radio settings (preserves local stick/pot calibration unless `raw` is specified).

---

## 8. USB Modes and Module Flashing

Configure USB in `Radio Setup -> USB Mode`:
- **`OFF`:** Disables USB enumeration for charge-only use.
- **`JOYSTICK`:** 100 Hz USB HID gamepad (8 axes, 16 buttons). Places the RF module into silent standby (`0 mW`) while connected.
- **`SERIAL`:** CDC-ACM virtual COM port exposing interactive CLI commands (`help`, `status`, `channels`, `storage`, `telem`, `stream`, `models`, `model export|import`, `radio export|import`, `dfu`, `reboot`).
- **`COMPOSITE`:** Simultaneous HID gamepad and CDC-ACM serial port.

- **USB Mass Storage (`Radio Setup -> USB Storage`, STM32F4 with `usb-msc`):** Mounts the microSD card as a standard driverless USB drive so you can copy `/MODELS/*.FXM`, `/MODELS/RADIO.FXR`, `/SOUNDS/`, and `/FIRMWARE/` files directly (or open them in web tools like `edgetx-workbench.org`) without removing the SD card. RF, audio, and SD logging pause while mounted, and the pre-partition raw EEPROM gap is write-protected. Press `ESC`/`RTN` to unmount and restore your previous USB mode. When you plug in a USB cable, a `USB CONNECTED` popup lets you pick the mode for that connection. See [USB Storage](UI_WALKTHROUGH.md#96-usb-storage-stm32f4-usb-msc-feature) and [USB Connected Popup](UI_WALKTHROUGH.md#97-usb-connected-popup-stm32f4-usb-msc-feature).

To flash an internal or external RF module without reinstalling EdgeTX:
- Use **USB Serial Passthrough** (`Radio Setup -> USB Passthru`, enabled by `usb-passthrough`) to bridge the PC (`Flash-Multi`, ELRS Configurator) to the internal or external module UART.
- On STM32F4 radios with a microSD card, you can also flash a Multi-Module directly from `/FIRMWARE/*.bin` via `Radio Setup -> Flash Multi`.

See [USB Passthrough](UI_WALKTHROUGH.md#94-usb-passthrough-usb-passthrough-feature) and [Flash Multi from SD](UI_WALKTHROUGH.md#95-flash-multi-from-sd-f4-radios-sd-logging-feature).

---

## 9. Safety Interlocks and Watchdog Recovery

- **Startup Check:** Blocks RF output if throttle is raised or a safety switch is active at boot.
- **Alarms:** Configurable low-battery voltage, inactivity timeout, and fast-response (500 ms debounce) RSSI/LQ and telemetry-lost alarms.
- **Hardware Watchdog (`IWDG`):** If the MCU resets mid-flight, Ferrox detects the watchdog flag, skips the splash screen and pre-flight check, sounds an alert chirp, and restores RF output in milliseconds.

---

## 10. Soaring and F5J Tools

Enable F5J or F3K tools in `Model Setup -> Soaring` ([setup screen](UI_WALKTHROUGH.md#54-soaring--f5j-setup-soaring-feature), [dashboard page](UI_WALKTHROUGH.md#210-f5j--f3k-soaring-page-soaring-feature)):
- **Dedicated F5J Flight Display:** Large `12x20` working-time countdown (`MM:SS`, inverted overtime indicator), live 30 s motor burn timer, 10 s post-motor FAI zoom countdown, frozen start height, flight elapsed timer, and live altitude/vario. Short-press `OK`/`ENT` on the F5J page to toggle between the **Competition HUD** and the **15-Minute Altitude Graph**.
- **Automatic Touchdown Landing-Bonus Prompt:** On confirmed touchdown, Ferrox automatically switches to the F5J page and displays a landing-bonus selector (`0..50` pts in 5-pt steps via `UP`/`DOWN`, `OK` to save) with live FAI net score calculation. Hold `CANCEL`/`RTN` for 1.0 s to reset to `RDY` for the next round.
- **Lifecycle Phases:** `Ready` -> `Motor Run` (30 s auto-cutoff) -> `Zoom` (10 s max-altitude window) -> `Glide` (working time adjustable from 1 to 99 minutes) -> `Landed`.
- **Scoring:** Applies FAI launch height penalty (`0.5 pts/m` up to `200 m`, `3.0 pts/m` above `200 m`), invalidates score on motor restart, and plots the altitude profile on the F5J dashboard page.
