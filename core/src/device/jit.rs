// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! JIT for apps signed with get-task-allow (every app Selo installs),
//! the way StikDebug does it over the same pairing and LocalDevVPN:
//!
//! 1. The Developer Disk Image: on iOS 26.4+ a cryptex, installed through
//!    cryptexd (`com.apple.security.cryptexd.remote`) with a Cryptex1 ticket
//!    Apple's TSS signs for this device. The files come from
//!    doronz88/DeveloperDiskImage, as StikDebug downloads them.
//! 2. The app is launched stopped through CoreDevice's app service.
//! 3. debugserver (`com.apple.internal.dt.remote.debugproxy`, there once the
//!    image is installed) attaches. Apps that ask for JIT pages the iOS 26
//!    way (`brk #0xf00d`, StikDebug's universal.js, or the older `brk #0x69`,
//!    legacy.js) are served until they detach; any other app is detached
//!    at once, which is all JIT needed before iOS 26.
//!
//! Protocols read from jkcoxson/idevice (MIT): cryptexd, tss, core_device
//! app_service, debug_proxy. Script behaviour from StikDebug (AGPL), not code.

use plist::{Dictionary, Value};
use std::time::Duration;

use super::session::Session;
use super::tcp::TcpConn;
use super::script::{Request, Script as JsScript};
use super::xpc::{RemoteXpc, Xpc};
use crate::{logf, state};

const DDI_BASE: &str =
    "https://raw.githubusercontent.com/doronz88/DeveloperDiskImage/main/PersonalizedImages/Xcode_iOS_DDI_Cryptex";
const TSS_URL: &str = "http://gs.apple.com/TSS/controller?action=2";
const CRYPTEXD: &str = "com.apple.security.cryptexd.remote";
const APP_SERVICE: &str = "com.apple.coredevice.appservice";
const DEBUG_PROXY: &str = "com.apple.internal.dt.remote.debugproxy";
const DDI_IDENTIFIER: &str = "com.apple.MobileAsset.DDI";
/// The four payloads a cryptex install pushes besides the ticket.
const PAYLOADS: [&str; 4] = ["Cryptex1,GenericDmg", "Cryptex1,GenericTrustCache", "Cryptex1,CryptexInfoPlist",
                             "Cryptex1,GenericVolume"];
/// Apps StikDebug serves with universal.js (they ask for JIT through brk).
const UNIVERSAL: [&str; 16] = ["Amethyst", "Andarium", "MeloNX", "XeniOS", "MeloCafe", "Manic EMU", "DukeX",
    "TachyonU", "touchHLE", "HyperHLE", "Applesauce", "RPCS3", "AetherPS4", "Husk", "Utsuro", "Henge"];
/// Apps StikDebug serves with legacy.js (one `brk #0x69` region request).
const LEGACY: [&str; 4] = ["UTM", "DolphiniOS", "Flycast", "ARMSX2 iOS"];

fn d(pairs: Vec<(&str, Xpc)>) -> Xpc {
    Xpc::Dict(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn get<'a>(v: &'a Dictionary, k: &str) -> Option<&'a Value> {
    v.get(k)
}

// ------------------------------------------------------------------ cryptexd

/// One cryptexd routine on its own connection (the daemon serves one each).
async fn cryptexd(session: &Session, routine: &str, argv: Xpc, files: &[(u64, &[u8])]) -> Result<Option<Value>, String> {
    let mut x = RemoteXpc::connect(session.connect(&[CRYPTEXD]).await?).await?;
    x.send(&d(vec![("routine", Xpc::String(routine.into())), ("argv", argv)]), true).await?;
    for (id, data) in files {
        x.send_file(*id, data).await?;
    }
    let reply = crate::rt::time::timeout(Duration::from_secs(300), x.recv()).await
        .map_err(|_| format!("cryptexd did not answer {routine}"))??.to_plist();
    let mut reply = reply.into_dictionary().ok_or("cryptexd answered without a dictionary")?;
    if let Some(err) = reply.get("cferr").and_then(Value::as_dictionary) {
        let text = err.get("cferr_userinfo").and_then(Value::as_dictionary)
            .and_then(|u| u.get("NSLocalizedDescription")).and_then(Value::as_string).unwrap_or("error");
        return Err(format!("cryptexd {routine}: {text}"));
    }
    match reply.get("error").and_then(Value::as_signed_integer) {
        Some(0) | None => Ok(reply.remove("argv")),
        Some(code) => Err(format!("cryptexd {routine} failed (errno {code})")),
    }
}

/// Whether a developer disk image is mounted: the debugger's service is
/// there (whoever mounted it: Selo, StikDebug, Xcode), or cryptexd lists
/// Apple's DDI cryptex.
pub async fn ddi_installed(session: &Session) -> Result<bool, String> {
    if session.port(&[DEBUG_PROXY]).is_ok() {
        return Ok(true);
    }
    let argv = cryptexd(session, "copy-installed", d(vec![]), &[]).await?;
    let ids: Vec<String> = argv.as_ref().and_then(Value::as_dictionary).and_then(|a| get(a, "remote-cryptex-array"))
        .and_then(Value::as_array).into_iter().flatten()
        .filter_map(|c| c.as_dictionary().and_then(|c| get(c, "remote-cryptex-identifier")).and_then(Value::as_string))
        .map(str::to_string).collect();
    logf!("jit: installed cryptexes: {ids:?}");
    Ok(ids.iter().any(|id| id == DDI_IDENTIFIER))
}

/// cryptexd's answer when an image is mounted already (errno 17, EEXIST:
/// "mkdir custom mount path: /System/Developer [17: File exists]").
fn already_mounted(error: &str) -> bool {
    error.contains("File exists") || error.contains("errno 17")
}

/// The build identity whose variant is the developer disk image cryptex.
fn cryptex_identity(manifest: &Dictionary) -> Result<Dictionary, String> {
    get(manifest, "BuildIdentities").and_then(Value::as_array).into_iter().flatten()
        .filter_map(Value::as_dictionary)
        .find(|i| get(i, "Info").and_then(Value::as_dictionary).and_then(|i| get(i, "Variant"))
            .and_then(Value::as_string).is_some_and(|v| v.ends_with("Developer Disk Image Cryptex")))
        .cloned().ok_or_else(|| "the disk image's BuildManifest has no cryptex identity".into())
}

fn manifest_entry<'a>(identity: &'a Dictionary, key: &str) -> Option<&'a Dictionary> {
    get(identity, "Manifest").and_then(Value::as_dictionary).and_then(|m| get(m, key)).and_then(Value::as_dictionary)
}

fn number(v: Option<&Value>, key: &str) -> Result<u64, String> {
    match v {
        Some(Value::Integer(i)) => i.as_unsigned().ok_or(format!("{key} is negative")),
        Some(Value::String(s)) => {
            let t = s.trim_start_matches("0x");
            u64::from_str_radix(t, if t.len() == s.len() { 10 } else { 16 }).map_err(|_| format!("{key}: {s}"))
        }
        _ => Err(format!("the cryptex identity has no {key}")),
    }
}

/// How many bytes the disk image still needs to download (0 when it is
/// kept already): the manifest, then the size each payload's server gives.
pub async fn ddi_download_size() -> Result<u64, String> {
    let dir = state::path("ddi");
    let http = crate::http::client();
    let manifest_path = dir.join("BuildManifest.plist");
    let manifest_bytes = match std::fs::read(&manifest_path) {
        Ok(b) if !b.is_empty() => b,
        _ => http.get(format!("{DDI_BASE}/BuildManifest.plist")).send().await.and_then(|r| r.error_for_status())
            .map_err(|e| format!("disk image: {e}"))?.bytes().await.map_err(|e| e.to_string())?.to_vec(),
    };
    let manifest: Dictionary = plist::from_bytes(&manifest_bytes).map_err(|e| format!("BuildManifest: {e}"))?;
    let identity = cryptex_identity(&manifest)?;
    let mut total = 0;
    for key in PAYLOADS {
        let Some(name) = manifest_entry(&identity, key).and_then(|e| get(e, "Info")).and_then(Value::as_dictionary)
            .and_then(|i| get(i, "Path")).and_then(Value::as_string) else { continue };
        if std::fs::metadata(dir.join(name)).is_ok_and(|m| m.len() > 0) {
            continue;
        }
        total += http.head(format!("{DDI_BASE}/{name}")).send().await.ok()
            .and_then(|r| r.content_length()).unwrap_or(0);
    }
    Ok(total)
}

/// Downloads (once, kept in the core's ddi/ folder) the manifest and its payloads.
async fn ddi_files(progress: &dyn Fn(String)) -> Result<(Dictionary, Vec<Vec<u8>>), String> {
    let dir = state::path("ddi");
    crate::rootshell::files::make_dirs(&dir).map_err(|e| e.to_string())?;
    let http = crate::http::client();
    let fetch = |name: String| {
        let http = http.clone();
        let path = dir.join(&name);
        async move {
            if let Ok(bytes) = std::fs::read(&path) {
                if !bytes.is_empty() {
                    return Ok::<Vec<u8>, String>(bytes);
                }
            }
            let bytes = http.get(format!("{DDI_BASE}/{name}")).timeout(Duration::from_secs(900)).send().await
                .and_then(|r| r.error_for_status()).map_err(|e| format!("disk image download failed: {e}"))?
                .bytes().await.map_err(|e| format!("disk image download failed: {e}"))?.to_vec();
            std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
            Ok(bytes)
        }
    };
    progress("Downloading the developer disk image".into());
    let manifest: Dictionary = plist::from_bytes(&fetch("BuildManifest.plist".into()).await?)
        .map_err(|e| format!("BuildManifest: {e}"))?;
    let identity = cryptex_identity(&manifest)?;
    let mut payloads = Vec::new();
    for key in PAYLOADS {
        let name = manifest_entry(&identity, key).and_then(|e| get(e, "Info")).and_then(Value::as_dictionary)
            .and_then(|i| get(i, "Path")).and_then(Value::as_string)
            .ok_or(format!("the manifest names no file for {key}"))?;
        payloads.push(fetch(name.to_string()).await?);
    }
    Ok((identity, payloads))
}

/// Apple's Cryptex1 ticket for this device and nonce (TSS).
async fn cryptex_ticket(identity: &Dictionary, chip: &Dictionary, nonce: &[u8]) -> Result<Vec<u8>, String> {
    let mut req = Dictionary::new();
    let mut put = |k: &str, v: Value| { req.insert(k.into(), v); };
    put("@HostPlatformInfo", Value::String("mac".into()));
    put("@VersionInfo", Value::String("libauthinstall-1033.0.2".into()));
    put("@UUID", Value::String(uuid::Uuid::new_v4().to_string().to_uppercase()));
    put("@Cryptex1,Ticket", Value::Boolean(true));
    put("Cryptex1,ChipID", Value::Integer(number(get(identity, "Cryptex1,ChipID"), "Cryptex1,ChipID")?.into()));
    put("Cryptex1,ProductClass", Value::Integer(number(get(identity, "Cryptex1,ProductClass"), "Cryptex1,ProductClass")?.into()));
    for key in ["Cryptex1,Type", "Cryptex1,SubType", "Cryptex1,UseProductClass", "Cryptex1,NonceDomain",
                "Cryptex1,Version", "Cryptex1,PreauthorizationVersion"] {
        put(key, get(identity, key).cloned().ok_or(format!("the cryptex identity has no {key}"))?);
    }
    put("Cryptex1,Nonce", Value::Data(nonce.to_vec()));
    let production = match get(chip, "img4_chip_cpro") {
        Some(Value::Boolean(b)) => *b,
        Some(Value::Integer(i)) => i.as_unsigned().unwrap_or(0) != 0,
        _ => return Err("the device did not say whether it is a production device".into()),
    };
    put("Cryptex1,ProductionMode", Value::Boolean(production));
    let field = |k: &str| get(chip, k).and_then(Value::as_unsigned_integer).ok_or(format!("the device sent no {k}"));
    let mut udid = field("img4_chip_chip")?.to_be_bytes().to_vec();
    udid.extend_from_slice(&field("img4_chip_ecid")?.to_be_bytes());
    put("Cryptex1,UDID", Value::Data(udid));
    put("Cryptex1,UniqueTagList", Value::Data(Vec::new()));
    if let Some(manifest) = get(identity, "Manifest").and_then(Value::as_dictionary) {
        for (key, entry) in manifest.iter().filter(|(k, _)| k.starts_with("Cryptex1,")) {
            let Some(entry) = entry.as_dictionary() else { continue };
            let personalize = get(entry, "Info").and_then(Value::as_dictionary).and_then(|i| get(i, "Personalize"))
                .and_then(Value::as_boolean).unwrap_or(false);
            if let (true, Some(digest)) = (personalize, get(entry, "Digest")) {
                let mut e = Dictionary::new();
                e.insert("Digest".into(), digest.clone());
                req.insert(key.clone(), Value::Dictionary(e));
            }
        }
    }
    let body = crate::pairing::record::plist_xml(&req);
    let text = crate::http::client().post(TSS_URL)
        .header("Cache-Control", "no-cache").header("Content-type", "text/xml; charset=\"utf-8\"")
        .header("User-Agent", "InetURL/1.0").body(body).timeout(Duration::from_secs(60)).send().await
        .map_err(|e| format!("Apple's signing server: {e}"))?.text().await.map_err(|e| e.to_string())?;
    let Some((_, plist_text)) = text.split_once("REQUEST_STRING=") else {
        let why = text.split("&REQUEST_STRING=").next().unwrap_or(&text).chars().take(200).collect::<String>();
        return Err(format!("Apple's signing server refused the disk image ({why})"));
    };
    let reply: Dictionary = plist::from_bytes(plist_text.as_bytes()).map_err(|e| format!("TSS answer: {e}"))?;
    reply.get("Cryptex1,Ticket").or_else(|| reply.get("ApImg4Ticket")).and_then(Value::as_data).map(<[u8]>::to_vec)
        .ok_or_else(|| "Apple's answer has no Cryptex1 ticket".into())
}

/// Installs the developer disk image unless it already is. True when it was
/// installed now (the RSD service list then needs a fresh session).
pub async fn ensure_ddi(session: &Session, progress: &dyn Fn(String)) -> Result<bool, String> {
    if ddi_installed(session).await? {
        return Ok(false);
    }
    let (identity, payloads) = ddi_files(progress).await?;
    progress("Asking Apple to sign the disk image for this device".into());
    let chip = cryptexd(session, "read-personalization-id", d(vec![]), &[]).await?
        .and_then(Value::into_dictionary).ok_or("cryptexd sent no personalization identifiers")?;
    let domain = number(get(&identity, "Cryptex1,NonceDomain"), "Cryptex1,NonceDomain")?;
    let blob = cryptexd(session, "get-nonce", d(vec![("nonce-domain-handle", Xpc::Uint(domain))]), &[]).await?
        .and_then(Value::into_dictionary).and_then(|a| a.get("nonce").and_then(Value::as_data).map(<[u8]>::to_vec))
        .ok_or("cryptexd sent no nonce")?;
    // A 2-byte lead, the nonce, then its length as little-endian u32.
    let len = blob.len().checked_sub(4).map(|at| u32::from_le_bytes(blob[at..].try_into().unwrap()) as usize)
        .filter(|len| blob.len() >= 6 && 2 + len <= blob.len()).ok_or("cryptexd sent a malformed nonce")?;
    let ticket = cryptex_ticket(&identity, &chip, &blob[2..2 + len]).await?;
    progress("Installing the developer disk image".into());
    let uint = |k: &str| get(&identity, k).and_then(Value::as_unsigned_integer).map(Xpc::Uint)
        .ok_or(format!("the cryptex identity has no {k}"));
    let pass = |k: &str| get(&identity, k).map(Xpc::from_plist).ok_or(format!("the cryptex identity has no {k}"));
    let properties = d(vec![
        ("Cryptex1,UseProductClass", pass("Cryptex1,UseProductClass")?),
        ("MountedCryptex", Xpc::Bool(false)),
        ("Cryptex1,SubType", uint("Cryptex1,SubType")?),
        ("Cryptex1,NonceDomain", uint("Cryptex1,NonceDomain")?),
        ("Cryptex1,Version", pass("Cryptex1,Version")?),
        ("Cryptex1,PreauthVersion", pass("Cryptex1,PreauthorizationVersion")?),
    ]);
    // image, trustcache, ticket, info, volume hash: transfer ids 1-5.
    let files: [&[u8]; 5] = [&payloads[0], &payloads[1], &ticket, &payloads[2], &payloads[3]];
    let mut argv = vec![
        ("auth", Xpc::Uint(0)), ("client-version", Xpc::Uint(3)), ("cryptex1-properties", properties),
        ("image-type-index", Xpc::Int(10)), ("nonce-persistence", Xpc::Uint(1)), ("persistence", Xpc::Uint(2)),
    ];
    for (i, key) in ["image", "trustcache", "im4m", "info", "volumehash"].into_iter().enumerate() {
        argv.push((key, Xpc::FileTransfer { id: i as u64 + 1, size: files[i].len() as u64 }));
    }
    let transfers: Vec<(u64, &[u8])> = files.iter().enumerate().map(|(i, f)| (i as u64 + 1, *f)).collect();
    match cryptexd(session, "install", d(argv), &transfers).await {
        Ok(_) => logf!("jit: developer disk image installed"),
        Err(e) if already_mounted(&e) => logf!("jit: a developer disk image is mounted already ({e})"),
        Err(e) => return Err(e),
    }
    Ok(true)
}

// ------------------------------------------------------------- app service

/// One CoreDevice request to the app service (`feature`), its output.
async fn core_device(session: &Session, feature: &str, input: Xpc) -> Result<Dictionary, String> {
    let mut x = RemoteXpc::connect(session.connect(&[APP_SERVICE]).await?).await?;
    let version = d(vec![
        ("originalComponentsCount", Xpc::Int(2)),
        ("components", Xpc::Array(vec![Xpc::Uint(629), Xpc::Uint(3)])),
        ("stringValue", Xpc::String("629.3".into())),
    ]);
    let request = d(vec![
        ("CoreDevice.CoreDeviceDDIProtocolVersion", Xpc::Int(0)),
        ("CoreDevice.action", d(vec![])),
        ("CoreDevice.coreDeviceVersion", version),
        ("CoreDevice.deviceIdentifier", Xpc::String(uuid::Uuid::new_v4().to_string())),
        ("CoreDevice.featureIdentifier", Xpc::String(feature.into())),
        ("CoreDevice.input", input),
        ("CoreDevice.invocationIdentifier", Xpc::String(uuid::Uuid::new_v4().to_string())),
    ]);
    x.send(&request, true).await?;
    let reply = crate::rt::time::timeout(Duration::from_secs(60), x.recv()).await
        .map_err(|_| "the device did not answer".to_string())??.to_plist();
    let mut reply = reply.into_dictionary().ok_or("the device's answer is not a dictionary")?;
    match reply.remove("CoreDevice.output").and_then(Value::into_dictionary) {
        Some(output) => Ok(output),
        None => Err(format!("the device refused ({:?})", reply.get("CoreDevice.error"))),
    }
}

/// Launches the app, stopped at its first instruction when `stopped` (apps
/// served through brk must not run before the debugger is there); its pid.
async fn launch(session: &Session, bundle_id: &str, stopped: bool) -> Result<u64, String> {
    let mut empty_plist = Vec::new();
    plist::to_writer_xml(&mut empty_plist, &Value::Dictionary(Dictionary::new())).map_err(|e| e.to_string())?;
    let input = d(vec![
        ("applicationSpecifier", d(vec![("bundleIdentifier", d(vec![("_0", Xpc::String(bundle_id.into()))]))])),
        ("options", d(vec![
            ("arguments", Xpc::Array(vec![])),
            ("environmentVariables", d(vec![])),
            ("standardIOUsesPseudoterminals", Xpc::Bool(true)),
            ("startStopped", Xpc::Bool(stopped)),
            ("terminateExisting", Xpc::Bool(true)),
            ("user", d(vec![("active", Xpc::Bool(true))])),
            ("platformSpecificOptions", Xpc::Data(empty_plist)),
        ])),
        ("standardIOIdentifiers", d(vec![])),
    ]);
    let output = core_device(session, "com.apple.coredevice.feature.launchapplication", input).await?;
    output.get("processToken").and_then(Value::as_dictionary).and_then(|t| t.get("processIdentifier"))
        .and_then(Value::as_unsigned_integer).ok_or_else(|| "the launch answer has no process id".into())
}

/// The processes of the app at `app_path` (its bundle, as installation_proxy
/// gives it, extensions included) that are running: pid and executable.
async fn running_pids(session: &Session, app_path: &str) -> Result<Vec<(u64, String)>, String> {
    let output = core_device(session, "com.apple.coredevice.feature.listprocesses", d(vec![])).await?;
    let tokens = output.get("processTokens").and_then(Value::as_array).cloned().unwrap_or_default();
    let found = pids_at(&tokens, app_path);
    logf!("jit: {} of {} processes are {app_path}: {found:?}", found.len(), tokens.len());
    if tokens.is_empty() {
        logf!("jit: the process list's keys: {:?}", output.keys().collect::<Vec<_>>());
    }
    Ok(found)
}

fn pids_at(tokens: &[Value], app_path: &str) -> Vec<(u64, String)> {
    let bundle = format!("{}/", app_path.trim_end_matches('/').trim_start_matches("/private"));
    tokens.iter().filter_map(Value::as_dictionary).filter_map(|t| {
        let url = t.get("executableURL").and_then(Value::as_dictionary).and_then(|u| u.get("relative"))
            .and_then(Value::as_string)?;
        let pid = t.get("processIdentifier").and_then(Value::as_unsigned_integer)?;
        url.contains(&bundle).then(|| (pid, url.to_string()))
    }).collect()
}

/// GDB remote serial protocol to debugserver, acknowledgements off.
struct Gdb {
    conn: TcpConn,
    ack: bool,
}

impl Gdb {
    async fn byte(&mut self) -> Result<u8, String> {
        Ok(self.conn.read_exact(1).await.map_err(|e| format!("debugserver: {e}"))?[0])
    }

    async fn send_raw(&mut self, data: &[u8]) -> Result<(), String> {
        self.conn.write_all(data).await.map_err(|e| format!("debugserver: {e}"))
    }

    async fn command(&mut self, packet: &str) -> Result<String, String> {
        self.send(packet).await?;
        self.response().await
    }

    async fn send(&mut self, packet: &str) -> Result<(), String> {
        let sum = packet.bytes().fold(0u8, |a, b| a.wrapping_add(b));
        self.send_raw(format!("${packet}#{sum:02x}").as_bytes()).await
    }

    /// `packet`, answered; when it lets the app run (`c`, `vCont;…`) and
    /// `stop` turns true meanwhile, the app is interrupted and the debugger
    /// detaches (dropping the connection instead can end the app), and the
    /// answer is `CANCELLED`.
    async fn command_or_stop(&mut self, packet: &str, stop: &dyn Fn() -> bool) -> Result<String, String> {
        let resumes = matches!(packet.as_bytes().first(), Some(b'c' | b'C' | b's' | b'S')) || packet.starts_with("vCont;");
        if !resumes {
            return self.command(packet).await;
        }
        self.send(packet).await?;
        let stopped = async {
            while !stop() {
                crate::rt::time::sleep(Duration::from_millis(200)).await;
            }
        };
        let reply = tokio::select! {
            reply = self.response() => Some(reply),
            () = stopped => None,
        };
        if let Some(reply) = reply {
            return reply;
        }
        logf!("jit: cancelled; interrupting the app and detaching");
        let _ = crate::rt::time::timeout(STEP, async {
            self.send_raw(&[0x03]).await?;
            self.response().await?;
            self.command("D").await
        }).await;
        Err(CANCELLED.into())
    }

    /// One reply packet, with run-length encoding and escapes undone.
    async fn response(&mut self) -> Result<String, String> {
        let mut c = self.byte().await?;
        while c != b'$' {
            c = self.byte().await?;
        }
        let mut out: Vec<u8> = Vec::new();
        loop {
            match self.byte().await? {
                b'#' => break,
                b'}' => { let e = self.byte().await?; out.push(e ^ 0x20); }
                b'*' => {
                    let n = self.byte().await?.saturating_sub(29) as usize;
                    if let Some(&last) = out.last() {
                        out.extend(std::iter::repeat_n(last, n));
                    }
                }
                b => out.push(b),
            }
        }
        self.byte().await?;
        self.byte().await?;
        if self.ack {
            self.send_raw(b"+").await?;
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

/// A register from a stop reply ("…;10:0011223344556677;…"), little-endian hex.
fn register(stop: &str, number: &str) -> Option<u64> {
    let at = stop.find(&format!(";{number}:")).map(|i| i + number.len() + 2)
        .or_else(|| stop.find(&format!("{number}:")).filter(|i| *i == 0).map(|_| number.len() + 1))?;
    let hex = stop.get(at..at + 16)?;
    let mut bytes = [0u8; 8];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(u64::from_le_bytes(bytes))
}

fn thread_of(stop: &str) -> Option<&str> {
    let at = stop.find("thread:")? + 7;
    stop[at..].split(';').next()
}

fn le_hex(v: u64) -> String {
    hex::encode(v.to_le_bytes())
}

/// Writes one byte to every 16 KiB page of the region, which makes the pages
/// usable for JIT (StikDebug's prepare_memory_region).
async fn prepare_region(gdb: &mut Gdb, start: u64, size: u64) -> Result<(), String> {
    const PAGE: u64 = 16_384;
    let pages = size.div_ceil(PAGE);
    for batch in (0..pages).collect::<Vec<_>>().chunks(128) {
        let mut out = String::new();
        for p in batch {
            let packet = format!("M{:x},1:69", start + p * PAGE);
            let sum = packet.bytes().fold(0u8, |a, b| a.wrapping_add(b));
            out.push_str(&format!("${packet}#{sum:02x}"));
        }
        gdb.send_raw(out.as_bytes()).await?;
        for _ in batch {
            gdb.response().await?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    /// Attach and detach: JIT before iOS 26.
    Detach,
    /// universal.js: brk #0xf00d commands until the app detaches.
    Universal,
    /// legacy.js: one brk #0x69 region request, then detach.
    Legacy,
}

fn script_for(name: &str) -> Script {
    if UNIVERSAL.contains(&name) {
        Script::Universal
    } else if LEGACY.contains(&name) {
        Script::Legacy
    } else {
        Script::Detach
    }
}

/// Serves the app's JIT requests until it detaches (or for the one legacy one).
const APP_QUIT: &str = "the app quit";
/// How a served session ends when the user (or a newer JIT request) stops it.
const CANCELLED: &str = "Cancelled.";

/// legacy.js's protocol: one `brk #0x69` asking for the region x0/x1, then
/// the debugger leaves.
async fn serve_legacy(gdb: &mut Gdb, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    loop {
        let stop = gdb.command_or_stop("c", cancelled).await?;
        let (Some(tid), Some(pc)) = (thread_of(&stop).map(str::to_string), register(&stop, "20")) else {
            if stop.starts_with('W') || stop.starts_with('X') {
                return Err(APP_QUIT.into());
            }
            continue;
        };
        let word = gdb.command(&format!("m{pc:x},4")).await?;
        let insn = u32::from_le_bytes(hex::decode(word.get(..8).unwrap_or("")).ok()
            .and_then(|b| b.try_into().ok()).unwrap_or([0; 4]));
        if insn & 0xFFE0_001F != 0xD420_0000 {
            // Not a brk: hand the signal back to the app.
            if let Some(sig) = stop.get(1..3) {
                gdb.command_or_stop(&format!("vCont;S{sig}:{tid}"), cancelled).await?;
            }
            continue;
        }
        if (insn >> 5) & 0xFFFF == 0x69 {
            let (x0, x1) = (register(&stop, "00").unwrap_or(0), register(&stop, "01").unwrap_or(0));
            prepare_region(gdb, x0, x1).await?;
            gdb.command(&format!("P20={};thread:{tid};", le_hex(pc + 4))).await?;
            return Ok(());
        }
    }
}

/// Runs a JIT script against a debugger connection (not attached yet: the
/// script attaches) until it ends, or until `cancelled` (the app is then
/// detached, and the script ends with its connection).
async fn run_script(gdb: &mut Gdb, script: JsScript, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    loop {
        match script.next() {
            Some(Request::Command(packet)) => {
                let reply = gdb.command_or_stop(&packet, cancelled).await;
                if reply.as_ref().is_err_and(|e| e == CANCELLED) {
                    return Err(CANCELLED.into());
                }
                script.reply(reply);
            }
            Some(Request::Prepare(address, size)) => {
                script.reply(prepare_region(gdb, address, size).await.map(|_| String::new()));
            }
            Some(Request::Log(line)) => logf!("jit script: {line}"),
            Some(Request::Done(result)) => return result,
            None => crate::rt::time::sleep(Duration::from_millis(2)).await,
        }
    }
}

/// Whether the device has TXM (A15 and later, M2 and later): JIT needs the
/// script's region requests there (`hasTXM()` in scripts).
fn has_txm(session: &Session) -> bool {
    let model = session.properties.get("ProductType").and_then(Value::as_string).unwrap_or("");
    let major = model.trim_start_matches(|c: char| c.is_ascii_alphabetic()).split(',').next()
        .and_then(|m| m.parse::<u32>().ok()).unwrap_or(0);
    (model.starts_with("iPhone") || model.starts_with("iPad")) && major >= 14
}

/// What runs for a process: Selo's universal driver, legacy.js's protocol,
/// or a script the app gave (LiveContainer's `script-data`).
pub enum Driver {
    Universal,
    Legacy,
    Custom(String),
}

/// Serves process `pid` with `driver` until it ends or is `cancelled`.
async fn drive(session: &Session, pid: u64, driver: &Driver, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    let source = match driver {
        Driver::Legacy => {
            let mut gdb = attach(session, pid).await?;
            serve_legacy(&mut gdb, cancelled).await?;
            let _ = crate::rt::time::timeout(STEP, gdb.command("D")).await;
            return Ok(());
        }
        Driver::Universal => super::script::UNIVERSAL.to_string(),
        Driver::Custom(source) => source.clone(),
    };
    let mut gdb = debugger(session).await?;
    run_script(&mut gdb, JsScript::start(source, pid, has_txm(session)), cancelled).await
}

/// JIT for the app. `stay`: attach to the app's processes already running
/// and serve them whatever its name (LiveContainer: it restarts itself to
/// run one of its apps and waits for a debugger in the new process, so the
/// user starts the app there first). `app_path`: its bundle. `serving` is
/// told when serving starts and ends (Selo keeps itself running meanwhile).
pub async fn enable(session: &Session, bundle_id: &str, app_path: &str, name: &str, stay: bool, host: &Host<'_>)
    -> Result<String, String>
{
    let progress = host.progress;
    if stay {
        return serve_running(session, app_path, name, &Driver::Universal, host).await;
    }
    let script = script_for(name);
    progress(format!("Starting {name}"));
    // An app that is only attached and detached starts running: one started
    // stopped stayed frozen after the detach (JITProbe hung).
    let pid = launch(session, bundle_id, script != Script::Detach).await?;
    logf!("jit: {bundle_id} launched as pid {pid}");
    if script == Script::Detach {
        // Attach and detach is all JIT took before iOS 26. On devices with
        // TXM it only marks the app as debugged: memory becomes executable
        // only through the requests apps made for iOS 26 send.
        let mut gdb = attach(session, pid).await?;
        let _ = crate::rt::time::timeout(STEP, gdb.command("D")).await;
        return Ok(format!("{name} started with JIT."));
    }
    let driver = if script == Script::Legacy { Driver::Legacy } else { Driver::Universal };
    serve(session, pid, name, &driver, host).await
}

/// How a served session ended, as the task says it.
fn ended(name: &str, served: Result<(), String>) -> Result<String, String> {
    match served {
        Ok(()) => Ok(format!("{name} finished with JIT; the session ended.")),
        Err(e) if e == APP_QUIT => Ok(format!("{name} closed; its JIT session ended.")),
        Err(e) => Err(e),
    }
}

/// What a JIT session tells Selo and asks it: steps to show, when serving
/// starts and ends (Selo keeps itself running meanwhile), and whether the
/// user stopped it.
pub struct Host<'a> {
    pub progress: &'a dyn Fn(String),
    pub serving: &'a dyn Fn(bool),
    pub cancelled: &'a dyn Fn() -> bool,
}

/// A process another app asked JIT for (LiveContainer's JIT enabler link):
/// served with `driver` until it ends.
pub async fn serve(session: &Session, pid: u64, name: &str, driver: &Driver, host: &Host<'_>)
    -> Result<String, String>
{
    (host.progress)(format!("JIT is on for {name}. Leave Selo in the background (do not close it) until you are done."));
    (host.serving)(true);
    let served = drive(session, pid, driver, host.cancelled).await;
    (host.serving)(false);
    ended(name, served)
}

const STEP: Duration = Duration::from_secs(20);

/// A debugserver connection, not attached yet.
async fn debugger(session: &Session) -> Result<Gdb, String> {
    let mut gdb = Gdb { conn: session.connect(&[DEBUG_PROXY]).await?, ack: true };
    crate::rt::time::timeout(STEP, async {
        gdb.send_raw(b"++").await?;
        if gdb.command("QStartNoAckMode").await? == "OK" {
            gdb.ack = false;
        }
        Ok::<_, String>(())
    }).await.map_err(|_| "debugserver did not answer".to_string())??;
    Ok(gdb)
}

/// debugserver attached to `pid` (stopped until continued).
async fn attach(session: &Session, pid: u64) -> Result<Gdb, String> {
    let mut gdb = debugger(session).await?;
    let attached = crate::rt::time::timeout(STEP, gdb.command(&format!("vAttach;{pid:x}"))).await
        .map_err(|_| "debugserver did not answer".to_string())??;
    if attached.starts_with('E') {
        return Err(format!("debugserver could not attach to {pid} ({attached})."));
    }
    Ok(gdb)
}

/// The app's processes already running (LiveContainer: its own, and the one
/// an app runs in when it does not use LiveContainer's bundle ID), each
/// served by `driver` (as StikDebug serves the app LiveContainer names)
/// until it quits or detaches.
pub async fn serve_running(session: &Session, app_path: &str, name: &str, driver: &Driver, host: &Host<'_>)
    -> Result<String, String>
{
    let progress = host.progress;
    progress(format!("Looking for {name} running"));
    let pids = running_pids(session, app_path).await?;
    if pids.is_empty() {
        return Err(format!("{name} is not running. Open it, start the app that needs JIT, and when {name} asks \
                            to enable JIT, come back to Selo and tap Enable JIT."));
    }
    progress(format!("JIT is on for {name}. Switch back to it; leave Selo in the background (do not close it) \
                      until you are done."));
    (host.serving)(true);
    let ends = futures_util::future::join_all(pids.iter().map(|(pid, path)| async move {
        logf!("jit: serving {pid} ({path})");
        let end = drive(session, *pid, driver, host.cancelled).await;
        logf!("jit: {pid}: {}", end.as_ref().err().map_or("ended", String::as_str));
        end
    })).await;
    (host.serving)(false);
    match ends.into_iter().find_map(|e| e.err().filter(|e| e != APP_QUIT)) {
        Some(e) => Err(e),
        None => Ok(format!("{name} closed or finished; its JIT session ended.")),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_mounted_image_is_not_an_error() {
        assert!(super::already_mounted("cryptexd install: mkdir custom mount path: /System/Developer [17: File exists]"));
        assert!(super::already_mounted("cryptexd install failed (errno 17)"));
        assert!(!super::already_mounted("cryptexd install failed (errno 1)"));
    }

    use super::*;

    #[test]
    fn stop_reply_registers() {
        let stop = "T05thread:1a2b;name:main;00:0100000000000000;01:0040000000000000;10:0100000000000000;20:f0debc9a78563412;";
        assert_eq!(register(stop, "00"), Some(1));
        assert_eq!(register(stop, "01"), Some(0x4000));
        assert_eq!(register(stop, "10"), Some(1));
        assert_eq!(register(stop, "20"), Some(0x1234_5678_9abc_def0));
        assert_eq!(thread_of(stop), Some("1a2b"));
        assert_eq!(le_hex(0x1234), "3412000000000000");
    }

    #[test]
    fn running_app_is_found_by_its_bundle() {
        let token = |pid: u64, url: &str| {
            let mut u = Dictionary::new();
            u.insert("relative".into(), Value::String(url.into()));
            let mut t = Dictionary::new();
            t.insert("processIdentifier".into(), Value::Integer(pid.into()));
            t.insert("executableURL".into(), Value::Dictionary(u));
            Value::Dictionary(t)
        };
        let tokens = [token(10, "file:///private/var/containers/Bundle/Application/A/LiveContainer.app/LiveContainer"),
                      token(12, "file:///private/var/containers/Bundle/Application/A/LiveContainer.app/PlugIns/LiveProcess.appex/LiveProcess"),
                      token(11, "file:///private/var/containers/Bundle/Application/B/Other.app/Other")];
        let pids = |path: &str| pids_at(&tokens, path).into_iter().map(|(pid, _)| pid).collect::<Vec<_>>();
        assert_eq!(pids("/private/var/containers/Bundle/Application/A/LiveContainer.app"), [10, 12]);
        assert_eq!(pids("/var/containers/Bundle/Application/A/LiveContainer.app/"), [10, 12]);
        assert!(pids("/private/var/containers/Bundle/Application/C/X.app").is_empty());
    }

    #[test]
    fn scripts_follow_stikdebug_assignments() {
        assert!(script_for("MeloNX") == Script::Universal);
        assert!(script_for("UTM") == Script::Legacy);
        assert!(script_for("Delta") == Script::Detach);
    }
}
