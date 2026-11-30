//! What the app asks of the core (specs/004-apple-account/contracts/ffi.md):
//! one operation at a time, by name, answered with JSON. While it runs, the
//! operation tells the app its steps and progress and asks it questions
//! (`emit`, `ask`); the app answers through `answer`. Built on the shared
//! modules as BariStore's app.rs is (MIT); what is installed, refreshed or
//! given to companion apps is in `apps`, the catalog in `store`.

pub mod apps;
pub mod data;
pub mod store;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::apple::gsa::{self, Account, CodePrompt, GrandSlam};
use crate::apple::portal::{self, Portal, Team};
use crate::device::{services, session::{self, Session}};
use crate::pairing::record::PairingRecord;
use crate::{logf, rt, state};

pub const NO_PAIRING: &str = "No pairing file: run the installer line in rootshell.";
const NOT_SIGNED_IN: &str = "Sign in with your Apple ID first (Settings).";
const DEVMODE_OFF: &str = "Developer Mode is off: turn it on in Settings › Privacy & Security › Developer Mode.";

/// Where the app keeps what the installer delivered, and Selo itself as
/// installed (`selo_start`).
pub struct Setup {
    pub documents: PathBuf,
    pub self_id: String,
    pub self_version: String,
    /// When Selo's own profile ends (Unix seconds, 0 unknown).
    pub self_expires: u64,
    pub event: extern "C" fn(*const std::ffi::c_char),
}

static SETUP: OnceLock<Setup> = OnceLock::new();

pub fn start(setup: Setup) {
    let _ = SETUP.set(setup);
}

fn setup() -> Result<&'static Setup, String> {
    SETUP.get().ok_or_else(|| "Selo's core was not started.".to_string())
}

/// Tells the app something while an operation runs.
fn emit(event: Value) {
    if let (Some(s), Ok(text)) = (SETUP.get(), std::ffi::CString::new(event.to_string())) {
        (s.event)(text.as_ptr());
    }
}

pub fn step(text: impl Into<String>) {
    emit(json!({"kind": "step", "text": text.into()}));
}

pub fn progress(text: impl Into<String>, percent: u32) {
    emit(json!({"kind": "progress", "text": text.into(), "percent": percent.min(100)}));
}

/// Asks the app to keep running in the background (`on`) or not: while
/// Selo serves an app's JIT requests from behind it.
pub fn keep_alive(on: bool) {
    emit(json!({"kind": "keepAlive", "on": on}));
}

fn answers() -> std::sync::MutexGuard<'static, HashMap<u64, Option<String>>> {
    static ANSWERS: OnceLock<Mutex<HashMap<u64, Option<String>>>> = OnceLock::new();
    ANSWERS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// Asks the app and waits for its answer (`answer`); None when the user
/// cancelled. The device's connection keeps running meanwhile.
static NEXT: AtomicU64 = AtomicU64::new(1);

async fn question(mut event: Value) -> Option<String> {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    event["id"] = json!(id);
    emit(event);
    loop {
        if let Some(answer) = answers().remove(&id) {
            return answer;
        }
        rt::time::sleep(Duration::from_millis(100)).await;
    }
}

/// The user's answer to question `id` (from any thread).
pub fn answer(id: u64, value: Option<String>) {
    answers().insert(id, value);
}

/// One of `options`, or None.
pub async fn ask(title: &str, message: &str, options: &[String]) -> Option<String> {
    question(json!({"kind": "ask", "title": title, "message": message, "options": options})).await
}

/// A verification code, or the value of another way to get one.
async fn ask_code(prompt: CodePrompt) -> Option<String> {
    let ways: Vec<Value> = prompt.options.iter().map(|(value, label)| json!({"value": value, "label": label})).collect();
    question(json!({"kind": "code", "message": prompt.message, "ways": ways})).await
}

/// Opens `url` with iOS once the user taps `label` (another app's URL
/// scheme); whether it was opened.
pub async fn open_url(message: &str, label: &str, url: &str) -> bool {
    question(json!({"kind": "open", "message": message, "label": label, "url": url})).await.as_deref() == Some("opened")
}

static CANCEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The running operation stops itself on a cancel, finishing what it holds
/// (a JIT session detaches the debugger, a log recording keeps its file),
/// instead of being dropped.
static STOPS_ITSELF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the user asked the running operation to stop.
pub fn cancelled() -> bool {
    CANCEL.load(Ordering::SeqCst)
}

pub fn stops_itself(on: bool) {
    STOPS_ITSELF.store(on, Ordering::SeqCst);
}

/// What a JIT session reports to Selo and asks it.
pub fn jit_host<'a>(progress: &'a dyn Fn(String), serving: &'a dyn Fn(bool)) -> crate::device::jit::Host<'a> {
    crate::device::jit::Host { progress, serving, cancelled: &cancelled }
}

/// A JIT session starts or stops serving: it stops itself meanwhile, and
/// Selo keeps itself running.
pub fn serving(on: bool) {
    stops_itself(on);
    keep_alive(on);
}

/// Stops the running operation (from any thread): it ends with
/// "Cancelled." at its next step; what the device already did stays done.
pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// Operations that only read Selo's own files: they run at once, beside a
/// task that holds the device.
pub fn is_local(op: &str) -> bool {
    ["account", "apps", "peek", "storage", "exportPairing", "backups", "deleteBackup", "logs", "deleteLog", "makeSource"].contains(&op)
}

/// Runs one operation (`request["op"]`): {"ok": true, "value": …} or
/// {"ok": false, "error": "…"}.
pub fn call(request: &Value) -> Value {
    let op = request["op"].as_str().unwrap_or_default();
    if !is_local(op) {
        CANCEL.store(false, Ordering::SeqCst);
        stops_itself(false);
    }
    // On the heap: every operation's state together is large for the
    // stack of the app's threads (512 KB).
    let result = setup().and_then(|_| rt::block_on(Box::pin(async {
        let cancelled = async {
            while !CANCEL.load(Ordering::SeqCst) || is_local(op) || STOPS_ITSELF.load(Ordering::SeqCst) {
                rt::time::sleep(Duration::from_millis(200)).await;
            }
        };
        tokio::select! {
            result = Box::pin(run(op, request)) => result,
            () = cancelled => Err("Cancelled.".to_string()),
        }
    })));
    match result {
        Ok(value) => json!({"ok": true, "value": value}),
        Err(error) => {
            logf!("{op}: {error}");
            json!({"ok": false, "error": error})
        }
    }
}

fn text<'a>(request: &'a Value, key: &str) -> Result<&'a str, String> {
    request[key].as_str().ok_or_else(|| format!("Selo asked without {key}."))
}

async fn run(op: &str, r: &Value) -> Result<Value, String> {
    match op {
        "device" => device().await,
        "account" => account(),
        "signIn" => sign_in(text(r, "email")?, text(r, "password")?).await,
        "signOut" => sign_out(),
        "switchAccount" => switch_account(text(r, "email")?),
        "forgetAccount" => forget_account(text(r, "email")?),
        "chooseTeam" => choose_team().await,
        "certificates" => certificates().await,
        "revokeCertificate" => revoke_certificate(text(r, "serial")?).await,
        "exportCertificate" => export_certificate(text(r, "folder")?).await,
        "importCertificate" => import_certificate(text(r, "path")?, text(r, "password")?).await,
        "appIds" => app_ids().await,
        "apps" => apps::list(),
        "peek" => apps::peek(text(r, "path")?),
        "install" => apps::install(text(r, "path")?, apps::Options::from_request(r), None).await,
        "installVersion" => apps::install_version(text(r, "key")?, text(r, "source")?, text(r, "channel")?).await,
        "refresh" => apps::refresh(r["bundleId"].as_str()).await,
        "update" => apps::update(text(r, "bundleId")?).await,
        "delete" => apps::delete(text(r, "bundleId")?).await,
        "pair" => pair().await,
        "storage" => apps::storage(),
        "deviceApps" => apps::device_apps().await,
        "makeSource" => {
            let ids: Vec<String> = r["bundleIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
            store::make_source(text(r, "name")?, r["identifier"].as_str().unwrap_or(""), text(r, "url")?, &ids, text(r, "folder")?)
        }
        "adopt" => apps::adopt(text(r, "bundleId")?).await,
        "backup" => data::backup(text(r, "bundleId")?).await,
        "restore" => data::restore(text(r, "bundleId")?, text(r, "path")?).await,
        "backups" => data::backups(),
        "deleteBackup" => data::delete_backup(text(r, "name")?),
        "crashLogs" => data::crash_logs().await,
        "crashLog" => data::crash_log(text(r, "path")?).await,
        "deleteCrashLog" => data::delete_crash_log(text(r, "path")?).await,
        "recordLog" => data::record_log(r["filter"].as_str().unwrap_or("")).await,
        "logs" => data::logs(),
        "deleteLog" => data::delete_log(text(r, "name")?),
        "clearCache" => apps::clear_cache(),
        "exportPairing" => export_pairing(text(r, "folder")?),
        "jit" => apps::jit(text(r, "bundleId")?).await,
        "jitPid" => apps::jit_pid(text(r, "bundleId")?, r["pid"].as_u64(), r["scriptName"].as_str(),
                                  r["scriptData"].as_str()).await,
        "checkSelo" => apps::check_selo().await,
        "updateSelo" => apps::update_selo().await,
        "givePairing" => apps::give_pairing(text(r, "bundleId")?).await,
        "giveCertificate" => apps::give_certificate().await,
        "catalog" => store::catalog(r["reload"].as_bool() == Some(true)).await,
        "addSource" => store::add_source(text(r, "url")?).await,
        "removeSource" => store::remove_source(text(r, "url")?),
        _ => Err(format!("Selo's core does not know \"{op}\".")),
    }
}

// --- device -------------------------------------------------------------

/// The delivered pairing record.
fn record() -> Result<PairingRecord, String> {
    let path = setup()?.documents.join("Pairing.plist");
    std::fs::read(path).ok().and_then(|bytes| PairingRecord::from_bytes(&bytes)).ok_or_else(|| NO_PAIRING.to_string())
}

/// A connection to the device through LocalDevVPN within 45 s.
async fn open_session(record: &PairingRecord) -> Result<Session, String> {
    session::route().await?;
    match rt::time::timeout(Duration::from_secs(45), Session::open(record)).await {
        Ok(result) => result.map_err(|e| e.to_string()),
        Err(_) => Err(session::NO_ROUTE.into()),
    }
}

async fn device() -> Result<Value, String> {
    let record = record()?;
    let check = async {
        let s = open_session(&record).await?;
        let developer_mode = services::developer_mode(&s).await.ok().flatten();
        let text = |key: &str, fallback: &str| {
            s.properties.get(key).and_then(plist::Value::as_string).unwrap_or(fallback).to_string()
        };
        Ok::<_, String>(json!({
            "name": text("DeviceName", &record.peer.name),
            "model": text("ProductType", &record.peer.model),
            "version": text("OSVersion", ""),
            "developerMode": developer_mode,
        }))
    };
    rt::time::timeout(Duration::from_secs(60), check).await.map_err(|_| session::NO_ROUTE.to_string())?
}

/// The pairing file (its RemotePairing keys, as other tools import it),
/// written into `folder` for the share sheet.
fn export_pairing(folder: &str) -> Result<Value, String> {
    let path = PathBuf::from(folder).join("Selo-Pairing.plist");
    std::fs::write(&path, record()?.to_remote_only_xml()).map_err(|e| e.to_string())?;
    Ok(json!({"path": path}))
}

/// Pairs this device again from Selo (025, untested on device): the pairable
/// host is announced with the system's Bonjour; the user taps "Pair with
/// Selo" in Settings › Developer Mode and types the code Selo shows (and
/// posts as a notification). The record replaces Documents/Pairing.plist.
async fn pair() -> Result<Value, String> {
    use crate::pairing::flow::{self, Announce, Event};
    let documents = setup()?.documents.clone();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    keep_alive(true);
    let (result, ()) = tokio::join!(flow::run(tx, Announce::System), async {
        while let Some(event) = rx.recv().await {
            match event {
                Event::Waiting => step("Open Settings › Privacy & Security › Developer Mode and tap Pair with Selo. \
                                        Leave Selo in the background."),
                Event::Code { code } => {
                    let spaced = format!("{} {}", &code[..3], &code[3..]);
                    emit(json!({"kind": "notify", "title": format!("Pairing code {spaced}"),
                                "body": format!("Type {spaced} in Settings to pair with Selo.")}));
                    step(format!("Type {spaced} in Settings."));
                }
                Event::WrongCode { attempts_left } => step(format!("Wrong code; {attempts_left} tries left. Tap Pair with Selo again.")),
                Event::Paired { name } => step(format!("Paired with {name}.")),
            }
        }
    });
    keep_alive(false);
    let record = result?;
    std::fs::write(documents.join("Pairing.plist"), record.to_xml()).map_err(|e| e.to_string())?;
    Ok(json!(format!("Paired with {}. Selo uses the new pairing from now on.", record.peer.name)))
}

// --- Apple ID -----------------------------------------------------------

/// The team that signs, as saved at sign-in.
#[derive(Clone, Serialize, Deserialize)]
struct SavedTeam {
    id: String,
    name: String,
    free: bool,
}

fn saved_team() -> Option<Team> {
    let t: SavedTeam = serde_json::from_slice(&std::fs::read(state::path("team.json")).ok()?).ok()?;
    Some(Team { id: t.id, name: t.name, free: t.free })
}

fn save_team(team: &Team) -> Result<(), String> {
    let t = SavedTeam { id: team.id.clone(), name: team.name.clone(), free: team.free };
    state::write_private(&state::path("team.json"), &serde_json::to_vec(&t).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

/// What Settings shows without asking anyone: the Apple ID and team, and
/// the other Apple IDs Selo keeps.
fn account() -> Result<Value, String> {
    let account = Account::load();
    let team = saved_team();
    let others: Vec<Value> = saved_accounts().into_iter().map(|(email, team)| json!({
        "email": email, "team": team.map(|t| json!({"id": t.id, "name": t.name, "free": t.free})),
    })).collect();
    Ok(json!({
        "signedIn": account.is_some(),
        "email": account.map(|a| a.email),
        "team": team.map(|t| json!({"id": t.id, "name": t.name, "free": t.free})),
        "others": others,
    }))
}

// --- several Apple IDs (033) ------------------------------------------------

/// What one Apple ID keeps: its session, team and signing key. The one in
/// use keeps them in Selo's folder, each other one in accounts/<email>/.
const ACCOUNT_FILES: [&str; 3] = ["account.plist", "team.json", "signing-key.der"];

fn saved_dir(email: &str) -> PathBuf {
    state::path("accounts").join(email.replace('/', "_"))
}

/// The Apple IDs kept aside, with their teams.
fn saved_accounts() -> Vec<(String, Option<Team>)> {
    let mut out: Vec<(String, Option<Team>)> = std::fs::read_dir(state::path("accounts")).into_iter().flatten().flatten()
        .filter_map(|e| {
            let account = plist::from_file::<_, plist::Value>(e.path().join("account.plist")).ok()?;
            let email = account.as_dictionary()?.get("email")?.as_string()?.to_string();
            let team = std::fs::read(e.path().join("team.json")).ok()
                .and_then(|b| serde_json::from_slice::<SavedTeam>(&b).ok())
                .map(|t| Team { id: t.id, name: t.name, free: t.free });
            Some((email, team))
        }).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The teams of every Apple ID Selo keeps, the one in use first.
pub fn account_teams() -> Vec<String> {
    saved_team().into_iter().chain(saved_accounts().into_iter().filter_map(|(_, t)| t)).map(|t| t.id).collect()
}

/// The saved Apple IDs signing for `teams` (other than the one in use).
pub fn accounts_for(teams: &[String]) -> Vec<(String, String)> {
    saved_accounts().into_iter().filter_map(|(email, t)| t.filter(|t| teams.contains(&t.id)).map(|t| (email, t.id))).collect()
}

/// Moves the Apple ID in use aside (nothing when none is).
fn put_aside() -> Result<(), String> {
    let Some(account) = Account::load() else { return Ok(()) };
    let dir = saved_dir(&account.email);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for name in ACCOUNT_FILES {
        if state::path(name).exists() {
            std::fs::rename(state::path(name), dir.join(name)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// The saved Apple ID `email` becomes the one in use; the one in use is put
/// aside.
fn take_up(email: &str) -> Result<(), String> {
    let dir = saved_dir(email);
    if !dir.join("account.plist").exists() {
        return Err(format!("Selo keeps no Apple ID {email}."));
    }
    put_aside()?;
    for name in ACCOUNT_FILES {
        if dir.join(name).exists() {
            std::fs::rename(dir.join(name), state::path(name)).map_err(|e| e.to_string())?;
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    logf!("apple: now signing as {email}");
    Ok(())
}

/// Another Apple ID in use for a while (refreshing its apps); the one in
/// use before comes back when this is dropped, however the work ended.
pub struct Borrowed(Option<String>);

impl Drop for Borrowed {
    fn drop(&mut self) {
        if let Some(email) = &self.0 {
            if let Err(e) = take_up(email) {
                logf!("apple: {email} could not be taken up again: {e}");
            }
        }
    }
}

pub fn borrow(email: &str) -> Result<Borrowed, String> {
    let before = Account::load().map(|a| a.email);
    take_up(email)?;
    Ok(Borrowed(before))
}

fn switch_account(email: &str) -> Result<Value, String> {
    take_up(email)?;
    account()
}

/// Forgets a saved Apple ID (its session and signing key).
fn forget_account(email: &str) -> Result<Value, String> {
    std::fs::remove_dir_all(saved_dir(email)).map_err(|_| format!("Selo keeps no Apple ID {email}."))?;
    logf!("apple: forgot {email} at the user's request");
    account()
}

/// The saved session, refreshed when its token is old. A failure keeps the
/// account: it says what failed.
async fn apple() -> Result<(GrandSlam, Account), String> {
    if Account::load().is_none() {
        return Err(NOT_SIGNED_IN.into());
    }
    gsa::resume().await.map_err(|e| format!("Apple did not accept the saved sign-in ({e}). Try again, or sign in again in Settings."))
}

fn team() -> Result<Team, String> {
    saved_team().ok_or_else(|| NOT_SIGNED_IN.to_string())
}

/// Signs in; the Apple ID in use (if another) is kept aside, and comes back
/// when this sign-in fails.
async fn sign_in(email: &str, password: &str) -> Result<Value, String> {
    step("Signing in to Apple");
    let ask: Box<gsa::CodeAsker> = Box::new(|prompt| Box::pin(ask_code(prompt)));
    let status = |text: String| step(text);
    let before = Account::load().map(|a| a.email);
    put_aside()?;
    let (gs, account) = match gsa::login(email.trim(), password, ask.as_ref(), &status).await {
        Ok(signed) => signed,
        Err(e) => {
            if let Some(before) = before {
                take_up(&before)?;
            }
            return Err(e.to_string());
        }
    };
    account.save().map_err(|e| format!("Signed in, but the session could not be saved: {e}"))?;
    // The same Apple ID again: its signing key and team come back.
    let dir = saved_dir(&account.email);
    for name in ["team.json", "signing-key.der"] {
        if dir.join(name).exists() && !state::path(name).exists() {
            let _ = std::fs::rename(dir.join(name), state::path(name));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    let team = pick_team(&gs, &account).await?;
    adopt_delivered(&gs, &account, &team).await;
    account_after(&account, &team)
}

fn account_after(account: &Account, team: &Team) -> Result<Value, String> {
    Ok(json!({"signedIn": true, "email": account.email,
              "team": {"id": team.id, "name": team.name, "free": team.free}}))
}

/// The only team, or the one the user picks.
async fn pick_team(gs: &GrandSlam, account: &Account) -> Result<Team, String> {
    step("Loading your teams");
    let teams = Portal { gs, account }.teams().await.map_err(|e| e.to_string())?;
    let team = match teams.len() {
        0 => return Err("This Apple ID has no developer team.".into()),
        1 => teams[0].clone(),
        _ => {
            let labels: Vec<String> = teams.iter()
                .map(|t| format!("{} ({})", t.name, if t.free { "free" } else { "paid" })).collect();
            let pick = ask("Team", "Which team signs your apps?", &labels).await.ok_or("Cancelled.")?;
            teams.into_iter().zip(&labels).find(|(_, l)| **l == pick).map(|(t, _)| t).ok_or("Cancelled.")?
        }
    };
    save_team(&team)?;
    Ok(team)
}

async fn choose_team() -> Result<Value, String> {
    let (gs, account) = apple().await?;
    let team = pick_team(&gs, &account).await?;
    adopt_delivered(&gs, &account, &team).await;
    account_after(&account, &team)
}

fn sign_out() -> Result<Value, String> {
    for name in ["account.plist", "team.json"] {
        let _ = std::fs::remove_file(state::path(name));
    }
    logf!("apple: signed out by the user");
    account()
}

/// The certificate the installer delivered (Documents/Certificate.p12)
/// becomes the one Selo signs with while this team lists it, so Selo never
/// asks Apple for another. Only when Selo has no key of its own yet.
async fn adopt_delivered(gs: &GrandSlam, account: &Account, team: &Team) {
    if state::path("signing-key.der").exists() {
        return;
    }
    let Ok(documents) = setup().map(|s| &s.documents) else { return };
    let (Ok(p12), Ok(password)) = (std::fs::read(documents.join("Certificate.p12")),
                                   std::fs::read_to_string(documents.join("Certificate.password"))) else { return };
    let opened = crate::sign::p12::open(&p12, password.trim());
    let Ok((cert, key)) = opened else { return };
    step("Checking the installer's certificate");
    match (Portal { gs, account }).adopt(&team.id, &cert, &key).await {
        Ok(serial) => logf!("apple: signing with the delivered certificate {serial}"),
        Err(e) => logf!("apple: the delivered certificate is not usable here ({e})"),
    }
}

// --- certificates and App IDs ---------------------------------------------

/// The signing certificate: Selo's own (made when there is none). When the
/// team has no room for another, the user picks one to revoke: nothing is
/// revoked without asking.
pub async fn signing_cert(portal: &Portal<'_>, team: &str) -> Result<portal::DevCert, String> {
    match portal.certificate(team).await {
        Err(e) if e.code == portal::CERTS_FULL => {
            let certs = portal.certificate_list(team).await.map_err(|e| e.to_string())?;
            let labels: Vec<String> = certs.iter().map(|c| {
                let until = if c.expires > 0 { format!(", until {}", apps::date(c.expires)) } else { String::new() };
                format!("Revoke {}{until} ({})", c.name, &c.serial[c.serial.len().saturating_sub(6)..])
            }).collect();
            let message = format!("Your Apple ID already has {} development certificates, the most Apple allows. \
                                   Revoke one so Selo can make its own? Apps signed with it stop opening until they \
                                   are installed again. To share a certificate with another device instead, export \
                                   it there and import it here (Settings › Certificates).", certs.len());
            let pick = ask("No room for a certificate", &message, &labels).await;
            let Some(index) = pick.and_then(|p| labels.iter().position(|l| *l == p)) else {
                return Err("Cancelled: no certificate was revoked.".into());
            };
            logf!("certificates: revoking {} ({})", certs[index].serial, certs[index].name);
            portal.revoke(team, &certs[index].serial).await.map_err(|e| e.to_string())?;
            portal.certificate(team).await.map_err(|e| e.to_string())
        }
        other => other.map_err(|e| e.to_string()),
    }
}

async fn certificates() -> Result<Value, String> {
    let (gs, account) = apple().await?;
    let team = team()?;
    let list = Portal { gs: &gs, account: &account }.certificate_list(&team.id).await.map_err(|e| e.to_string())?;
    Ok(Value::Array(list.into_iter().map(|c| json!({
        "serial": c.serial, "name": c.name, "expires": c.expires, "current": c.current,
    })).collect()))
}

async fn revoke_certificate(serial: &str) -> Result<Value, String> {
    let (gs, account) = apple().await?;
    let team = team()?;
    step("Revoking the certificate");
    Portal { gs: &gs, account: &account }.revoke(&team.id, serial).await.map_err(|e| e.to_string())?;
    logf!("certificates: revoked {serial} at the user's request");
    Ok(json!("Revoked. Apps signed with it stop opening until they are installed again."))
}

/// A .p12 of the signing certificate with a new password, written into
/// `folder` for the share sheet.
async fn export_certificate(folder: &str) -> Result<Value, String> {
    let (gs, account) = apple().await?;
    let team = team()?;
    step("Loading the signing certificate");
    let cert = signing_cert(&Portal { gs: &gs, account: &account }, &team.id).await?;
    let password = apps::p12_password();
    let p12 = crate::sign::p12::pkcs12(&cert.der, &cert.key, &password, "Selo")?;
    let path = PathBuf::from(folder).join("Selo-Certificate.p12");
    std::fs::write(&path, p12).map_err(|e| e.to_string())?;
    Ok(json!({"path": path, "password": password}))
}

/// A .p12 exported where the same Apple ID signs with it (another device):
/// both sign with one certificate then, and neither revokes the other's.
async fn import_certificate(path: &str, password: &str) -> Result<Value, String> {
    let bytes = std::fs::read(path).map_err(|_| "That file cannot be read.".to_string())?;
    let (cert, key) = crate::sign::p12::open(&bytes, password)?;
    let (gs, account) = apple().await?;
    let team = team()?;
    step("Checking the certificate with Apple");
    let serial = Portal { gs: &gs, account: &account }.adopt(&team.id, &cert, &key).await.map_err(|e| e.to_string())?;
    logf!("certificates: imported {serial}");
    Ok(json!("Selo signs with this certificate now. Apps signed with another one are signed again at their next refresh."))
}

/// The team's App IDs: each one's end, the app on the device under it, and
/// how many a free team has left.
async fn app_ids() -> Result<Value, String> {
    let (gs, account) = apple().await?;
    let team = team()?;
    let ids = Portal { gs: &gs, account: &account }.app_ids(&team.id).await.map_err(|e| e.to_string())?;
    let on_device = match record() {
        Ok(record) => match open_session(&record).await {
            Ok(s) => apps::device_ids(&s).await.ok(),
            Err(_) => None,
        },
        Err(_) => None,
    };
    let list: Vec<Value> = ids.iter().map(|a| json!({
        "identifier": a.identifier, "name": a.name, "expires": a.expires,
        "onDevice": on_device.as_ref().map(|d| d.contains(&a.identifier)),
    })).collect();
    Ok(json!({"list": list, "free": team.free, "max": portal::FREE_APP_IDS,
              "left": portal::FREE_APP_IDS.saturating_sub(ids.len())}))
}

// --- jobs on the device -----------------------------------------------------

/// What an install, refresh or JIT needs: the device, Apple and the team.
pub struct Job {
    pub session: Session,
    pub record: PairingRecord,
    pub gs: GrandSlam,
    pub account: Account,
    pub team: Team,
    pub udid: String,
    pub device_name: String,
}

impl Job {
    pub fn portal(&self) -> Portal<'_> {
        Portal { gs: &self.gs, account: &self.account }
    }
}

async fn session_checked(record: &PairingRecord) -> Result<Session, String> {
    step("Connecting to the device");
    let session = open_session(record).await?;
    if services::developer_mode(&session).await.ok().flatten() == Some(false) {
        return Err(DEVMODE_OFF.into());
    }
    Ok(session)
}

pub async fn job() -> Result<Job, String> {
    let record = record()?;
    let session = session_checked(&record).await?;
    step("Checking your Apple ID");
    let (gs, account) = apple().await?;
    let team = team()?;
    let udid = if session.udid.is_empty() { record.peer.udid.clone() } else { session.udid.clone() };
    if udid.is_empty() {
        return Err("This device's identifier is unknown: run the installer line again to pair anew.".into());
    }
    let device_name = session.properties.get("DeviceName").and_then(plist::Value::as_string)
        .unwrap_or(&record.peer.name).to_string();
    Ok(Job { session, record, gs, account, team, udid, device_name })
}

/// The device alone (no Apple ID needed).
pub async fn device_session() -> Result<(Session, PairingRecord), String> {
    let record = record()?;
    Ok((session_checked(&record).await?, record))
}

/// Selo as installed, for its own entry in the list of apps.
pub fn selo() -> Result<(String, String, u64), String> {
    let s = setup()?;
    Ok((s.self_id.clone(), s.self_version.clone(), s.self_expires))
}

