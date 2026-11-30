// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! Re-signing an IPA for this device with the user's free development
//! certificate and per-bundle profiles.

pub mod bundle;
pub mod codesign;
pub mod deb;
pub mod macho;
pub mod p12;
