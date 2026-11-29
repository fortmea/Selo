//! JIT scripts: JavaScript that drives debugserver for an app (the iOS 26
//! JIT protocol). A script runs in the system's JavaScriptCore on a thread
//! of its own and calls the functions JIT scripts expect (`send_command`,
//! `get_pid`, `log`, `prepare_memory_region`, `hasTXM`, `resume_app`,
//! `take_screenshot`); each call becomes a `Request` the debugger's task
//! answers (`jit::run_script`). Names and behaviour as StikDebug's script
//! host documents them (behaviour only: its code is AGPL); Selo's own driver
//! is `assets/jit/universal.js`.

use std::cell::RefCell;
use std::ffi::{c_char, c_void, CString};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

/// Selo's universal JIT driver (MIT, Selo's own).
pub const UNIVERSAL: &str = include_str!("../../assets/jit/universal.js");

/// What a running script asks for.
#[derive(Debug, PartialEq)]
pub enum Request {
    /// A debugserver packet; answered with its reply.
    Command(String),
    /// Make `size` bytes at `address` executable (`prepare_memory_region`).
    Prepare(u64, u64),
    Log(String),
    /// The script ended (an error when it threw).
    Done(Result<(), String>),
}

/// A script running on its own thread.
pub struct Script {
    requests: Receiver<Request>,
    replies: Sender<Result<String, String>>,
}

impl Script {
    /// Starts `source` for process `pid`; `txm`: what `hasTXM()` answers.
    pub fn start(source: String, pid: u64, txm: bool) -> Script {
        let (to_debugger, requests) = mpsc::channel();
        let (replies, from_debugger) = mpsc::channel();
        std::thread::spawn(move || {
            let done = to_debugger.clone();
            LINK.with(|l| *l.borrow_mut() = Some(Link { requests: to_debugger, replies: from_debugger, pid, txm }));
            let result = evaluate(&source);
            let _ = done.send(Request::Done(result));
        });
        Script { requests, replies }
    }

    /// The script's next request, if it made one.
    pub fn next(&self) -> Option<Request> {
        match self.requests.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Request::Done(Err("the JIT script stopped".into()))),
        }
    }

    /// The answer to the last `Command` or `Prepare`; an error is thrown in
    /// the script.
    pub fn reply(&self, answer: Result<String, String>) {
        let _ = self.replies.send(answer);
    }
}

struct Link {
    requests: Sender<Request>,
    replies: Receiver<Result<String, String>>,
    pid: u64,
    txm: bool,
}

thread_local! {
    static LINK: RefCell<Option<Link>> = const { RefCell::new(None) };
}

// --- JavaScriptCore's C API (a system framework) -----------------------------

type Ctx = *const c_void;
type Obj = *mut c_void;
type Val = *const c_void;
type Str = *mut c_void;
type Callback = extern "C" fn(Ctx, Obj, Obj, usize, *const Val, *mut Val) -> Val;

#[cfg_attr(target_vendor = "apple", link(name = "JavaScriptCore", kind = "framework"))]
extern "C" {
    fn JSGlobalContextCreate(class: *const c_void) -> Ctx;
    fn JSGlobalContextRelease(ctx: Ctx);
    fn JSContextGetGlobalObject(ctx: Ctx) -> Obj;
    fn JSStringCreateWithUTF8CString(text: *const c_char) -> Str;
    fn JSStringRelease(s: Str);
    fn JSStringGetMaximumUTF8CStringSize(s: Str) -> usize;
    fn JSStringGetUTF8CString(s: Str, buffer: *mut c_char, size: usize) -> usize;
    fn JSObjectMakeFunctionWithCallback(ctx: Ctx, name: Str, callback: Callback) -> Obj;
    fn JSObjectSetProperty(ctx: Ctx, object: Obj, name: Str, value: Val, attributes: u32, exception: *mut Val);
    fn JSEvaluateScript(ctx: Ctx, script: Str, this: Obj, url: Str, line: i32, exception: *mut Val) -> Val;
    fn JSValueToStringCopy(ctx: Ctx, value: Val, exception: *mut Val) -> Str;
    fn JSValueMakeString(ctx: Ctx, s: Str) -> Val;
    fn JSValueMakeNumber(ctx: Ctx, n: f64) -> Val;
    fn JSValueMakeBoolean(ctx: Ctx, b: bool) -> Val;
    fn JSValueMakeUndefined(ctx: Ctx) -> Val;
}

/// A JavaScriptCore string, released when dropped.
struct JsString(Str);

impl JsString {
    fn new(text: &str) -> JsString {
        let c = CString::new(text.replace('\0', "")).unwrap_or_default();
        // SAFETY: a NUL-terminated string for the length of the call.
        JsString(unsafe { JSStringCreateWithUTF8CString(c.as_ptr()) })
    }
}

impl Drop for JsString {
    fn drop(&mut self) {
        // SAFETY: created by JSStringCreateWithUTF8CString or a *Copy call.
        unsafe { JSStringRelease(self.0) }
    }
}

/// A value as text (String(value)).
fn text(ctx: Ctx, value: Val) -> String {
    if value.is_null() {
        return String::new();
    }
    // SAFETY: `ctx` and `value` are JavaScriptCore's for this call; the
    // buffer is as large as JavaScriptCore says it needs.
    unsafe {
        let s = JsString(JSValueToStringCopy(ctx, value, std::ptr::null_mut()));
        let size = JSStringGetMaximumUTF8CStringSize(s.0);
        let mut buffer = vec![0u8; size.max(1)];
        let written = JSStringGetUTF8CString(s.0, buffer.as_mut_ptr().cast(), size);
        buffer.truncate(written.saturating_sub(1));
        String::from_utf8_lossy(&buffer).into_owned()
    }
}

fn args(ctx: Ctx, argc: usize, argv: *const Val) -> Vec<String> {
    if argv.is_null() {
        return Vec::new();
    }
    // SAFETY: JavaScriptCore passes `argc` values at `argv`.
    unsafe { std::slice::from_raw_parts(argv, argc) }.iter().map(|v| text(ctx, *v)).collect()
}

fn string(ctx: Ctx, value: &str) -> Val {
    let s = JsString::new(value);
    // SAFETY: a live context and string.
    unsafe { JSValueMakeString(ctx, s.0) }
}

/// A number given as a BigInt or a Number (addresses, sizes).
fn number(text: &str) -> u64 {
    let t = text.trim();
    t.strip_prefix("0x").map_or_else(|| t.parse::<u64>().ok().or_else(|| t.parse::<f64>().ok().map(|f| f as u64)),
                                     |h| u64::from_str_radix(h, 16).ok()).unwrap_or(0)
}

/// Sends `request` to the debugger's task and waits for its answer; an
/// error becomes a JavaScript exception.
fn ask(ctx: Ctx, request: Request, exception: *mut Val) -> Val {
    let answer = LINK.with(|l| {
        let l = l.borrow();
        let l = l.as_ref().ok_or("no debugger")?;
        l.requests.send(request).map_err(|_| "the debugger is gone".to_string())?;
        l.replies.recv().map_err(|_| "the debugger is gone".to_string())?
    });
    match answer {
        Ok(reply) => string(ctx, &reply),
        Err(e) => {
            if !exception.is_null() {
                // SAFETY: JavaScriptCore's out-parameter for this call.
                unsafe { *exception = string(ctx, &e) };
            }
            // SAFETY: a live context.
            unsafe { JSValueMakeUndefined(ctx) }
        }
    }
}

extern "C" fn send_command(ctx: Ctx, _: Obj, _: Obj, argc: usize, argv: *const Val, exception: *mut Val) -> Val {
    let packet = args(ctx, argc, argv).into_iter().next().unwrap_or_default();
    ask(ctx, Request::Command(packet), exception)
}

extern "C" fn prepare_memory_region(ctx: Ctx, _: Obj, _: Obj, argc: usize, argv: *const Val, exception: *mut Val) -> Val {
    let a = args(ctx, argc, argv);
    let (address, size) = (a.first().map_or(0, |t| number(t)), a.get(1).map_or(0, |t| number(t)));
    ask(ctx, Request::Prepare(address, size), exception)
}

extern "C" fn log(ctx: Ctx, _: Obj, _: Obj, argc: usize, argv: *const Val, _: *mut Val) -> Val {
    let line = args(ctx, argc, argv).join(" ");
    LINK.with(|l| l.borrow().as_ref().map(|l| l.requests.send(Request::Log(line))));
    // SAFETY: a live context.
    unsafe { JSValueMakeUndefined(ctx) }
}

extern "C" fn get_pid(ctx: Ctx, _: Obj, _: Obj, _: usize, _: *const Val, _: *mut Val) -> Val {
    let pid = LINK.with(|l| l.borrow().as_ref().map_or(0, |l| l.pid));
    // SAFETY: a live context.
    unsafe { JSValueMakeNumber(ctx, pid as f64) }
}

extern "C" fn has_txm(ctx: Ctx, _: Obj, _: Obj, _: usize, _: *const Val, _: *mut Val) -> Val {
    let txm = LINK.with(|l| l.borrow().as_ref().is_some_and(|l| l.txm));
    // SAFETY: a live context.
    unsafe { JSValueMakeBoolean(ctx, txm) }
}

/// `resume_app` and `take_screenshot`: Selo has nothing to do for them (the
/// user switches back to the app; no screenshots are taken).
extern "C" fn nothing(ctx: Ctx, _: Obj, _: Obj, _: usize, _: *const Val, _: *mut Val) -> Val {
    // SAFETY: a live context.
    unsafe { JSValueMakeUndefined(ctx) }
}

/// Runs `source` in a fresh context with the script functions; its
/// exception, if it threw one.
fn evaluate(source: &str) -> Result<(), String> {
    let functions: [(&str, Callback); 7] = [
        ("send_command", send_command), ("prepare_memory_region", prepare_memory_region), ("log", log),
        ("get_pid", get_pid), ("hasTXM", has_txm), ("resume_app", nothing), ("take_screenshot", nothing),
    ];
    // SAFETY: one context, used on this thread only and released at the end;
    // every string outlives the calls it is passed to.
    unsafe {
        let ctx = JSGlobalContextCreate(std::ptr::null());
        let global = JSContextGetGlobalObject(ctx);
        for (name, callback) in functions {
            let n = JsString::new(name);
            let f = JSObjectMakeFunctionWithCallback(ctx, n.0, callback);
            JSObjectSetProperty(ctx, global, n.0, f as Val, 0, std::ptr::null_mut());
        }
        let script = JsString::new(source);
        let url = JsString::new("jit-script.js");
        let mut exception: Val = std::ptr::null();
        JSEvaluateScript(ctx, script.0, std::ptr::null_mut(), url.0, 1, &mut exception);
        let result = if exception.is_null() { Ok(()) } else { Err(format!("the JIT script failed: {}", text(ctx, exception))) };
        JSGlobalContextRelease(ctx);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays debugserver for a script: `answer` gives each command's reply.
    fn drive(source: &str, mut answer: impl FnMut(&str) -> Result<String, String>) -> (Vec<String>, Result<(), String>) {
        let script = Script::start(source.to_string(), 0x2a, true);
        let mut seen = Vec::new();
        loop {
            match script.next() {
                Some(Request::Command(c)) => {
                    seen.push(c.clone());
                    script.reply(answer(&c));
                }
                Some(Request::Prepare(a, s)) => {
                    seen.push(format!("prepare {a:#x} {s:#x}"));
                    script.reply(Ok(String::new()));
                }
                Some(Request::Log(_)) => {}
                Some(Request::Done(r)) => return (seen, r),
                None => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        }
    }

    #[test]
    fn functions_reach_the_debugger() {
        let (seen, done) = drive("if (get_pid() !== 42 || !hasTXM()) throw new Error('bad'); \
                                  log('x', 1); prepare_memory_region(0x10000n, 16384); \
                                  if (send_command('qC') !== 'QC1') throw new Error('reply');", |_| Ok("QC1".into()));
        assert_eq!(done, Ok(()));
        assert_eq!(seen, ["prepare 0x10000 0x4000", "qC"]);
        let (_, thrown) = drive("send_command('c')", |_| Err("debugserver: closed".into()));
        assert!(thrown.unwrap_err().contains("debugserver: closed"));
    }

    fn reg(v: u64) -> String {
        hex::encode(v.to_le_bytes())
    }

    /// Selo's driver: attaches, prepares a region the app asks for (and one
    /// it lets debugserver allocate), runs a script the app sends, detaches.
    #[test]
    fn universal_driver_serves_the_protocol() {
        const BRK_F00D: &str = "a0013ed4"; // brk #0xf00d (0xd43e01a0), little-endian
        let script_text = "send_command('Qsent')";
        let script_hex = hex::encode(script_text);
        let stops = [
            format!("T05thread:7;00:{};01:{};10:{};20:{};", reg(0x1_0000_0000), reg(0x8000), reg(1), reg(0x4000)),
            format!("T05thread:7;00:{};01:{};10:{};20:{};", reg(0), reg(0x4000), reg(1), reg(0x4100)),
            format!("T05thread:7;00:{};01:{};10:{};20:{};", reg(0x9000), reg(script_text.len() as u64), reg(2), reg(0x4200)),
            format!("T05thread:7;00:{};01:{};10:{};20:{};", reg(0), reg(0), reg(0), reg(0x4300)),
        ];
        let mut next = stops.iter();
        let (seen, done) = drive(UNIVERSAL, |c| Ok(match c {
            "c" => next.next().cloned().unwrap_or_else(|| "W00".into()),
            c if c.starts_with("vAttach") => "T11thread:7;".into(),
            c if c.starts_with("m9000,") => script_hex.clone(),
            c if c.starts_with('m') => BRK_F00D.into(),
            c if c.starts_with("_M") => "20000".into(),
            _ => "OK".into(),
        }));
        assert_eq!(done, Ok(()));
        assert_eq!(seen[0], "vAttach;2a");
        assert!(seen.contains(&"prepare 0x100000000 0x8000".to_string()));
        assert!(seen.contains(&format!("P0={};thread:7;", reg(0x1_0000_0000))));
        assert!(seen.contains(&"_M4000,rx".to_string()));
        assert!(seen.contains(&"prepare 0x20000 0x4000".to_string()));
        assert!(seen.contains(&format!("P20={};thread:7;", reg(0x4204))));
        assert!(seen.contains(&"Qsent".to_string()));
        assert_eq!(seen.last().map(String::as_str), Some("D"));
    }

    /// A signal that is no brk goes back to the app, and its stop reply is
    /// the next one handled; the app quitting ends the script.
    #[test]
    fn other_signals_go_back_to_the_app() {
        let mut stops = vec!["W00".to_string(), format!("T0bthread:3;20:{};10:{};", reg(0x5000), reg(0))].into_iter().rev();
        let (seen, done) = drive(UNIVERSAL, |c| Ok(match c {
            c if c.starts_with("vAttach") => "T11thread:3;".into(),
            "c" => stops.next().unwrap_or_else(|| "W00".into()),
            c if c.starts_with("vCont;S0b:3") => "W00".into(),
            c if c.starts_with('m') => "1f2003d5".into(), // nop
            _ => "OK".into(),
        }));
        assert_eq!(done, Ok(()));
        assert_eq!(seen, ["vAttach;2a", "c", "m5000,4", "vCont;S0b:3"]);
    }
}
