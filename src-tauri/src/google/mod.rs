pub mod cloudcode;
pub mod loopback;
pub mod oauth;

pub const USER_AGENT: &str = concat!("OrbitSwitch/", env!("CARGO_PKG_VERSION"));
