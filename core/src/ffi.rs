//! What the app calls (specs/004-apple-account/contracts/ffi.md): plain C
//! functions. `selo_call` runs one operation of `engine` to completion on
//! the calling thread, one at a time; while it runs, the core tells the app
//! its steps and questions through the event function given to
//! `selo_start`, and the app answers with `selo_answer`.

use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::rootshell::{set_tls, Tls};
use crate::{engine, state};

fn text_arg(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: the app passes a NUL-terminated string that outlives the call.
    unsafe { CStr::from_ptr(ptr) }.to_str().ok().map(str::to_string)
}

fn answer(value: Value) -> *mut c_char {
    CString::new(value.to_string()).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Once, when the app starts. `setup`: {"documents": Selo's Documents (the
/// installer's delivery), "support": a private folder for the core's
/// files, "selfId", "selfVersion" and "selfExpires": Selo as installed}.
#[no_mangle]
pub extern "C" fn selo_start(setup: *const c_char, tls: Tls, event: extern "C" fn(*const c_char)) {
    let Some(setup) = text_arg(setup).and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
    let text = |key: &str| setup[key].as_str().unwrap_or_default().to_string();
    state::set_home(PathBuf::from(text("support")));
    set_tls(tls);
    engine::start(engine::Setup {
        documents: PathBuf::from(text("documents")), self_id: text("selfId"), self_version: text("selfVersion"),
        self_expires: setup["selfExpires"].as_u64().unwrap_or(0), event,
    });
}

/// Runs `request` ({"op": …}); the answer is JSON to free with `selo_free`.
#[no_mangle]
pub extern "C" fn selo_call(request: *const c_char) -> *mut c_char {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let Some(request) = text_arg(request).and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
        return answer(json!({"ok": false, "error": "Selo asked in a way its core does not read."}));
    };
    // Operations on Selo's own files run beside one that holds the device.
    let _turn = (!engine::is_local(request["op"].as_str().unwrap_or_default()))
        .then(|| ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner()));
    answer(engine::call(&request))
}

/// Stops the running operation (it answers "Cancelled.").
#[no_mangle]
pub extern "C" fn selo_cancel() {
    engine::cancel();
}

/// The user's answer to the question with `id`; NULL when they cancelled.
#[no_mangle]
pub extern "C" fn selo_answer(id: u64, value: *const c_char) {
    engine::answer(id, text_arg(value));
}

/// Frees an answer of this library.
#[no_mangle]
pub extern "C" fn selo_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: `text` came from `CString::into_raw` in `answer`.
        drop(unsafe { CString::from_raw(text) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn open(_: *const c_char, _: u16) -> i64 { 0 }
    extern "C" fn send(_: i64, _: *const u8, _: usize) -> i32 { -1 }
    extern "C" fn recv(_: i64, _: *mut u8, _: usize, _: u32, _: *mut usize) -> i32 { -1 }
    extern "C" fn close(_: i64) {}
    extern "C" fn event(_: *const c_char) {}

    fn call(request: &str) -> Value {
        let request = CString::new(request).unwrap();
        let text = selo_call(request.as_ptr());
        // SAFETY: an answer of this library, read before it is freed.
        let value = serde_json::from_str(unsafe { CStr::from_ptr(text) }.to_str().unwrap()).unwrap();
        selo_free(text);
        value
    }

    /// Without a pairing file the device check says so without the network;
    /// a TLS connection the app's bridge refuses is refused; unknown
    /// operations and requests are answered, not crashed on.
    /// On a thread with the stack the app gives the core (`Core.onCoreThread`):
    /// every operation's state is large in a debug build.
    #[test]
    fn answers_through_the_c_functions() {
        std::thread::Builder::new().stack_size(16 << 20).spawn(answers).unwrap().join().unwrap();
    }

    fn answers() {
        let dir = state::scratch("ffi");
        std::fs::create_dir_all(&dir).unwrap();
        let setup = CString::new(json!({"documents": dir, "support": dir, "selfId": "io.github.fortmea.Selo.T",
                                         "selfVersion": "1"}).to_string()).unwrap();
        selo_start(setup.as_ptr(), Tls { open, send, recv, close }, event);
        assert_eq!(call(r#"{"op": "device"}"#), json!({"ok": false, "error": engine::NO_PAIRING}));
        assert_eq!(call(r#"{"op": "nothing"}"#)["error"], "Selo's core does not know \"nothing\".");
        assert_eq!(call("not json")["ok"], false);
        assert_eq!(call(r#"{"op": "account"}"#)["value"]["signedIn"], false);
        assert_eq!(call(r#"{"op": "storage"}"#)["value"]["cache"], 0);
        // Apple IDs kept aside (033): taking one up puts the one in use aside.
        let keep = |email: &str, team: &str| {
            let saved = dir.join("accounts").join(email);
            std::fs::create_dir_all(&saved).unwrap();
            let mut d = plist::Dictionary::new();
            d.insert("email".into(), plist::Value::String(email.into()));
            plist::to_file_xml(saved.join("account.plist"), &d).unwrap();
            std::fs::write(saved.join("team.json"), json!({"id": team, "name": team, "free": true}).to_string()).unwrap();
            std::fs::write(saved.join("signing-key.der"), team).unwrap();
        };
        keep("a@x.com", "TA");
        keep("b@x.com", "TB");
        assert_eq!(call(r#"{"op": "account"}"#)["value"]["others"].as_array().unwrap().len(), 2);
        let now = call(r#"{"op": "switchAccount", "email": "a@x.com"}"#)["value"].clone();
        assert_eq!((now["email"].as_str(), now["team"]["id"].as_str()), (Some("a@x.com"), Some("TA")));
        let now = call(r#"{"op": "switchAccount", "email": "b@x.com"}"#)["value"].clone();
        assert_eq!(now["others"][0]["email"], "a@x.com");
        assert_eq!(std::fs::read(dir.join("signing-key.der")).unwrap(), b"TB");
        assert_eq!(std::fs::read(dir.join("accounts/a@x.com/signing-key.der")).unwrap(), b"TA");
        assert_eq!(engine::accounts_for(&["TA".into()]), [("a@x.com".to_string(), "TA".to_string())]);
        assert_eq!(call(r#"{"op": "forgetAccount", "email": "a@x.com"}"#)["value"]["others"], json!([]));
        assert_eq!(call(r#"{"op": "backups"}"#)["value"], json!([]));
        assert_eq!(call(r#"{"op": "deleteLog", "name": "../installed.json"}"#)["ok"], false);
        let folder = dir.join("out").to_string_lossy().into_owned();
        let source = call(&json!({"op": "makeSource", "name": "Mine", "url": "https://x.y", "bundleIds": ["a"], "folder": folder}).to_string());
        assert_eq!(source["error"], "None of these apps has its IPA kept by Selo.");
        let refused = crate::rt::block_on(crate::net::TcpStream::connect_tls("example.com", 443));
        assert!(refused.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
