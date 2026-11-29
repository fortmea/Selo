//! selo-install: Selo's installer for rootshell. One run, in order: Wi-Fi
//! and LocalDevVPN, pairing (the saved one while it works), Apple ID (the
//! saved session while Apple accepts it), team, then Selo downloaded,
//! signed with the user's certificate, installed, and handed the pairing
//! file and the certificate. Run again, it reinstalls Selo (the rescue).
//! Derived from BariStore (MIT, https://github.com/barismd/BariStore).

mod install;
mod ui;

use std::cell::RefCell;
use std::process::ExitCode;
use std::time::Duration;

use selo_core::apple::gsa::{self, Account, CodePrompt, GrandSlam};
use selo_core::apple::portal::{Portal, Team};
use selo_core::device::{services, session::{self, Session}};
use selo_core::pairing::{flow, record::PairingRecord};
use selo_core::rootshell::osc::{say, style, BOLD, GREEN};
use selo_core::{logf, mdns, rootshell, rt, state};

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOCATOR: rootshell::Nudging = rootshell::Nudging;

fn main() -> ExitCode {
    let _ = rootshell::files::make_dirs(&state::home());
    // A panic ends the program (WebAssembly cannot unwind): its words go to
    // the log first.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        logf!("crash: {info}");
        default_hook(info);
    }));
    session::note_wifi();
    match rt::block_on(run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            logf!("failed: {message}");
            say("");
            ui::step("Selo was not installed.");
            ui::text(&message);
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    ui::step(&format!("Selo installer {}", env!("CARGO_PKG_VERSION")));
    ui::hint("Keep rootshell in front until the end.");
    ui::step("Checking Wi-Fi and LocalDevVPN");
    session::route().await?;
    let (record, session) = connect().await?;
    if services::developer_mode(&session).await.ok().flatten() == Some(false) {
        return Err("Developer Mode is off. Turn it on in Settings › Privacy & Security › Developer Mode \
                    (the device restarts), then paste the install line again.".into());
    }
    let (gs, account) = apple().await?;
    let team = team(&gs, &account).await?;

    ui::step("Downloading Selo");
    let shown = Progress::default();
    let package = install::download_selo(&|done, total| {
        shown.show("Downloaded", (done * 100 / total.max(1)) as u32);
    }).await?;

    ui::step("Installing Selo");
    let udid = if session.udid.is_empty() { record.peer.udid.clone() } else { session.udid.clone() };
    let device_name = session.properties.get("DeviceName").and_then(plist::Value::as_string)
        .unwrap_or(&record.peer.name).to_string();
    let job = install::Job { gs: &gs, account: &account, team: &team, udid: &udid, device_name: &device_name,
                             session: &session };
    let shown = Progress::default();
    let installed = install::install_selo(&job, &package, &|stage, pct| shown.show(stage, pct)).await?;

    ui::step("Handing Selo its files");
    let files = install::delivery(&record, &installed.cert.der, &installed.cert.key)?;
    install::deliver(&session, &installed.id, &files).await?;

    say("");
    say(&style(GREEN, &style(BOLD, "Selo is installed.")));
    if installed.expires > 0 {
        let days = installed.expires.saturating_sub(now()) / 86_400;
        ui::text(&format!("It works for {days} more days; Selo renews itself, and this line reinstalls it."));
    }
    if installed.first {
        ui::text("Before opening it, trust your Apple ID in Settings › General › VPN & Device Management.");
    }
    Ok(())
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Progress lines: a new line when the stage changes or every 25%, so the
/// terminal does not fill up.
#[derive(Default)]
struct Progress(RefCell<Option<(String, u32)>>);

impl Progress {
    fn show(&self, stage: &str, pct: u32) {
        let mut last = self.0.borrow_mut();
        let due = match last.as_ref() {
            Some((s, p)) => s != stage || (pct >= p + 25 || (pct == 100 && *p < 100)),
            None => true,
        };
        if due {
            ui::hint(&format!("{stage} {pct}%"));
            *last = Some((stage.to_string(), pct / 25 * 25));
        }
    }
}

/// The device's session: through the saved pairing while the device still
/// accepts it, else after pairing again.
async fn connect() -> Result<(PairingRecord, Session), String> {
    if let Some(record) = flow::load_record() {
        ui::step("Connecting to the device");
        match open(&record).await {
            Ok(session) => return Ok((record, session)),
            Err(e) => {
                logf!("connect: the saved pairing did not work: {e}");
                ui::hint("The saved pairing no longer works: pairing again.");
            }
        }
    }
    let record = pair().await?;
    ui::step("Connecting to the device");
    let session = open(&record).await?;
    Ok((record, session))
}

/// A session within 45 s (on mobile data LocalDevVPN can take a connection
/// and then never answer).
async fn open(record: &PairingRecord) -> Result<Session, String> {
    match rt::time::timeout(Duration::from_secs(45), Session::open(record)).await {
        Ok(result) => result.map_err(|e| e.to_string()),
        Err(_) => Err(session::NO_ROUTE.into()),
    }
}

/// iOS asks whether rootshell may use the local network only while it is
/// in front, and pairing's announcement is its first local-network send:
/// a question to the mDNS group makes iOS ask now (BariStore 1.2.3, its
/// issue #10). Refused, the user is told where to allow it.
fn local_network_first() {
    match mdns::local_network() {
        Ok(()) => return,
        Err(e) if mdns::refused(&e) => logf!("pair: no Local Network access yet ({e})"),
        Err(e) => {
            logf!("pair: the local network check failed ({e})");
            return;
        }
    }
    ui::text("Pairing needs the local network: tap Allow when rootshell asks. Not asked? Turn it on in \
              Settings › Privacy & Security › Local Network › rootshell.");
    let _ = ui::ask("Then press Return.");
    match mdns::local_network() {
        Ok(()) => logf!("pair: Local Network allowed"),
        Err(e) => {
            logf!("pair: still no Local Network access ({e})");
            ui::hint("Still off: pairing cannot work.");
        }
    }
}

async fn pair() -> Result<PairingRecord, String> {
    ui::step("Pairing with this device");
    local_network_first();
    ui::hint("While you are in Settings, rootshell must keep running: Location Diary Mode on, and Location \
              access for rootshell set to While Using the App.");
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let watcher = rt::spawn(async move {
        while let Some(event) = rx.recv().await {
            match event {
                flow::Event::Waiting => {
                    ui::text("1. Open Settings › Privacy & Security › Developer Mode.");
                    ui::text(&format!("2. At the bottom, tap Pair with {} and enter your passcode.", flow::DISPLAY_NAME));
                    ui::text("3. Type the code shown here (it comes as a notification too).");
                    ui::hint("No Developer Mode in Privacy & Security? It appears now that Selo offers a pairing: \
                              close Settings (swipe it away) and open it again, then scroll to the bottom. Turn it \
                              on: the device restarts. Turn it on again when asked, and paste the install line \
                              again.");
                }
                flow::Event::Code { code } => {
                    say("");
                    say(&style(BOLD, &format!("    {}  {}", &code[..3], &code[3..])));
                    say("");
                }
                flow::Event::WrongCode { attempts_left } => {
                    ui::hint(&format!("Wrong code. Tap Pair with {} again for a new one ({attempts_left} tries left).",
                                      flow::DISPLAY_NAME));
                }
                flow::Event::Paired { name } => ui::text(&format!("Paired with {name}.")),
            }
        }
    });
    let result = flow::run(tx, flow::Announce::Raw).await;
    watcher.abort();
    result
}

/// The saved Apple session while Apple accepts it, else a sign-in; the
/// user may pick another Apple ID (the saved one is replaced only when
/// that sign-in works).
async fn apple() -> Result<(GrandSlam, Account), String> {
    ui::step("Apple ID");
    if let Some(saved) = Account::load() {
        let accounts = [saved.email.clone(), "Another Apple ID".to_string()];
        if ui::choose("Sign Selo with:", &accounts).ok_or("Cancelled.")? == 0 {
            match gsa::resume().await {
                Ok(pair) => return Ok(pair),
                Err(e) => {
                    logf!("apple: saved session unusable: {e}");
                    ui::hint("Apple asks to sign in again.");
                }
            }
        }
    }
    ui::hint("Your password goes to Apple only; Selo never keeps it.");
    let email = ui::ask("Email:").ok_or("Cancelled.")?;
    let password = ui::ask_secret("Password:").ok_or("Cancelled.")?;
    let ask: Box<gsa::CodeAsker> = Box::new(|prompt: CodePrompt| Box::pin(async move { ask_code(prompt) }));
    let status = |text: String| ui::hint(&text);
    let (gs, account) = gsa::login(&email, &password, ask.as_ref(), &status).await.map_err(|e| e.to_string())?;
    account.save().map_err(|e| format!("Signed in, but the session could not be saved: {e}"))?;
    Ok((gs, account))
}

/// A verification code, or the number of another way to get one.
fn ask_code(prompt: CodePrompt) -> Option<String> {
    ui::text(&prompt.message);
    for (i, (_, label)) in prompt.options.iter().enumerate() {
        ui::text(&format!("{}. {label}", i + 1));
    }
    let question = if prompt.options.is_empty() { "Code:" } else { "Code, or a number:" };
    let answer = ui::ask(question)?;
    Some(match ui::parse_choice(&answer, prompt.options.len()) {
        Some(i) if answer.trim().len() < 3 => prompt.options[i].0.clone(),
        _ => answer.replace(' ', ""),
    })
}

/// The team that signs Selo: the one saved by an earlier run while Apple
/// still lists it, the only one, or the user's choice.
async fn team(gs: &GrandSlam, account: &Account) -> Result<Team, String> {
    let teams = Portal { gs, account }.teams().await.map_err(|e| e.to_string())?;
    let saved = std::fs::read_to_string(state::path("team")).unwrap_or_default();
    let team = match teams.iter().find(|t| t.id == saved.trim()) {
        Some(t) => t.clone(),
        None if teams.len() == 1 => teams[0].clone(),
        None if teams.is_empty() => return Err("This Apple ID has no developer team.".into()),
        None => {
            let labels: Vec<String> = teams.iter()
                .map(|t| format!("{} ({})", t.name, if t.free { "free" } else { "paid" })).collect();
            teams[ui::choose("Which team signs Selo?", &labels).ok_or("Cancelled.")?].clone()
        }
    };
    state::write_private(&state::path("team"), team.id.as_bytes()).map_err(|e| e.to_string())?;
    Ok(team)
}
