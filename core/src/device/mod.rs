// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! Talking to the device over LocalDevVPN: pair-verify, the TLS-PSK tunnel, a
//! userspace IPv6/TCP stack inside it, RemoteServiceDiscovery and services.

#[cfg(not(target_arch = "wasm32"))]
pub mod jit;
#[cfg(not(target_arch = "wasm32"))]
pub mod script;
pub mod rppairing;
pub mod services;
pub mod session;
pub mod tcp;
pub mod tls_psk;
pub mod xpc;
