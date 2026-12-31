//! Spektrum VTX menu (band, channel, power, mode, then Send) for a MULTI-Module DSM link.
//! The same menu as the `DSM VTX.lua` script and Spektrum radios. Gated by `dsm-vtx`.

use crate::buzzer::Buzzer;
use crate::display::St7567;
use crate::dsm::vtx::{self, VtxSettings, BAND_COUNT, BAND_NAMES, BAND_SHORT, CHANNEL_COUNT, POWER_CHOICES};
use crate::menu::widgets;
use crate::menu::{MenuController, MenuState, NavKeys};

const ROW_BAND: usize = 0;
const ROW_CHANNEL: usize = 1;
const ROW_POWER: usize = 2;
const ROW_MODE: usize = 3;
const ROW_SEND: usize = 4;
const ROW_COUNT: usize = 5;

/// A SEND not on air after this long means the DSM link isn't running.
const SEND_TIMEOUT_MS: u32 = 1_000;
/// How long "Sent" stays on the status line.
const SENT_SHOW_MS: u32 = 3_000;

/// RX Setup row to come back to.
static mut RETURN_ITEM: usize = 0;
/// When the user pressed Send (`0` = no SEND in flight).
static mut SEND_REQ_MS: u32 = 0;

/// Open the VTX menu from RX Setup, remembering the row to return to.
pub fn open(ctrl: &mut MenuController, buzzer: &mut Buzzer) {
    unsafe {
        RETURN_ITEM = ctrl.selected_item;
        SEND_REQ_MS = 0;
    }
    ctrl.state = MenuState::DsmVtx;
    ctrl.return_state = MenuState::RxSetup;
    ctrl.selected_item = 0;
    ctrl.scroll_offset = 0;
    ctrl.editing = false;
    ctrl.waiting_release = true;
    buzzer.click();
}

const fn wrap(v: u8, n: u8, up: bool) -> u8 {
    if up {
        (v + 1) % n
    } else {
        (v + n - 1) % n
    }
}

#[inline(never)]
pub fn update(ctrl: &mut MenuController, lcd: &mut St7567, keys: &NavKeys, buzzer: &mut Buzzer) {
    let now = crate::time::millis();
    let mut s = vtx::settings();

    if ctrl.editing {
        if keys.up || keys.down {
            let up = keys.up;
            match ctrl.selected_item {
                ROW_BAND => s.band = wrap(s.band, BAND_COUNT, up),
                ROW_CHANNEL => s.channel = wrap(s.channel, CHANNEL_COUNT, up),
                ROW_POWER => s.power_idx = wrap(s.power_idx, POWER_CHOICES.len() as u8, up),
                ROW_MODE => s.pit = !s.pit,
                _ => {}
            }
            vtx::set_settings(s);
            buzzer.play_tone(2200, 20);
        } else if keys.ok || keys.cancel {
            ctrl.editing = false;
            buzzer.click();
        }
    } else if keys.cancel {
        ctrl.state = MenuState::RxSetup;
        ctrl.selected_item = unsafe { RETURN_ITEM };
        ctrl.scroll_offset = ctrl.selected_item.saturating_sub(3);
        ctrl.waiting_release = true;
        buzzer.click();
        return;
    } else {
        widgets::navigate_3slot_list(
            &mut ctrl.selected_item,
            &mut ctrl.scroll_offset,
            ROW_COUNT,
            keys.up,
            keys.down,
            buzzer,
        );
        if keys.ok {
            if ctrl.selected_item == ROW_SEND {
                vtx::request_send(&s);
                unsafe { SEND_REQ_MS = now.max(1) };
            } else {
                ctrl.editing = true;
            }
            buzzer.click();
        }
    }

    widgets::draw_header(lcd, "DSM VTX");

    let mut val_buf = [0u8; 16];
    for slot in 0..3 {
        let idx = ctrl.scroll_offset + slot;
        if idx >= ROW_COUNT {
            break;
        }
        let is_sel = idx == ctrl.selected_item;
        let (label, value) = match idx {
            ROW_BAND => ("Band:", Some(BAND_NAMES[s.band as usize])),
            ROW_CHANNEL => ("Channel:", Some(channel_text(&s, &mut val_buf))),
            ROW_POWER => ("Power:", Some(s.power_label())),
            ROW_MODE => ("Mode:", Some(if s.pit { "Pit" } else { "Race" })),
            _ => ("[Send to VTX]", None),
        };
        let mut edit_buf = [0u8; 18];
        let value = match value {
            Some(v) if ctrl.editing && is_sel => Some(bracket(v, &mut edit_buf)),
            v => v,
        };
        widgets::draw_list_row_right(lcd, slot, is_sel, label, value);
    }

    let mut status_buf = [0u8; 32];
    lcd.draw_str_4x6(4, 45, status_text(now, &mut status_buf), false);

    widgets::draw_footer(
        lcd,
        if ctrl.editing {
            "[OK] Done   [UP/DN] Change"
        } else if ctrl.selected_item == ROW_SEND {
            "[OK] Send        [ESC] Back"
        } else {
            "[OK] Edit        [ESC] Back"
        },
    );
}

/// `"4 5769MHz"`
fn channel_text<'a>(s: &VtxSettings, buf: &'a mut [u8; 16]) -> &'a str {
    let mut w = Writer::new(buf);
    w.num(s.channel as u32 + 1);
    w.str(" ");
    w.num(s.freq_mhz() as u32);
    w.str("MHz");
    w.finish()
}

fn bracket<'a>(v: &str, buf: &'a mut [u8; 18]) -> &'a str {
    let mut w = Writer::new(buf);
    w.str("[");
    w.str(v);
    w.str("]");
    w.finish()
}

/// The line under the menu: a SEND in flight, else what the VTX reports.
fn status_text<'a>(now: u32, buf: &'a mut [u8; 32]) -> &'a str {
    let req = unsafe { SEND_REQ_MS };
    if req != 0 {
        if vtx::is_pending() {
            if now.wrapping_sub(req) < SEND_TIMEOUT_MS {
                return "Sending...";
            }
            return "Not sent: is DSM RF on?";
        }
        let sent = vtx::last_sent_ms();
        if sent != 0 && now.wrapping_sub(sent) < SENT_SHOW_MS {
            return "Sent (4x, 264 ms apart)";
        }
    }
    match vtx::status(now) {
        Some(st) => {
            // "VTX R4 5769 100-299 mW Pit"
            let mut w = Writer::new(buf);
            w.str("VTX ");
            w.str(BAND_SHORT.get(st.band as usize).copied().unwrap_or("?"));
            w.num(st.channel as u32 + 1);
            if let Some(f) = st.freq_mhz() {
                w.str(" ");
                w.num(f as u32);
            }
            w.str(" ");
            w.str(vtx::power_name(st.power));
            w.str(if st.pit { " Pit" } else { " Race" });
            w.finish()
        }
        None => "VTX: no telemetry",
    }
}

/// Tiny truncating ASCII writer into a fixed buffer.
struct Writer<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl<'a> Writer<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, len: 0 }
    }

    fn str(&mut self, s: &str) {
        for &b in s.as_bytes() {
            if self.len < self.buf.len() {
                self.buf[self.len] = b;
                self.len += 1;
            }
        }
    }

    fn num(&mut self, mut n: u32) {
        let mut digits = [0u8; 10];
        let mut i = digits.len();
        loop {
            i -= 1;
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        for &d in &digits[i..] {
            if self.len < self.buf.len() {
                self.buf[self.len] = d;
                self.len += 1;
            }
        }
    }

    fn finish(self) -> &'a str {
        crate::menu::format::ascii_as_str(&self.buf[..self.len])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vtx_screen_texts() {
        let s = VtxSettings { band: 1, channel: 3, power_idx: 2, pit: true };
        let mut buf = [0u8; 16];
        assert_eq!(channel_text(&s, &mut buf), "4 5769MHz");
        let mut b2 = [0u8; 18];
        assert_eq!(bracket("Fatshark", &mut b2), "[Fatshark]");
        assert_eq!(wrap(0, 5, false), 4);
        assert_eq!(wrap(4, 5, true), 0);
    }
}
