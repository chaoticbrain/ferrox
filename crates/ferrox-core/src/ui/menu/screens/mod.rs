//! Screen implementations for FlySky FS-i6X menu system.

pub mod channels;
pub mod crsf;
pub mod diag;
#[cfg(feature = "dsm-fwd-prog")]
pub mod dsm;
#[cfg(feature = "dsm-vtx")]
pub mod dsm_vtx;
pub mod main_menu;
pub mod mixer;
pub mod model;
#[cfg(feature = "multiswitch")]
pub mod multiswitch;
#[cfg(feature = "rf-pxx2")]
pub mod pxx2;
#[cfg(any(
    feature = "rx-cfg-access",
    feature = "rx-cfg-frsky-gyro",
    feature = "rx-cfg-hott"
))]
pub mod rx_config;
pub mod setup;
#[cfg(any(feature = "soaring", test))]
pub mod soaring;
