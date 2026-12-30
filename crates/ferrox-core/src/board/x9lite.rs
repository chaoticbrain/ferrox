//! FrSky Taranis X9 Lite & X9 Lite S (STM32F205xE) board specifications.
//!
//! Verified against EdgeTX `boards/hw_defs/x9lite.json`, `x9lites.json`, and
//! `targets/taranis/board.h` (`BATT_SCALE = 117`, `BATTERY_DIVIDER = 26214`, `VOLTAGE_DROP = 20`).

use super::qx7_family::{impl_qx7_board_profile, Qx7FamilyProfile};
use super::*;
use crate::storage::AdcInputMode;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct X9LiteSpec;

impl Qx7FamilyProfile for X9LiteSpec {
    const MODEL_NAME: &'static str = "FrSky-X9Lite";
    const FIRMWARE_ID: &'static str = "ferrox-frsky-x9lite";
    const USB_PRODUCT_JOYSTICK: &'static str = "X9Lite Joystick";
    const USB_SERIAL_JOYSTICK: &'static str = "X9LITE-SIM";
    const USB_PRODUCT_SERIAL: &'static str = "X9Lite Serial";
    const USB_SERIAL_SERIAL: &'static str = "X9LITE-VCP";
    const USB_PRODUCT_COMPOSITE: &'static str = "X9Lite Radio";
    const USB_SERIAL_COMPOSITE: &'static str = "X9LITE-COMP";

    const CLI_PROMPT: &'static [u8] = b"x9lite> ";
    const CLI_PAUSE_PROMPT: &'static [u8] = b"\r\n[Stream paused]\r\nx9lite> ";
    const STATUS_BANNER: &'static [u8] = concat!(
        "FrSky Taranis X9 Lite Ferrox Firmware ",
        env!("FIRMWARE_VERSION"),
        " (",
        env!("GIT_HASH"),
        ")\r\n"
    )
    .as_bytes();

    const HAS_S2_POT: bool = false;
    // EdgeTX targets/taranis/board.h: PCBX9LITE BATT_SCALE=117, BATTERY_DIVIDER=26214, VOLTAGE_DROP=20 (200 mV)
    const BATT_SCALE: u32 = 117;
    const BATTERY_DIVIDER: u32 = 26214;
    const VOLTAGE_DROP_MV: u32 = 200;
    const DEFAULT_SA_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SB_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SC_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SD_MODE: AdcInputMode = AdcInputMode::TwoPos;

    const HAS_SE: bool = true;
    const HAS_SF: bool = false;
    const HAS_SG: bool = false;
    const HAS_SH: bool = false;

    const DIAG_SW_TITLE: &'static str = "SWITCHES (SA-SE)";
    const AUX_NAMES: &'static [&'static str] = &["SA:", "SB:", "SC:", "SD:", "S1:", "SE:"];
    const ADAPTIVE_CH_NAMES: &'static [&'static str] = &["A", "B", "C", "D", "1", "E"];
    const AUX_SOURCES: &'static [u8] = &[0, 1, 2, 3, 4, 7, 8, 9, 10, 5, 31, 58];
    const BAY_CONNECTOR: crate::board::BayConnectorKind = crate::board::BayConnectorKind::Nano8Pin;
    const DEFAULT_INTERNAL_ISRM: bool = true;
}

impl_qx7_board_profile!(X9LiteSpec);

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct X9LiteSSpec;

impl Qx7FamilyProfile for X9LiteSSpec {
    const MODEL_NAME: &'static str = "FrSky-X9LiteS";
    const FIRMWARE_ID: &'static str = "ferrox-frsky-x9lites";
    const USB_PRODUCT_JOYSTICK: &'static str = "X9LiteS Joystick";
    const USB_SERIAL_JOYSTICK: &'static str = "X9LITES-SIM";
    const USB_PRODUCT_SERIAL: &'static str = "X9LiteS Serial";
    const USB_SERIAL_SERIAL: &'static str = "X9LITES-VCP";
    const USB_PRODUCT_COMPOSITE: &'static str = "X9LiteS Radio";
    const USB_SERIAL_COMPOSITE: &'static str = "X9LITES-COMP";

    const CLI_PROMPT: &'static [u8] = b"x9lites> ";
    const CLI_PAUSE_PROMPT: &'static [u8] = b"\r\n[Stream paused]\r\nx9lites> ";
    const STATUS_BANNER: &'static [u8] = concat!(
        "FrSky Taranis X9 Lite S Ferrox Firmware ",
        env!("FIRMWARE_VERSION"),
        " (",
        env!("GIT_HASH"),
        ")\r\n"
    )
    .as_bytes();

    const HAS_S2_POT: bool = false;
    const BATT_SCALE: u32 = 117;
    const BATTERY_DIVIDER: u32 = 26214;
    const VOLTAGE_DROP_MV: u32 = 200;
    const DEFAULT_SA_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SB_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SC_MODE: AdcInputMode = AdcInputMode::ThreePos;
    const DEFAULT_SD_MODE: AdcInputMode = AdcInputMode::TwoPos;

    const HAS_SE: bool = true;
    const HAS_SF: bool = true;
    const HAS_SG: bool = true;
    const HAS_SH: bool = false;

    const DIAG_SW_TITLE: &'static str = "SWITCHES (SA-SG)";
    const AUX_NAMES: &'static [&'static str] =
        &["SA:", "SB:", "SC:", "SD:", "S1:", "SE:", "SF:", "SG:"];
    const ADAPTIVE_CH_NAMES: &'static [&'static str] = &["A", "B", "C", "D", "1", "E", "F", "G"];
    const AUX_SOURCES: &'static [u8] = &[0, 1, 2, 3, 4, 7, 8, 9, 10, 5, 31, 32, 33, 58];
    const BAY_CONNECTOR: crate::board::BayConnectorKind = crate::board::BayConnectorKind::Nano8Pin;
    const DEFAULT_INTERNAL_ISRM: bool = true;
}

impl_qx7_board_profile!(X9LiteSSpec);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x9lite_and_x9lites_specs_match_edgetx() {
        assert!(<X9LiteSpec as BoardProfile>::HAS_ROTARY_ENCODER);
        assert!(<X9LiteSSpec as BoardProfile>::HAS_ROTARY_ENCODER);
        assert!(<X9LiteSpec as Qx7FamilyProfile>::DEFAULT_INTERNAL_ISRM);
        assert!(<X9LiteSSpec as Qx7FamilyProfile>::DEFAULT_INTERNAL_ISRM);
        assert!(!<X9LiteSpec as Qx7FamilyProfile>::HAS_SF);
        assert!(<X9LiteSSpec as Qx7FamilyProfile>::HAS_SF);
        assert!(<X9LiteSSpec as Qx7FamilyProfile>::HAS_SG);
        // EdgeTX PCBX9LITE divider: raw=2600 -> 2600 * 640 * 117 / 26214 + 200 = 7626 mV
        let mv = <X9LiteSpec as BoardProfile>::calculate_battery_mv(2600);
        assert!((7620..=7632).contains(&mv), "unexpected x9lite mv: {mv}");
    }
}
