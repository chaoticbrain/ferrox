//! Jumper T-Lite (STM32F205) board specification.

use super::qx7_family::{impl_qx7_board_profile, Qx7FamilyProfile};
use super::*;
use crate::storage::AdcInputMode;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TLiteSpec;

impl Qx7FamilyProfile for TLiteSpec {
    const MODEL_NAME: &'static str = "JUMPER-TLITE";
    const FIRMWARE_ID: &'static str = "ferrox-jumper-tlite";
    const USB_PRODUCT_JOYSTICK: &'static str = "TLite Joystick";
    const USB_SERIAL_JOYSTICK: &'static str = "TLITE-SIM";
    const USB_PRODUCT_SERIAL: &'static str = "TLite Serial";
    const USB_SERIAL_SERIAL: &'static str = "TLITE-VCP";
    const USB_PRODUCT_COMPOSITE: &'static str = "TLite Radio";
    const USB_SERIAL_COMPOSITE: &'static str = "TLITE-COMP";

    const CLI_PROMPT: &'static [u8] = b"tlite> ";
    const CLI_PAUSE_PROMPT: &'static [u8] = b"\r\n[Stream paused]\r\ntlite> ";
    const STATUS_BANNER: &'static [u8] = concat!(
        "Jumper T-Lite Ferrox Firmware ",
        env!("FIRMWARE_VERSION"),
        " (",
        env!("GIT_HASH"),
        ")\r\n"
    )
    .as_bytes();

    const HAS_S2_POT: bool = false;
    const HAS_ROTARY_ENCODER: bool = false;
    const DEFAULT_SA_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SB_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SC_MODE: AdcInputMode = AdcInputMode::TwoPos;
    const DEFAULT_SD_MODE: AdcInputMode = AdcInputMode::TwoPos;

    const HAS_SE: bool = false;
    const HAS_SF: bool = false;
    const HAS_SG: bool = false;
    const HAS_SH: bool = false;

    const DIAG_SW_TITLE: &'static str = "SWITCHES (SA-SD)";
    const AUX_NAMES: &'static [&'static str] = &["SA:", "SB:", "SC:", "SD:"];
    const ADAPTIVE_CH_NAMES: &'static [&'static str] = &["A", "B", "C", "D"];
    const AUX_SOURCES: &'static [u8] = &[0, 1, 2, 3, 4, 7, 8, 9, 10, 58];
}

impl_qx7_board_profile!(TLiteSpec);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlite_is_button_only_no_rotary_encoder() {
        assert!(!<TLiteSpec as BoardProfile>::HAS_ROTARY_ENCODER);
    }
}
