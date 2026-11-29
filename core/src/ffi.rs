//! What the app calls (specs/003-device-connection/contracts/ffi.md): plain
//! C functions taking paths and answering JSON, run to completion on the
//! calling thread.

use std::ffi::{c_char, CStr, CString};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Value};

use crate::device::{services, session::{self, Session}};
use crate::pairing::record::PairingRecord;
use crate::{logf, rt, state};

const NO_PAIRING: &str = "No pairing file: run the installer line in rootshell.";

fn path_arg(ptr: *const c_char) -> Option<PathBuf> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: the app passes a NUL-terminated string that outlives the call.
    unsafe { CStr::from_ptr(ptr) }.to_str().ok().map(PathBuf::from)
}

fn answer(value: Value) -> *mut c_char {
    CString::new(value.to_string()).map_or(std::ptr::null_mut(), CString::into_raw)
}

fn failed(reason: impl Into<String>) -> Value {
    json!({"connected": false, "error": reason.into()})
}

/// Whether Selo reaches the device through LocalDevVPN with the pairing
/// file in `documents`; the host's files go in `support`.
#[no_mangle]
pub extern "C" fn selo_device_status(documents: *const c_char, support: *const c_char) -> *mut c_char {
    let (Some(documents), Some(support)) = (path_arg(documents), path_arg(support)) else {
        return answer(failed("Selo passed no folder."));
    };
    state::set_home(support);
    answer(device_status(&documents))
}

/// Frees an answer of this library.
#[no_mangle]
pub extern "C" fn selo_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: `text` came from `CString::into_raw` in `answer`.
        drop(unsafe { CString::from_raw(text) });
    }
}

fn device_status(documents: &Path) -> Value {
    let Some(record) = std::fs::read(documents.join("Pairing.plist")).ok()
        .and_then(|bytes| PairingRecord::from_bytes(&bytes)) else {
        return failed(NO_PAIRING);
    };
    rt::block_on(async {
        match rt::time::timeout(Duration::from_secs(60), connect(&record)).await {
            Ok(Ok(value)) => value,
            Ok(Err(reason)) => {
                logf!("device: {reason}");
                failed(reason)
            }
            Err(_) => failed(session::NO_ROUTE),
        }
    })
}

async fn connect(record: &PairingRecord) -> Result<Value, String> {
    session::route().await?;
    let s = match rt::time::timeout(Duration::from_secs(45), Session::open(record)).await {
        Ok(result) => result.map_err(|e| e.to_string())?,
        Err(_) => return Err(session::NO_ROUTE.into()),
    };
    let developer_mode = services::developer_mode(&s).await.ok().flatten();
    let text = |key: &str, fallback: &str| {
        s.properties.get(key).and_then(plist::Value::as_string).unwrap_or(fallback).to_string()
    };
    Ok(json!({
        "connected": true,
        "name": text("DeviceName", &record.peer.name),
        "model": text("ProductType", &record.peer.model),
        "version": text("OSVersion", ""),
        "developerMode": developer_mode,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_pairing_file_is_said_without_the_network() {
        let dir = state::scratch("ffi");
        std::fs::create_dir_all(&dir).unwrap();
        let documents = CString::new(dir.to_str().unwrap()).unwrap();
        let text = selo_device_status(documents.as_ptr(), documents.as_ptr());
        // SAFETY: an answer of this library, read before it is freed.
        let value: Value = serde_json::from_str(unsafe { CStr::from_ptr(text) }.to_str().unwrap()).unwrap();
        selo_free(text);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(value, json!({"connected": false, "error": NO_PAIRING}));
    }
}
