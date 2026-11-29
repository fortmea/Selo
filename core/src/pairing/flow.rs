// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! One pairing run in rootshell: announce the pairable host over mDNS
//! (`crate::mdns`) and wait for Settings to connect. The code is made when
//! the device asks for it (after "Pair with Selo" and the passcode), as
//! Open Minis did: it goes out as a notification, which the user sees over
//! Settings (rootshell posts it in the background too, with its Terminal
//! Notifications on), and shows on the page. Up to three tries, each with a
//! new code.
//! rootshell keeps running in the background while its Location Diary Mode
//! is on.

use std::time::{Duration, Instant};
use tokio::sync::mpsc;

use super::host::{self, PairError, PairableHost};
use super::record::{HostIdentity, PairingRecord};
use crate::net::TcpListener;
use crate::rootshell::osc;
use crate::{logf, mdns, rt, state};

pub const DISPLAY_NAME: &str = "Selo";
const TRIES: u32 = 3;
const WAIT_FOR_DEVICE: Duration = Duration::from_secs(10 * 60);
const WAIT_FOR_CODE: Duration = Duration::from_secs(5 * 60);
/// How often the announcement goes out again while pairing waits.
const ANNOUNCE_EVERY: Duration = Duration::from_secs(20);
/// The announcement refused: rootshell has no Local Network access. iOS
/// asks for it only while rootshell is in front, which pairing is not
/// (BariStore issue #10: "no route", rootshell errno 50); the installer
/// makes iOS ask at its start (main.rs `local_network_first`).
const LOCAL_NETWORK: &str = "rootshell may not use the local network, so Settings cannot find Selo. Turn on \
    Settings › Privacy & Security › Local Network › rootshell, then paste the install line again.";

#[derive(Clone, Debug)]
pub enum Event {
    /// Announced; the user can go to Settings now.
    Waiting,
    /// Settings asks for this code now.
    Code { code: String },
    /// A wrong code: the next try gets a new one.
    WrongCode { attempts_left: u32 },
    Paired { name: String },
}

pub fn record_path() -> std::path::PathBuf {
    state::path("pairing.plist")
}

pub fn load_record() -> Option<PairingRecord> {
    PairingRecord::from_bytes(&std::fs::read(record_path()).ok()?)
}

pub fn new_code() -> String {
    format!("{:06}", rand::random::<u32>() % 1_000_000)
}

/// How the pairable host is announced: rootshell's raw mDNS (the installer:
/// rootshell has the multicast entitlement), or the system's Bonjour (the
/// app: no entitlement; 025, untested on device).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Announce {
    Raw,
    #[cfg(target_vendor = "apple")]
    System,
}

/// What keeps the announcement up until it is dropped.
enum Advertised {
    Raw(mdns::Advert),
    #[cfg(target_vendor = "apple")]
    System { _registration: crate::dnssd::Registration },
}

/// rootshell's raw announcement, with this device's Wi-Fi address.
fn raw_advert(identity: &HostIdentity, port: u16) -> Result<mdns::Advert, String> {
    let (addresses, from) = mdns::own_addresses();
    if addresses.is_empty() {
        return Err("Selo cannot tell this device's Wi-Fi address. Connect to Wi-Fi and paste the install \
                    line again.".into());
    }
    let shown: Vec<String> = addresses.iter().map(|a| std::net::Ipv4Addr::from(*a).to_string()).collect();
    logf!("pair: this device's address {} (from {from})", shown.join(", "));
    let label = format!("selo-{}", &identity.identifier.to_lowercase().replace('-', "")[..8]);
    mdns::Advert::start(mdns::Announcement {
        service: format!("{}.local", host::SERVICE_TYPE), instance: identity.identifier.clone(),
        host: format!("{label}.local"), addresses, port, txt: host::txt_records(identity, DISPLAY_NAME),
    }).map_err(|e| if mdns::refused(&e) {
        logf!("pair: the announcement was refused ({e}): no Local Network access");
        LOCAL_NETWORK.to_string()
    } else {
        format!("cannot announce the pairing host on the network: {e}")
    })
}

impl Advertised {
    /// Raw mDNS is sent again now and then; Bonjour keeps its own.
    fn again(&self) {
        match self {
            Advertised::Raw(advert) => {
                if let Err(e) = advert.announce() {
                    logf!("pair: announcing again failed: {e}");
                }
            }
            #[cfg(target_vendor = "apple")]
            Advertised::System { .. } => {}
        }
    }
}

pub async fn run(events: mpsc::UnboundedSender<Event>, how: Announce) -> Result<PairingRecord, String> {
    let identity = HostIdentity::load_or_create(&state::path("host.plist"))
        .map_err(|e| format!("cannot save the host identity: {e}"))?;
    let port = loop {
        let p = 49200 + rand::random::<u16>() % 12000;
        if p != 62078 && !crate::net::in_use(p) {
            break p;
        }
    };
    let listener = TcpListener::bind(port).map_err(|e| format!("cannot listen for the device: {e}"))?;
    let advert = match how {
        Announce::Raw => Advertised::Raw(raw_advert(&identity, port)?),
        #[cfg(target_vendor = "apple")]
        Announce::System => Advertised::System { _registration: crate::dnssd::Registration::new(&identity.identifier,
            host::SERVICE_TYPE, port, &host::txt_records(&identity, DISPLAY_NAME))? },
    };
    logf!("pair: announced {} on port {port}", identity.identifier);
    let _ = events.send(Event::Waiting);

    let started = Instant::now();
    let mut attempt = 0;
    let mut announced = Instant::now();
    loop {
        let left = WAIT_FOR_DEVICE.checked_sub(started.elapsed())
            .ok_or("Settings did not connect within 10 minutes")?;
        let accepted = rt::time::timeout(Duration::from_secs(3).min(left), listener.accept()).await;
        if announced.elapsed() >= ANNOUNCE_EVERY {
            advert.again();
            announced = Instant::now();
        }
        let Ok(accepted) = accepted else { continue };
        let stream = accepted.map_err(|e| e.to_string())?;
        attempt += 1;
        logf!("pair: connection {attempt}");
        let log = |line: String| logf!("pair: {line}");
        let events_for_code = events.clone();
        let issue = move || async move {
            let code = new_code();
            let spaced = format!("{} {}", &code[..3], &code[3..]);
            if how == Announce::Raw {
                osc::notify(&format!("Pairing code {spaced}"), &format!("Type {spaced} in Settings to pair with {DISPLAY_NAME}."));
            }
            let _ = events_for_code.send(Event::Code { code: code.clone() });
            code
        };
        let conversation = PairableHost::new(stream, &identity, DISPLAY_NAME, &log).accept(issue);
        match rt::time::timeout(WAIT_FOR_CODE, conversation).await {
            Ok(Ok(peer)) => {
                let record = PairingRecord { host: identity.clone(), peer };
                state::write_private(&record_path(), &record.to_xml())
                    .map_err(|e| format!("paired, but the record could not be saved: {e}"))?;
                logf!("pair: paired with {} ({})", record.peer.name, record.peer.model);
                let _ = events.send(Event::Paired { name: record.peer.name.clone() });
                if how == Announce::Raw {
                    osc::notify("Paired", "Go back to rootshell: the installer goes on.");
                }
                drop(advert);
                return Ok(record);
            }
            Ok(Err(PairError::WrongCode)) => {
                logf!("pair: wrong code on try {attempt}");
                let _ = events.send(Event::WrongCode { attempts_left: TRIES.saturating_sub(attempt) });
            }
            Ok(Err(e)) => logf!("pair: try {attempt} ended: {e}"),
            Err(_) => logf!("pair: try {attempt}: no code typed within 5 minutes"),
        }
        if attempt >= TRIES {
            return Err("Pairing failed after three tries".into());
        }
    }
}
