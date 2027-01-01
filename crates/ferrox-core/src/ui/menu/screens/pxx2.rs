//! FrSky Internal ISRM / ACCESS `PXX2` Tools & Receiver Settings screen (`MenuState::Pxx2Setup`).
//!
//! Covers Phase 1 (ACCESS Register & Bind with live candidate selection) and
//! Phase 2 (Module HW/SW/Region FCC/EU/LBT readout, TX antenna setting, RX settings
//! read/edit/write, and RX slot reset) on 128×64 and 212×64 monochrome displays.

use crate::buzzer::Buzzer;
use crate::display::St7567;
use crate::rf::pxx2::{
    self, BindStep, Pxx2RxSettings, RegisterStep, PXX2_CH_ENABLE_SBUS_PIN,
    PXX2_CH_ENABLE_SPORT_PIN, PXX2_CH_MAP_FBUS, PXX2_CH_MAP_SBUS_IN, PXX2_CH_MAP_SBUS_OUT,
    PXX2_CH_MAP_SPORT, PXX2_MAX_OUTPUTS, PXX2_RX_SETTINGS_FLAG1_FASTPWM,
    PXX2_RX_SETTINGS_FLAG1_FPORT, PXX2_RX_SETTINGS_FLAG1_FPORT2, PXX2_RX_SETTINGS_FLAG1_SBUS24,
    PXX2_RX_SETTINGS_FLAG1_TELEMETRY_25MW, PXX2_RX_SETTINGS_FLAG1_TELEMETRY_DISABLED,
};
use crate::storage::RadioStorage;
use crate::ui::format::ascii_as_str;
use crate::ui::menu::{MenuController, MenuState, NavKeys};
use crate::ui::widgets;

fn write_u8_dec(v: u8, out: &mut [u8]) -> usize {
    if v >= 100 {
        out[0] = b'0' + (v / 100);
        out[1] = b'0' + ((v / 10) % 10);
        out[2] = b'0' + (v % 10);
        3
    } else if v >= 10 {
        out[0] = b'0' + (v / 10);
        out[1] = b'0' + (v % 10);
        2
    } else {
        out[0] = b'0' + v;
        1
    }
}

const PAGE_HOME: usize = 0;
const PAGE_REGISTER: usize = 1;
const PAGE_BIND: usize = 2;
const PAGE_RX_SETTINGS: usize = 3;

static mut RX_SLOT_SEL: u8 = 0;
static mut EDIT_RX_SETTINGS: Pxx2RxSettings = Pxx2RxSettings::empty();
static mut RX_SETTINGS_LOADED: bool = false;

fn format_version(ver: pxx2::Pxx2Version, buf: &mut [u8; 10]) -> &str {
    let mut pos = 0usize;
    buf[pos] = b'v';
    pos += 1;
    pos += write_u8_dec(ver.major, &mut buf[pos..]);
    buf[pos] = b'.';
    pos += 1;
    pos += write_u8_dec(ver.minor, &mut buf[pos..]);
    buf[pos] = b'.';
    pos += 1;
    pos += write_u8_dec(ver.revision, &mut buf[pos..]);
    ascii_as_str(&buf[..pos])
}

fn clean_rx_name<'a>(raw: &[u8; 8], out: &'a mut [u8; 8]) -> &'a str {
    let mut len = 0usize;
    for &b in raw {
        if b == 0 {
            break;
        }
        out[len] = if (0x20..=0x7E).contains(&b) { b } else { b'?' };
        len += 1;
    }
    while len > 0 && out[len - 1] == b' ' {
        len -= 1;
    }
    if len == 0 {
        return "---";
    }
    ascii_as_str(&out[..len])
}

fn slot_label(slot: u8) -> &'static str {
    match slot {
        1 => "RX2",
        2 => "RX3",
        _ => "RX1",
    }
}

/// Reset PXX2 tools screen state when entering from Protocol Setup.
pub fn reset_entry_state() {
    unsafe {
        RX_SETTINGS_LOADED = false;
    }
    pxx2::request_hw_info();
}

#[inline(never)]
pub fn update(
    ctrl: &mut MenuController,
    lcd: &mut St7567,
    keys: &NavKeys,
    storage: &mut RadioStorage,
    buzzer: &mut Buzzer,
) {
    let snap = pxx2::snapshot();
    let rx_slot = unsafe { RX_SLOT_SEL };

    match ctrl.page_idx {
        PAGE_HOME => update_home(ctrl, lcd, keys, storage, buzzer, &snap, rx_slot),
        PAGE_REGISTER => update_register(ctrl, lcd, keys, storage, buzzer, &snap),
        PAGE_BIND => update_bind(ctrl, lcd, keys, buzzer, &snap, rx_slot),
        PAGE_RX_SETTINGS => update_rx_settings(ctrl, lcd, keys, buzzer, &snap, rx_slot),
        _ => {
            ctrl.page_idx = PAGE_HOME;
        }
    }
}

fn update_home(
    ctrl: &mut MenuController,
    lcd: &mut St7567,
    keys: &NavKeys,
    _storage: &RadioStorage,
    buzzer: &mut Buzzer,
    snap: &pxx2::Pxx2UiSnapshot,
    rx_slot: u8,
) {
    const ITEM_COUNT: usize = 8;
    if ctrl.selected_item >= ITEM_COUNT {
        ctrl.selected_item = ITEM_COUNT - 1;
    }

    if keys.cancel {
        pxx2::cancel_mode();
        ctrl.state = MenuState::RxSetup;
        ctrl.selected_item = ctrl.sub_idx;
        ctrl.scroll_offset = ctrl.sub_idx.saturating_sub(3);
        ctrl.page_idx = 0;
        buzzer.click();
        return;
    }

    widgets::navigate_4slot_list(
        &mut ctrl.selected_item,
        &mut ctrl.scroll_offset,
        ITEM_COUNT,
        keys.up,
        keys.down,
        buzzer,
    );

    if keys.ok {
        buzzer.click();
        match ctrl.selected_item {
            0 | 1 => {
                pxx2::request_hw_info();
            }
            2 => unsafe {
                RX_SLOT_SEL = (RX_SLOT_SEL + 1) % 3;
            },
            3 => {
                ctrl.page_idx = PAGE_REGISTER;
                ctrl.selected_item = 0;
                ctrl.scroll_offset = 0;
                pxx2::start_register(pxx2::radio_tx_id());
                return;
            }
            4 => {
                ctrl.page_idx = PAGE_BIND;
                ctrl.selected_item = 0;
                ctrl.scroll_offset = 0;
                pxx2::start_access_bind(pxx2::radio_tx_id(), rx_slot);
                return;
            }
            5 => {
                ctrl.page_idx = PAGE_RX_SETTINGS;
                ctrl.selected_item = 0;
                ctrl.scroll_offset = 0;
                unsafe {
                    RX_SETTINGS_LOADED = false;
                }
                pxx2::request_rx_settings(rx_slot);
                return;
            }
            6 => {
                if !snap.tx_settings.valid {
                    pxx2::request_tx_settings();
                } else {
                    pxx2::write_tx_settings(
                        !snap.tx_settings.external_antenna,
                        snap.tx_settings.tx_power,
                    );
                }
            }
            7 => {
                pxx2::reset_rx_slot(rx_slot);
            }
            _ => {}
        }
    }

    widgets::draw_header(lcd, "ISRM / RX TOOLS");

    for slot in 0..4 {
        let idx = ctrl.scroll_offset + slot;
        if idx >= ITEM_COUNT {
            break;
        }
        let is_sel = idx == ctrl.selected_item;
        match idx {
            0 => {
                if snap.hw_info.valid {
                    let mut vbuf = [0u8; 10];
                    let vstr = format_version(snap.hw_info.sw_ver, &mut vbuf);
                    let mut out = [b' '; 18];
                    let mname = snap.hw_info.module_name().as_bytes();
                    let mlen = mname.len().min(9);
                    out[..mlen].copy_from_slice(&mname[..mlen]);
                    out[mlen] = b' ';
                    let vlen = vstr.len().min(18 - (mlen + 1));
                    out[mlen + 1..mlen + 1 + vlen].copy_from_slice(&vstr.as_bytes()[..vlen]);
                    let val = ascii_as_str(&out[..mlen + 1 + vlen]);
                    widgets::draw_list_row_right(lcd, slot, is_sel, "Mod:", Some(val));
                } else {
                    widgets::draw_list_row_right(lcd, slot, is_sel, "Mod:", Some("POLLING..."));
                }
            }
            1 => {
                let reg = if snap.hw_info.valid {
                    snap.hw_info.variant.short_name()
                } else {
                    "WAIT..."
                };
                widgets::draw_list_row_right(lcd, slot, is_sel, "Region:", Some(reg));
            }
            2 => {
                widgets::draw_list_row_right(lcd, slot, is_sel, "RX Slot:", Some(slot_label(rx_slot)));
            }
            3 => {
                widgets::draw_list_row_right(lcd, slot, is_sel, "[Register RX]", Some(">"));
            }
            4 => {
                widgets::draw_list_row_right(lcd, slot, is_sel, "[Bind ACCESS]", Some(">"));
            }
            5 => {
                widgets::draw_list_row_right(lcd, slot, is_sel, "[RX Settings]", Some(">"));
            }
            6 => {
                let ant = if !snap.tx_settings.valid {
                    "READ"
                } else if snap.tx_settings.external_antenna {
                    "EXT"
                } else {
                    "INT"
                };
                widgets::draw_list_row_right(lcd, slot, is_sel, "TX Ant:", Some(ant));
            }
            7 => {
                widgets::draw_list_row_right(lcd, slot, is_sel, "[Reset RX Slot]", None);
            }
            _ => {}
        }
    }

    widgets::draw_footer(lcd, "[OK] Select  [ESC] Back");
}

fn update_register(
    ctrl: &mut MenuController,
    lcd: &mut St7567,
    keys: &NavKeys,
    storage: &RadioStorage,
    buzzer: &mut Buzzer,
    snap: &pxx2::Pxx2UiSnapshot,
) {
    if keys.cancel {
        pxx2::cancel_mode();
        ctrl.page_idx = PAGE_HOME;
        ctrl.selected_item = 3;
        ctrl.scroll_offset = 0;
        buzzer.click();
        return;
    }

    if keys.ok {
        match snap.reg_step {
            RegisterStep::RxFound => {
                pxx2::confirm_register();
                buzzer.click();
            }
            RegisterStep::Ok => {
                ctrl.page_idx = PAGE_HOME;
                ctrl.selected_item = 3;
                ctrl.scroll_offset = 0;
                buzzer.click();
                return;
            }
            _ => {}
        }
    }

    widgets::draw_header(lcd, "ACCESS REGISTER");
    let reg_id = pxx2::format_reg_id(pxx2::radio_tx_id());
    let _ = storage;
    lcd.draw_str_4x6(4, 15, "REG ID:", false);
    lcd.draw_str_4x6(40, 15, ascii_as_str(&reg_id), false);

    match snap.reg_step {
        RegisterStep::WaitingRx | RegisterStep::Idle => {
            lcd.draw_str_4x6(4, 27, "HOLD RX BUTTON & POWER ON", false);
            lcd.draw_str_4x6(4, 38, "WAITING FOR RECEIVER...", false);
            widgets::draw_footer(lcd, "[ESC] Cancel");
        }
        RegisterStep::RxFound => {
            let mut nbuf = [0u8; 8];
            let name = clean_rx_name(&snap.reg_rx_name, &mut nbuf);
            lcd.draw_str_4x6(4, 27, "FOUND RX:", false);
            lcd.draw_str_6x10(50, 25, name, false);
            lcd.draw_str_4x6(4, 40, "PRESS [OK] TO REGISTER", false);
            widgets::draw_footer(lcd, "[OK] Register  [ESC] Back");
        }
        RegisterStep::Confirming => {
            lcd.draw_str_4x6(4, 29, "REGISTERING RECEIVER...", false);
            widgets::draw_footer(lcd, "[ESC] Cancel");
        }
        RegisterStep::Ok => {
            let mut nbuf = [0u8; 8];
            let name = clean_rx_name(&snap.reg_rx_name, &mut nbuf);
            lcd.draw_str_6x10(4, 25, "REGISTER OK!", false);
            lcd.draw_str_4x6(4, 40, name, false);
            widgets::draw_footer(lcd, "[OK/ESC] Done");
        }
    }
}

fn update_bind(
    ctrl: &mut MenuController,
    lcd: &mut St7567,
    keys: &NavKeys,
    buzzer: &mut Buzzer,
    snap: &pxx2::Pxx2UiSnapshot,
    rx_slot: u8,
) {
    if keys.cancel {
        pxx2::cancel_mode();
        ctrl.page_idx = PAGE_HOME;
        ctrl.selected_item = 4;
        ctrl.scroll_offset = 1;
        buzzer.click();
        return;
    }

    let cand_cnt = snap.bind_candidate_count as usize;
    if cand_cnt > 0 && ctrl.selected_item >= cand_cnt {
        ctrl.selected_item = cand_cnt - 1;
    }
    if snap.bind_step == BindStep::Scanning && cand_cnt > 1 {
        widgets::navigate_4slot_list(
            &mut ctrl.selected_item,
            &mut ctrl.scroll_offset,
            cand_cnt,
            keys.up,
            keys.down,
            buzzer,
        );
    }

    if keys.ok {
        match snap.bind_step {
            BindStep::Scanning if cand_cnt > 0 => {
                pxx2::select_access_bind_candidate(ctrl.selected_item as u8);
                buzzer.click();
            }
            BindStep::Ok => {
                ctrl.page_idx = PAGE_HOME;
                ctrl.selected_item = 4;
                ctrl.scroll_offset = 1;
                buzzer.click();
                return;
            }
            _ => {}
        }
    }

    widgets::draw_header(lcd, "ACCESS BIND");

    match snap.bind_step {
        BindStep::Scanning | BindStep::Idle => {
            if cand_cnt == 0 {
                lcd.draw_str_4x6(4, 15, "TARGET SLOT:", false);
                lcd.draw_str_4x6(64, 15, slot_label(rx_slot), false);
                lcd.draw_str_4x6(4, 28, "POWER ON REGISTERED RX", false);
                lcd.draw_str_4x6(4, 39, "SCANNING CANDIDATES...", false);
                widgets::draw_footer(lcd, "[ESC] Cancel");
            } else {
                for (slot, cand) in snap
                    .bind_candidates
                    .iter()
                    .enumerate()
                    .take(cand_cnt.min(3))
                {
                    let mut nbuf = [0u8; 8];
                    let name = clean_rx_name(cand, &mut nbuf);
                    widgets::draw_list_row_right(
                        lcd,
                        slot,
                        slot == ctrl.selected_item,
                        name,
                        Some(slot_label(rx_slot)),
                    );
                }
                widgets::draw_footer(lcd, "[OK] Bind RX  [ESC] Back");
            }
        }
        BindStep::Binding | BindStep::WaitAck => {
            lcd.draw_str_4x6(4, 28, "BINDING RECEIVER...", false);
            widgets::draw_footer(lcd, "[ESC] Cancel");
        }
        BindStep::Ok => {
            lcd.draw_str_6x10(4, 25, "BIND OK!", false);
            lcd.draw_str_4x6(4, 40, slot_label(rx_slot), false);
            widgets::draw_footer(lcd, "[OK/ESC] Done");
        }
    }
}

fn format_pin_label(pin: usize, buf: &mut [u8; 8]) -> &str {
    buf[0..4].copy_from_slice(b"Pin ");
    let n = write_u8_dec((pin + 1) as u8, &mut buf[4..]);
    buf[4 + n] = b':';
    ascii_as_str(&buf[..5 + n])
}

fn format_pin_mapping(
    pin: usize,
    mapping: u8,
    sbus24: bool,
    editing: bool,
    buf: &mut [u8; 12],
) -> &str {
    let ch_max: u8 = if sbus24 { 23 } else { 15 };
    let mut inner = [0u8; 10];
    let inner_str: &str = if mapping <= ch_max {
        inner[0..2].copy_from_slice(b"CH");
        let n = write_u8_dec(mapping + 1, &mut inner[2..]);
        ascii_as_str(&inner[..2 + n])
    } else if mapping == PXX2_CH_MAP_SPORT
        || (mapping == ch_max + 1 && pin as u8 == PXX2_CH_ENABLE_SPORT_PIN)
    {
        "S.Port"
    } else if mapping == PXX2_CH_MAP_SBUS_OUT
        || (mapping == ch_max + 1 && pin as u8 == PXX2_CH_ENABLE_SBUS_PIN)
    {
        "SBUS Out"
    } else if mapping == PXX2_CH_MAP_FBUS {
        "FBUS"
    } else if mapping == PXX2_CH_MAP_SBUS_IN {
        "SBUS In"
    } else {
        inner[0..2].copy_from_slice(b"CH");
        let n = write_u8_dec(mapping.min(23) + 1, &mut inner[2..]);
        ascii_as_str(&inner[..2 + n])
    };

    if editing {
        let b = inner_str.as_bytes();
        let len = b.len().min(10);
        buf[0] = b'[';
        buf[1..1 + len].copy_from_slice(&b[..len]);
        buf[1 + len] = b']';
        ascii_as_str(&buf[..2 + len])
    } else {
        let b = inner_str.as_bytes();
        let len = b.len().min(12);
        buf[..len].copy_from_slice(&b[..len]);
        ascii_as_str(&buf[..len])
    }
}

fn step_pin_mapping(pin: usize, cur: u8, sbus24: bool, forward: bool) -> u8 {
    let ch_max: u8 = if sbus24 { 23 } else { 15 };
    let mut seq = [0u8; 28];
    let mut len = 0usize;
    for ch in 0..=ch_max {
        seq[len] = ch;
        len += 1;
    }
    seq[len] = PXX2_CH_MAP_SPORT;
    len += 1;
    seq[len] = PXX2_CH_MAP_SBUS_OUT;
    len += 1;
    seq[len] = PXX2_CH_MAP_FBUS;
    len += 1;
    if pin == 0 {
        seq[len] = PXX2_CH_MAP_SBUS_IN;
        len += 1;
    }

    // Normalize legacy Pin 5/6 enable-port value (`ch_max + 1`) into S.Port/SBUS slot
    let norm = if cur == ch_max + 1 && pin as u8 == PXX2_CH_ENABLE_SPORT_PIN {
        PXX2_CH_MAP_SPORT
    } else if cur == ch_max + 1 && pin as u8 == PXX2_CH_ENABLE_SBUS_PIN {
        PXX2_CH_MAP_SBUS_OUT
    } else {
        cur
    };

    let idx = seq[..len].iter().position(|&v| v == norm).unwrap_or(0);
    let next = if forward {
        (idx + 1) % len
    } else if idx == 0 {
        len - 1
    } else {
        idx - 1
    };
    seq[next]
}

fn update_rx_settings(
    ctrl: &mut MenuController,
    lcd: &mut St7567,
    keys: &NavKeys,
    buzzer: &mut Buzzer,
    snap: &pxx2::Pxx2UiSnapshot,
    rx_slot: u8,
) {
    if keys.cancel {
        if ctrl.editing {
            ctrl.editing = false;
            buzzer.click();
            return;
        }
        pxx2::cancel_mode();
        ctrl.page_idx = PAGE_HOME;
        ctrl.selected_item = 5;
        ctrl.scroll_offset = 2;
        buzzer.click();
        return;
    }

    if snap.rx_settings.valid && unsafe { !RX_SETTINGS_LOADED } {
        unsafe {
            EDIT_RX_SETTINGS = snap.rx_settings;
            RX_SETTINGS_LOADED = true;
        }
    }

    widgets::draw_header(lcd, "ACCESS RX SETTINGS");

    if unsafe { !RX_SETTINGS_LOADED } {
        lcd.draw_str_4x6(4, 20, "SLOT:", false);
        lcd.draw_str_4x6(30, 20, slot_label(rx_slot), false);
        lcd.draw_str_4x6(4, 33, "READING RX SETTINGS...", false);
        widgets::draw_footer(lcd, "[ESC] Cancel");
        return;
    }

    const FLAGS_COUNT: usize = 6;
    let out_cnt = (unsafe { EDIT_RX_SETTINGS.outputs_count } as usize).min(PXX2_MAX_OUTPUTS);
    let write_idx = FLAGS_COUNT + out_cnt;
    let item_count = write_idx + 1;

    if ctrl.selected_item >= item_count {
        ctrl.selected_item = item_count - 1;
    }

    if ctrl.editing {
        if ctrl.selected_item >= FLAGS_COUNT && ctrl.selected_item < write_idx {
            let pin = ctrl.selected_item - FLAGS_COUNT;
            let sbus24 = unsafe { EDIT_RX_SETTINGS.sbus24() };
            if keys.up {
                unsafe {
                    EDIT_RX_SETTINGS.outputs_mapping[pin] =
                        step_pin_mapping(pin, EDIT_RX_SETTINGS.outputs_mapping[pin], sbus24, true);
                }
                buzzer.play_tone(2200, 30);
            } else if keys.down {
                unsafe {
                    EDIT_RX_SETTINGS.outputs_mapping[pin] =
                        step_pin_mapping(pin, EDIT_RX_SETTINGS.outputs_mapping[pin], sbus24, false);
                }
                buzzer.play_tone(2200, 30);
            }
        }
        if keys.ok {
            ctrl.editing = false;
            buzzer.click();
        }
    } else {
        widgets::navigate_4slot_list(
            &mut ctrl.selected_item,
            &mut ctrl.scroll_offset,
            item_count,
            keys.up,
            keys.down,
            buzzer,
        );

        if keys.ok {
            buzzer.click();
            unsafe {
                match ctrl.selected_item {
                    0 => EDIT_RX_SETTINGS.flags ^= PXX2_RX_SETTINGS_FLAG1_TELEMETRY_DISABLED,
                    1 => EDIT_RX_SETTINGS.flags ^= PXX2_RX_SETTINGS_FLAG1_FASTPWM,
                    2 => EDIT_RX_SETTINGS.flags ^= PXX2_RX_SETTINGS_FLAG1_FPORT,
                    3 => EDIT_RX_SETTINGS.flags ^= PXX2_RX_SETTINGS_FLAG1_FPORT2,
                    4 => EDIT_RX_SETTINGS.flags ^= PXX2_RX_SETTINGS_FLAG1_TELEMETRY_25MW,
                    5 => EDIT_RX_SETTINGS.flags ^= PXX2_RX_SETTINGS_FLAG1_SBUS24,
                    idx if idx >= FLAGS_COUNT && idx < write_idx => {
                        ctrl.editing = true;
                    }
                    idx if idx == write_idx => {
                        pxx2::write_rx_settings(EDIT_RX_SETTINGS);
                        ctrl.page_idx = PAGE_HOME;
                        ctrl.selected_item = 5;
                        ctrl.scroll_offset = 2;
                        return;
                    }
                    _ => {}
                }
            }
        }
    }

    let cfg = unsafe { EDIT_RX_SETTINGS };
    for slot in 0..4 {
        let idx = ctrl.scroll_offset + slot;
        if idx >= item_count {
            break;
        }
        let is_sel = idx == ctrl.selected_item;
        match idx {
            0 => widgets::draw_list_row_right(
                lcd,
                slot,
                is_sel,
                "Telemetry:",
                Some(if cfg.telemetry_disabled() { "OFF" } else { "ON" }),
            ),
            1 => widgets::draw_list_row_right(
                lcd,
                slot,
                is_sel,
                "PWM Rate:",
                Some(if cfg.fast_pwm() { "7ms" } else { "20ms" }),
            ),
            2 => widgets::draw_list_row_right(
                lcd,
                slot,
                is_sel,
                "F.Port:",
                Some(if cfg.fport() { "ON" } else { "OFF" }),
            ),
            3 => widgets::draw_list_row_right(
                lcd,
                slot,
                is_sel,
                "F.Port2:",
                Some(if cfg.fport2() { "ON" } else { "OFF" }),
            ),
            4 => widgets::draw_list_row_right(
                lcd,
                slot,
                is_sel,
                "25mW Tlm:",
                Some(if cfg.telemetry_25mw() { "ON" } else { "OFF" }),
            ),
            5 => widgets::draw_list_row_right(
                lcd,
                slot,
                is_sel,
                "SBUS-24:",
                Some(if cfg.sbus24() { "ON" } else { "OFF" }),
            ),
            i if i >= FLAGS_COUNT && i < write_idx => {
                let pin = i - FLAGS_COUNT;
                let mut lbuf = [0u8; 8];
                let mut vbuf = [0u8; 12];
                let lbl = format_pin_label(pin, &mut lbuf);
                let val = format_pin_mapping(
                    pin,
                    cfg.outputs_mapping[pin],
                    cfg.sbus24(),
                    ctrl.editing && is_sel,
                    &mut vbuf,
                );
                widgets::draw_list_row_right(lcd, slot, is_sel, lbl, Some(val));
            }
            i if i == write_idx => {
                widgets::draw_list_row_right(lcd, slot, is_sel, "[Write RX Settings]", None);
            }
            _ => {}
        }
    }

    if ctrl.editing {
        widgets::draw_footer(lcd, "[UP/DN] Map   [OK] Done");
    } else {
        widgets::draw_footer(lcd, "[OK] Edit/Save [ESC] Back");
    }
}
