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

    const HAS_S1_POT: bool = false;
    const HAS_S2_POT: bool = false;
    const HAS_ROTARY_ENCODER: bool = false;
    // 1S 18650 battery pack (warning adjustable 3.3V..4.4V, default 3.6V, gauge full at 4.2V)
    // EdgeTX targets/taranis/board.h: PCBX7 BATT_SCALE=123, BATTERY_DIVIDER=26214, VOLTAGE_DROP=20 (200 mV)
    const VBAT_WARN_MIN_DECI: u8 = 33;
    const VBAT_WARN_MAX_DECI: u8 = 44;
    const VBAT_WARN_DEFAULT_DECI: u8 = 36;
    const VBAT_GAUGE_MAX_MV: u16 = 4200;
    const BATT_SCALE: u32 = 123;
    const BATTERY_DIVIDER: u32 = 26214;
    const VOLTAGE_DROP_MV: u32 = 200;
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

    #[test]
    fn tlite_uses_1s_battery_warning_bounds() {
        assert_eq!(<TLiteSpec as BoardProfile>::VBAT_WARN_MIN_DECI, 33);
        assert_eq!(<TLiteSpec as BoardProfile>::VBAT_WARN_MAX_DECI, 44);
        assert_eq!(<TLiteSpec as BoardProfile>::VBAT_WARN_DEFAULT_DECI, 36);
        assert_eq!(<TLiteSpec as BoardProfile>::VBAT_GAUGE_MAX_MV, 4200);
        // EdgeTX TLITE divider: raw=1200 -> 1200 * 640 * 123 / 26214 + 200 = 3803 mV
        let mv = <TLiteSpec as BoardProfile>::calculate_battery_mv(1200);
        assert!((3800..=3806).contains(&mv), "unexpected 1S mv: {mv}");
        assert_eq!(
            <TLiteSpec as BoardProfile>::default_adc_mode(4),
            AdcInputMode::Off
        );
        assert_eq!(
            <TLiteSpec as BoardProfile>::default_adc_mode(5),
            AdcInputMode::Off
        );
    }
}
