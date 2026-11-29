//! selo_core: what Selo's installer and the app share: the device (pairing,
//! tunnel, services), Apple's servers (sign-in, developer services), code
//! signing, and the one-thread runtime they run on. Derived from BariStore
//! (MIT, https://github.com/barismd/BariStore).

pub mod apple;
pub mod der;
pub mod device;
#[cfg(target_vendor = "apple")]
pub mod dnssd;
#[cfg(not(target_arch = "wasm32"))]
pub mod engine;
#[cfg(not(target_arch = "wasm32"))]
pub mod ffi;
pub mod http;
pub mod log;
pub mod mdns;
pub mod net;
pub mod pairing;
pub mod release;
pub mod rootshell;
pub mod rt;
pub mod sign;
pub mod siphash;
pub mod srp;
pub mod state;
