//! Spektrum VTX control over a MULTI-Module DSM link.
//!
//! Spektrum radios set a video transmitter's band, channel, power and pit mode
//! by replacing the last two channel slots of a lower DSM frame with two
//! `0xExxx` words (Betaflight `io/spektrum_vtx_control.h` layout). This is the
//! same menu the `DSM VTX.lua` script gives EdgeTX:
//!
//! - word A low byte: `band << 5 | channel`
//! - word B low byte: `pit << 4 | region << 3 | power`
//!
//! The radio hands the module the two words once, as a 7-byte trailer on the
//! 27-byte MULTI serial frame: `0x70 'V' 0xE0 A 0xE0 B 0x00` (34 bytes total,
//! in one burst). The module then puts them in 4 frames, 264 ms apart. This
//! needs a MULTI firmware built with `DSM_VTX`; older firmware ignores it.
//!
//! The VTX reports its own settings back as Spektrum telemetry device `0x0D`.

/// Spektrum telemetry device ID of a VTX.
pub const TELEM_ID_VTX: u8 = 0x0D;

/// First byte of the MULTI DSM trailer (Lua buffer command).
const TRAILER_CMD: u8 = 0x70;
/// Second byte of the trailer: `'V'` selects VTX words (vs. Forward Programming).
const TRAILER_VTX: u8 = b'V';
/// Top byte of each VTX word. The module only takes words with `0xE` in the
/// top nibble, so a trailer can never move a servo.
const WORD_HI: u8 = 0xE0;

/// How long a VTX telemetry report stays "current" for the status line.
pub const STATUS_FRESH_MS: u32 = 5_000;

pub const BAND_COUNT: u8 = 5;
pub const CHANNEL_COUNT: u8 = 8;

/// Band names in wire order (`0..5`).
pub const BAND_NAMES: [&str; BAND_COUNT as usize] = ["Fatshark", "Race", "E", "B", "A"];
/// One-letter band names for narrow rows.
pub const BAND_SHORT: [&str; BAND_COUNT as usize] = ["F", "R", "E", "B", "A"];

/// Channel frequencies in MHz, `[band][channel]`.
pub const FREQS_MHZ: [[u16; CHANNEL_COUNT as usize]; BAND_COUNT as usize] = [
    [5740, 5760, 5780, 5800, 5820, 5840, 5860, 5880],
    [5658, 5695, 5732, 5769, 5806, 5843, 5880, 5917],
    [5705, 5685, 5665, 5645, 5885, 5905, 5925, 5945],
    [5733, 5752, 5771, 5790, 5809, 5828, 5847, 5866],
    [5865, 5845, 5825, 5805, 5785, 5765, 5745, 5725],
];

/// The power choices a Spektrum radio offers, as `(wire value, label)`.
/// Wire 1 (1-14 mW) and 7 (manual) are not offered, same as the radio.
pub const POWER_CHOICES: [(u8, &str); 6] = [
    (2, "1-25 mW"),
    (3, "26-99 mW"),
    (4, "100-299 mW"),
    (5, "300-600 mW"),
    (6, "601+ mW"),
    (0, "Inhibit"),
];

/// Label for any power wire value a VTX may report (`0..=7`).
pub const fn power_name(wire: u8) -> &'static str {
    match wire {
        0 => "Off",
        1 => "1-14 mW",
        2 => "1-25 mW",
        3 => "26-99 mW",
        4 => "100-299 mW",
        5 => "300-600 mW",
        6 => "601+ mW",
        7 => "Manual",
        _ => "?",
    }
}

/// The settings the menu sends. Fields are indexes into the tables above.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct VtxSettings {
    /// Band, `0..BAND_COUNT`.
    pub band: u8,
    /// Channel, `0..CHANNEL_COUNT`.
    pub channel: u8,
    /// Index into [`POWER_CHOICES`].
    pub power_idx: u8,
    /// Pit mode (low power, for the pits) instead of race mode.
    pub pit: bool,
}

impl VtxSettings {
    /// Race band, channel 1, lowest power, race mode: the radio's defaults.
    pub const fn new() -> Self {
        Self {
            band: 1,
            channel: 0,
            power_idx: 0,
            pit: false,
        }
    }

    pub const fn freq_mhz(&self) -> u16 {
        FREQS_MHZ[(self.band % BAND_COUNT) as usize][(self.channel % CHANNEL_COUNT) as usize]
    }

    pub const fn power_wire(&self) -> u8 {
        POWER_CHOICES[(self.power_idx as usize) % POWER_CHOICES.len()].0
    }

    pub const fn power_label(&self) -> &'static str {
        POWER_CHOICES[(self.power_idx as usize) % POWER_CHOICES.len()].1
    }

    /// The two VTX words as 4 big-endian bytes (`0xE0, A, 0xE0, B`). Region is US (0).
    pub const fn encode_words(&self) -> [u8; 4] {
        let a = ((self.band % BAND_COUNT) << 5) | (self.channel % CHANNEL_COUNT);
        let b = ((self.pit as u8) << 4) | self.power_wire();
        [WORD_HI, a, WORD_HI, b]
    }

    /// The 7-byte MULTI serial trailer that carries the words to the module.
    pub const fn trailer(&self) -> [u8; 7] {
        let w = self.encode_words();
        [TRAILER_CMD, TRAILER_VTX, w[0], w[1], w[2], w[3], 0]
    }

    /// Start from what the VTX reports, when it is something the menu can show.
    pub fn from_status(s: &VtxStatus) -> Option<Self> {
        if s.band >= BAND_COUNT || s.channel >= CHANNEL_COUNT {
            return None;
        }
        let power_idx = POWER_CHOICES
            .iter()
            .position(|&(w, _)| w == s.power)
            .unwrap_or(0) as u8;
        Some(Self {
            band: s.band,
            channel: s.channel,
            power_idx,
            pit: s.pit,
        })
    }
}

impl Default for VtxSettings {
    fn default() -> Self {
        Self::new()
    }
}

/// The settings a VTX reports in its telemetry (device `0x0D`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct VtxStatus {
    pub band: u8,
    pub channel: u8,
    pub pit: bool,
    /// Power wire value (see [`power_name`]).
    pub power: u8,
    /// Output power in mW when the VTX reports it, else `0`.
    pub power_mw: u16,
    pub region: u8,
}

impl VtxStatus {
    /// Frequency in MHz, if band and channel are in the table.
    pub fn freq_mhz(&self) -> Option<u16> {
        FREQS_MHZ
            .get(self.band as usize)
            .and_then(|b| b.get(self.channel as usize))
            .copied()
    }
}

/// Decode a 16-byte Spektrum telemetry frame from a VTX:
/// `[0] 0x0D, [1] sID, [2] band, [3] channel, [4] pit, [5] power, [6..8] mW (BE), [8] region`.
pub fn decode_status(frame: &[u8; 16]) -> Option<VtxStatus> {
    if frame[0] != TELEM_ID_VTX {
        return None;
    }
    let mw = u16::from_be_bytes([frame[6], frame[7]]);
    Some(VtxStatus {
        band: frame[2],
        channel: frame[3],
        pit: frame[4] == 1,
        power: frame[5],
        power_mw: if mw == 0xFFFF { 0 } else { mw },
        region: frame[8],
    })
}

// ----------------------------------------------------------------------------
// Link state: one pending SEND, the last VTX report, and the menu's values.
// ----------------------------------------------------------------------------

struct VtxState {
    pending: Option<[u8; 7]>,
    last_sent_ms: u32,
    status: Option<VtxStatus>,
    status_ms: u32,
    settings: VtxSettings,
    /// The menu values came from the VTX (or the user), so later reports don't overwrite them.
    settings_seeded: bool,
}

static mut STATE: VtxState = VtxState {
    pending: None,
    last_sent_ms: 0,
    status: None,
    status_ms: 0,
    settings: VtxSettings::new(),
    settings_seeded: false,
};

fn state() -> &'static mut VtxState {
    // SAFETY: single-threaded main loop; the RF link and the UI run in it.
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// Queue the settings for the next DSM frame. Replaces a SEND not yet on air.
pub fn request_send(settings: &VtxSettings) {
    state().pending = Some(settings.trailer());
}

/// `true` while a SEND is waiting for the next frame.
pub fn is_pending() -> bool {
    state().pending.is_some()
}

/// Take the pending trailer for the frame about to go out.
pub fn take_pending(now_ms: u32) -> Option<[u8; 7]> {
    let s = state();
    let t = s.pending.take();
    if t.is_some() {
        s.last_sent_ms = now_ms.max(1);
    }
    t
}

/// When the last SEND went on air (`0` = never).
pub fn last_sent_ms() -> u32 {
    state().last_sent_ms
}

/// Feed a Spektrum telemetry frame. Returns `true` if it was a VTX report.
pub fn on_telemetry(frame: &[u8; 16], now_ms: u32) -> bool {
    let Some(status) = decode_status(frame) else {
        return false;
    };
    let s = state();
    if !s.settings_seeded {
        if let Some(seed) = VtxSettings::from_status(&status) {
            s.settings = seed;
            s.settings_seeded = true;
        }
    }
    s.status = Some(status);
    s.status_ms = now_ms;
    true
}

/// The VTX's last report, if it came within [`STATUS_FRESH_MS`].
pub fn status(now_ms: u32) -> Option<VtxStatus> {
    let s = state();
    match s.status {
        Some(st) if now_ms.wrapping_sub(s.status_ms) < STATUS_FRESH_MS => Some(st),
        _ => None,
    }
}

/// The menu's current values.
pub fn settings() -> VtxSettings {
    state().settings
}

/// Store the menu's values (after an edit).
pub fn set_settings(settings: VtxSettings) {
    let s = state();
    s.settings = settings;
    s.settings_seeded = true;
}

/// Forget everything: the DSM link went down or the model changed.
pub fn reset() {
    *state() = VtxState {
        pending: None,
        last_sent_ms: 0,
        status: None,
        status_ms: 0,
        settings: VtxSettings::new(),
        settings_seeded: false,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vtx_words_match_lua_script() {
        // Race band (1), channel 4 (3), 100-299 mW (wire 4), pit
        let s = VtxSettings {
            band: 1,
            channel: 3,
            power_idx: 2,
            pit: true,
        };
        assert_eq!(s.encode_words(), [0xE0, 0x23, 0xE0, 0x14]);
        assert_eq!(s.trailer(), [0x70, b'V', 0xE0, 0x23, 0xE0, 0x14, 0x00]);
        assert_eq!(s.freq_mhz(), 5769);

        // A band, channel 8, Inhibit (wire 0), race
        let s = VtxSettings {
            band: 4,
            channel: 7,
            power_idx: 5,
            pit: false,
        };
        assert_eq!(s.encode_words(), [0xE0, 0x87, 0xE0, 0x00]);
        assert_eq!(s.power_label(), "Inhibit");
    }

    #[test]
    fn test_vtx_words_always_carry_vtx_marker() {
        // Every possible menu value must keep 0xE in the top nibble of both words,
        // or the module would treat them as channel data.
        for band in 0..BAND_COUNT {
            for channel in 0..CHANNEL_COUNT {
                for power_idx in 0..POWER_CHOICES.len() as u8 {
                    for pit in [false, true] {
                        let w = VtxSettings { band, channel, power_idx, pit }.encode_words();
                        assert_eq!(w[0] & 0xF0, 0xE0);
                        assert_eq!(w[2] & 0xF0, 0xE0);
                    }
                }
            }
        }
    }

    #[test]
    fn test_decode_vtx_status_and_seed_menu() {
        reset();
        let mut frame = [0u8; 16];
        frame[0] = TELEM_ID_VTX;
        frame[2] = 3; // B band
        frame[3] = 5; // channel 6
        frame[4] = 1; // pit
        frame[5] = 5; // 300-600 mW
        frame[6] = 0x01;
        frame[7] = 0x90; // 400 mW
        assert!(on_telemetry(&frame, 1000));

        let st = status(1000).unwrap();
        assert_eq!(st.band, 3);
        assert_eq!(st.channel, 5);
        assert!(st.pit);
        assert_eq!(st.power_mw, 400);
        assert_eq!(st.freq_mhz(), Some(5828));

        // The menu starts from the VTX's own settings
        let s = settings();
        assert_eq!((s.band, s.channel, s.power_wire(), s.pit), (3, 5, 5, true));

        // A later report doesn't overwrite what the menu shows
        frame[2] = 0;
        on_telemetry(&frame, 2000);
        assert_eq!(settings().band, 3);

        // Stale after 5 s
        assert!(status(2000 + STATUS_FRESH_MS).is_none());

        // Other sensors are not VTX reports
        frame[0] = 0x7F;
        assert!(!on_telemetry(&frame, 3000));
        reset();
    }

    #[test]
    fn test_pending_send_is_taken_once() {
        reset();
        assert!(take_pending(10).is_none());
        request_send(&VtxSettings::new());
        assert!(is_pending());
        assert_eq!(take_pending(10), Some(VtxSettings::new().trailer()));
        assert!(take_pending(20).is_none());
        assert_eq!(last_sent_ms(), 10);
        reset();
    }
}
