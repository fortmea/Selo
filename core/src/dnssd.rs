//! The system's Bonjour (dns_sd, in libSystem): a service registered for a
//! port this process listens on, withdrawn when dropped. Selo the app
//! announces the pairable host this way (feature 025); the installer in
//! rootshell sends raw mDNS instead (`mdns`).

use std::ffi::{c_char, c_void, CString};

type ServiceRef = *mut c_void;

extern "C" {
    fn DNSServiceRegister(sd: *mut ServiceRef, flags: u32, interface: u32, name: *const c_char, regtype: *const c_char,
                          domain: *const c_char, host: *const c_char, port: u16, txt_len: u16, txt: *const c_void,
                          callback: *const c_void, context: *mut c_void) -> i32;
    fn DNSServiceRefDeallocate(sd: ServiceRef);
}

/// kDNSServiceErr_PolicyDenied: no Local Network access.
const POLICY_DENIED: i32 = -65570;

/// A registered service.
pub struct Registration(ServiceRef);

// SAFETY: the reference is only deallocated, once, by its owner.
unsafe impl Send for Registration {}

/// TXT record data: each `key=value` as a length-prefixed string.
pub fn txt(pairs: &[(String, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (k, v) in pairs {
        let entry = format!("{k}={v}");
        let bytes = &entry.as_bytes()[..entry.len().min(255)];
        out.push(bytes.len() as u8);
        out.extend_from_slice(bytes);
    }
    out
}

impl Registration {
    /// Registers instance `name` of `regtype` (e.g. `_x._tcp`) on `port`,
    /// on every interface, with this device's own host name and addresses.
    pub fn new(name: &str, regtype: &str, port: u16, pairs: &[(String, String)]) -> Result<Registration, String> {
        let (name, regtype) = (CString::new(name).map_err(|e| e.to_string())?,
                               CString::new(regtype).map_err(|e| e.to_string())?);
        let record = txt(pairs);
        let mut sd: ServiceRef = std::ptr::null_mut();
        // SAFETY: every pointer is valid for the call; no callback is given.
        let err = unsafe {
            DNSServiceRegister(&mut sd, 0, 0, name.as_ptr(), regtype.as_ptr(), std::ptr::null(), std::ptr::null(),
                               port.to_be(), record.len() as u16, record.as_ptr().cast(), std::ptr::null(),
                               std::ptr::null_mut())
        };
        match err {
            0 => Ok(Registration(sd)),
            POLICY_DENIED => Err("Selo may not use the local network: turn on Settings › Privacy & Security › \
                                  Local Network › Selo, then try again.".into()),
            e => Err(format!("Bonjour refused the announcement (error {e}).")),
        }
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: registered by `new`, deallocated once.
        unsafe { DNSServiceRefDeallocate(self.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn txt_records_are_length_prefixed() {
        let data = txt(&[("ver".into(), "26".into()), ("name".into(), "Selo".into())]);
        assert_eq!(data, b"\x06ver=26\x09name=Selo");
    }

    /// Registers and withdraws a test service with this Mac's Bonjour.
    #[test]
    fn registers_with_the_system() {
        let r = Registration::new("Selo test", "_selotest._tcp", 49999, &[("k".into(), "v".into())]);
        assert!(r.is_ok(), "{:?}", r.err());
    }
}
