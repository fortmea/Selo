// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! From an IPA to an app on the device, and keeping it there: App IDs (one
//! per app and extension, or another app's when the user picks one), app
//! groups for the apps that need one, profiles, signing, the install, the
//! refresh before a free profile's 7 days end, JIT, and what companion apps
//! are given (the pairing file, the certificate). Selo's record of what it
//! installed is `installed.json` in its private folder.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use plist::{Dictionary, Value};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};

use super::{ask, job, open_url, progress, step, store, Job};
use crate::apple::portal::{AppId, DevCert, FREE_APP_IDS};
use crate::device::{services, session::Session};
use crate::pairing::record::PairingRecord;
use crate::sign::bundle::{self, Ipa, Kind, Plan, Signing};
use crate::sign::codesign::Identity;
use crate::{der, logf, release, rt, state};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Installed {
    /// As installed (usually the original with `.TEAM`).
    pub bundle_id: String,
    pub original_id: String,
    pub name: String,
    pub version: String,
    /// Where the IPA came from (to download it again), and the copy kept.
    pub source_url: String,
    pub ipa_path: String,
    pub team: String,
    /// Unix seconds: when its profiles end.
    pub expires: u64,
    pub installed_at: u64,
    pub remove_extensions: bool,
    /// Increased Memory Limit asked for its App ID (kept on refresh/update).
    #[serde(default)]
    pub increased_memory: bool,
    pub icon_url: String,
    /// The identifier each bundle (dir in the IPA) was installed under, so a
    /// refresh keeps them.
    pub ids: BTreeMap<String, String>,
    /// What the app does with Selo's files (`kind_for`), from the IPA, never
    /// from the identifier it was installed under.
    pub kind: String,
    /// The certificate it was signed with: while Selo signs with it, a
    /// refresh only needs new profiles.
    pub cert_serial: String,
    /// Where in the catalog it came from (app key, source, channel), for
    /// its updates.
    pub store_key: String,
    pub origin: String,
    pub channel: String,
    /// LiveContainer: the certificate it was last given.
    pub lc_cert: String,
    /// What the user changed in it (kept for its refreshes and updates).
    #[serde(default)]
    pub custom: Custom,
}

/// What the user changes in an app as it is signed: its name, identifier
/// and version (empty: the IPA's), the devices it allows (027), tweaks
/// injected (028), entitlements left out of its signature (029).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Custom {
    pub name: String,
    pub bundle_id: String,
    pub version: String,
    /// UISupportedDevices removed: the app installs on any device.
    pub any_device: bool,
    /// Dylibs kept in Selo's tweaks/ folder, put into the app's Frameworks/.
    pub tweaks: Vec<Tweak>,
    pub drop_entitlements: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tweak {
    pub path: String,
    /// Loaded by the app (a tweak), or only there for one (a library).
    pub load: bool,
}

/// Entitlements a free team's profile grants (Xcode's free provisioning);
/// an app asking for others is signed without them.
const FREE_ENTITLEMENTS: [&str; 6] = ["application-identifier", "com.apple.developer.team-identifier", "get-task-allow",
    "keychain-access-groups", "com.apple.security.application-groups", "com.apple.developer.kernel.increased-memory-limit"];

/// Entitlements every signature keeps: without them the app is not the
/// team's.
const REQUIRED_ENTITLEMENTS: [&str; 2] = ["application-identifier", "com.apple.developer.team-identifier"];

/// How an IPA is installed (the install sheet's switches and changes).
#[derive(Clone, Default)]
pub struct Options {
    pub remove_extensions: bool,
    pub increased_memory: bool,
    pub custom: Custom,
}

impl Options {
    /// From the install request: tweaks as the files the user picked (kept
    /// by `keep_tweaks` when the install starts).
    pub fn from_request(r: &Json) -> Options {
        let text = |k: &str| r[k].as_str().unwrap_or("").trim().to_string();
        let list = |k: &str| r[k].as_array().into_iter().flatten().filter_map(Json::as_str).map(str::to_string).collect::<Vec<_>>();
        Options {
            remove_extensions: r["removeExtensions"].as_bool() == Some(true),
            increased_memory: r["increasedMemory"].as_bool() == Some(true),
            custom: Custom {
                name: text("name"), bundle_id: text("customId"), version: text("version"),
                any_device: r["anyDevice"].as_bool() == Some(true),
                tweaks: list("tweaks").into_iter().map(|path| Tweak { path, load: true }).collect(),
                drop_entitlements: list("dropEntitlements"),
            },
        }
    }

    fn of(entry: &Installed) -> Options {
        Options { remove_extensions: entry.remove_extensions, increased_memory: entry.increased_memory, custom: entry.custom.clone() }
    }
}

/// Copies the picked tweaks into Selo's tweaks/ folder (a .deb unpacked
/// into its dylibs), so a full refresh injects them again.
fn keep_tweaks(picked: &[Tweak]) -> Result<Vec<Tweak>, String> {
    if picked.is_empty() {
        return Ok(vec![]);
    }
    let dir = state::path("tweaks").join(uuid::Uuid::new_v4().simple().to_string());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut kept = Vec::new();
    for t in picked {
        let source = Path::new(&t.path);
        let data = std::fs::read(source).map_err(|e| format!("{}: {e}", source.display()))?;
        let name = source.file_name().and_then(|n| n.to_str()).unwrap_or("tweak.dylib");
        let found: Vec<(String, Vec<u8>, bool)> = if name.ends_with(".deb") {
            crate::sign::deb::dylibs(&data)?.into_iter().map(|d| (d.name, d.data, d.tweak)).collect()
        } else {
            vec![(name.to_string(), data, t.load)]
        };
        if found.is_empty() {
            return Err(format!("{name} has no dylib."));
        }
        for (name, data, load) in found {
            if crate::sign::macho::dylibs(&data).is_err() {
                return Err(format!("{name} is not a library for this device."));
            }
            let path = dir.join(&name);
            std::fs::write(&path, data).map_err(|e| e.to_string())?;
            kept.push(Tweak { path: path.to_string_lossy().into(), load });
        }
    }
    Ok(kept)
}

/// The tweaks' folder, once no app uses its files.
fn forget_tweaks(custom: &Custom, list: &[Installed]) {
    for t in &custom.tweaks {
        if !list.iter().any(|e| e.custom.tweaks.iter().any(|o| o.path == t.path)) {
            let _ = std::fs::remove_file(&t.path);
            if let Some(dir) = Path::new(&t.path).parent() {
                let _ = std::fs::remove_dir(dir);
            }
        }
    }
}

/// The user's changes, into the IPA before it is signed.
fn customize(ipa: &mut Ipa, c: &Custom) -> Result<(), String> {
    if !c.name.is_empty() || !c.bundle_id.is_empty() || !c.version.is_empty() || c.any_device {
        ipa.edit_main_info(|info| {
            let mut set = |key: &str, value: &str| {
                if !value.is_empty() {
                    info.insert(key.into(), Value::String(value.into()));
                }
            };
            set("CFBundleDisplayName", &c.name);
            set("CFBundleIdentifier", &c.bundle_id);
            set("CFBundleShortVersionString", &c.version);
            if c.any_device {
                info.remove("UISupportedDevices");
            }
        })?;
    }
    if !c.tweaks.is_empty() {
        let libs = c.tweaks.iter().map(|t| {
            let data = std::fs::read(&t.path).map_err(|_| "A tweak it was installed with is gone: install it again.".to_string())?;
            let name = Path::new(&t.path).file_name().and_then(|n| n.to_str()).unwrap_or("tweak.dylib").to_string();
            Ok((name, data, t.load))
        }).collect::<Result<Vec<_>, String>>()?;
        ipa.inject(&libs)?;
    }
    Ok(())
}

/// Selo itself, as the installer put it on the device.
pub const SELO: &str = "selo";
/// SideStore: reads the pairing file and ALTCertificate.p12.
pub const SIDESTORE: &str = "sidestore";
/// AltStore Classic: the same, its own file names.
pub const ALTSTORE: &str = "altstore";
/// LiveContainer alone: takes the certificate through its URL scheme.
pub const LIVECONTAINER: &str = "livecontainer";
/// LiveContainer with SideStore built in: SideStore's files inside it.
pub const LIVECONTAINER_SIDESTORE: &str = "livecontainer+sidestore";
/// StikDebug: reads the pairing file.
pub const STIKDEBUG: &str = "stikdebug";

/// What an app is, from its original identifier and whether SideStore is
/// built in. Beta builds of the stores read none of these files.
fn kind_for(original_id: &str, sidestore_inside: bool) -> &'static str {
    if original_id.contains(".Beta") {
        ""
    } else if original_id.starts_with("com.SideStore.SideStore") {
        SIDESTORE
    } else if original_id.starts_with("com.rileytestut.AltStore") {
        ALTSTORE
    } else if original_id.starts_with("com.kdt.livecontainer") {
        if sidestore_inside { LIVECONTAINER_SIDESTORE } else { LIVECONTAINER }
    } else if original_id.starts_with("com.stik.") {
        STIKDEBUG
    } else {
        ""
    }
}

fn has_sidestore_framework(ipa: &Ipa) -> bool {
    ipa.files.keys().any(|p| p.contains("/Frameworks/SideStoreApp.framework/") || p.contains("/Frameworks/SideStore.framework/"))
}

/// Whether apps of `kind` keep a certificate of their own for JIT-less
/// mode (given through livecontainer://certificate).
pub fn takes_certificate(kind: &str) -> bool {
    kind == LIVECONTAINER || kind == LIVECONTAINER_SIDESTORE
}

/// Whether apps of `kind` read the pairing file.
pub fn reads_pairing_file(kind: &str) -> bool {
    [SIDESTORE, ALTSTORE, LIVECONTAINER_SIDESTORE, STIKDEBUG].contains(&kind)
}

fn registry_path() -> PathBuf {
    state::path("installed.json")
}

pub fn installed() -> Vec<Installed> {
    std::fs::read(registry_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save_installed(list: &[Installed]) {
    if let Ok(b) = serde_json::to_vec_pretty(list) {
        let _ = state::write_private(&registry_path(), &b);
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
}

pub fn date(unix: u64) -> String {
    let (y, m, d) = der::civil_from_days((unix / 86400) as i64);
    format!("{y}-{m:02}-{d:02}")
}

/// Apps whose own code needs an app group (and reads ALTAppGroups), with the
/// group id each looks up (behaviour as documented by nab138/isideload).
fn group_for(original_main: &str, team: &str, ipa: &Ipa) -> Option<String> {
    let base = original_main.trim_end_matches(".Beta");
    if base == "com.kdt.livecontainer" && has_sidestore_framework(ipa) {
        return Some(format!("group.com.SideStore.SideStore.{team}"));
    }
    if base == "com.SideStore.SideStore" || base == "com.rileytestut.AltStore" || base == "com.kdt.livecontainer" {
        return Some(format!("group.{original_main}.{team}"));
    }
    None
}

fn new_identifier(original: &str, team: &str) -> String {
    if original.ends_with(&format!(".{team}")) { original.to_string() } else { format!("{original}.{team}") }
}

/// A new App ID: the app's own identifier (its App ID, when left from an
/// earlier install, is taken again), unless an app on the device is
/// installed under it: then the first of `original`2, 3… none is, so a new
/// install never takes another app's place.
fn fresh_identifier(original: &str, team: &str, on_device: &[String]) -> String {
    let own = new_identifier(original, team);
    if !on_device.contains(&own) {
        return own;
    }
    let base = own.strip_suffix(&format!(".{team}")).unwrap_or(&own).to_string();
    (2..).map(|n| format!("{base}{n}.{team}")).find(|id| !on_device.contains(id)).unwrap_or(own)
}

/// The identifiers of the apps on the device.
pub async fn device_ids(session: &Session) -> Result<Vec<String>, String> {
    Ok(services::installed_apps(session).await?.iter()
        .filter_map(|d| d.get("CFBundleIdentifier").and_then(Value::as_string).map(str::to_string)).collect())
}

/// Whether an app on the device uses `id` (as its own or its extension's).
fn in_use(id: &str, on_device: &[String]) -> bool {
    on_device.iter().any(|d| id == d || id.starts_with(&format!("{d}.")))
}

/// What every app of one task shares, asked for once: the device is
/// registered, the certificate, the team's App IDs and the device's apps.
pub struct Shared {
    pub cert: DevCert,
    pub app_ids: Vec<AppId>,
    pub on_device: Vec<String>,
}

async fn shared(job: &Job) -> Result<Shared, String> {
    let portal = job.portal();
    let team = job.team.id.as_str();
    let (cert, device, app_ids, on_device) = tokio::join!(super::signing_cert(&portal, team),
        portal.ensure_device(team, &job.udid, &job.device_name), portal.app_ids(team), device_ids(&job.session));
    device.map_err(|e| e.to_string())?;
    Ok(Shared { cert: cert?, app_ids: app_ids.map_err(|e| e.to_string())?, on_device: on_device? })
}

/// The identifier each app/extension bundle gets: the previous install's,
/// else the original under the app's; extensions stay under the app.
fn identifiers(apps: &[&bundle::Bundle], main: &bundle::Bundle, main_new: &str,
               previous: Option<&BTreeMap<String, String>>) -> BTreeMap<String, String> {
    apps.iter().map(|b| {
        let id = if b.dir == main.dir {
            main_new.to_string()
        } else if let Some(kept) = previous.and_then(|p| p.get(&b.dir)).filter(|id| id.starts_with(&format!("{main_new}."))) {
            kept.clone()
        } else if let Some(rest) = b.id.strip_prefix(&format!("{}.", main.id)) {
            format!("{main_new}.{rest}")
        } else {
            format!("{main_new}.{}", b.id.rsplit('.').next().unwrap_or("extension"))
        };
        (b.dir.clone(), id)
    }).collect()
}

/// An App ID an app may take instead of a new one.
struct Candidate<'a> {
    app_id: &'a AppId,
    /// An app on the device is installed under it: it is replaced.
    on_device: bool,
    /// It was made for this same app (its own identifier, or a copy's).
    same_app: bool,
}

/// The team's App IDs an app may take (owner, 2026-11-29: any of them, the
/// same app's or another's, on the device or not), extensions' App IDs left
/// out: the same app on the device first (a reinstall that keeps its data),
/// then App IDs of apps not on the device, then other apps on the device.
fn candidates<'a>(existing: &'a [AppId], on_device: &[String], original: &str, team: &str) -> Vec<Candidate<'a>> {
    let extension = |id: &str| existing.iter().any(|e| id.starts_with(&format!("{}.", e.identifier)));
    let original = original.strip_suffix(&format!(".{team}")).unwrap_or(original);
    let same = |id: &str| {
        let base = id.strip_suffix(&format!(".{team}")).unwrap_or(id);
        base == original || base.strip_prefix(original).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut list: Vec<Candidate<'a>> = existing.iter().filter(|a| !extension(&a.identifier)).map(|a| Candidate {
        app_id: a, on_device: on_device.contains(&a.identifier), same_app: same(&a.identifier),
    }).collect();
    let rank = |c: &Candidate| match (c.same_app, c.on_device) {
        (true, true) => 0,
        (true, false) => 1,
        (false, false) => 2,
        (false, true) => 3,
    };
    list.sort_by_key(|c| (rank(c), c.app_id.expires));
    list
}

/// The roadmap's rule: every install may take an App ID the team has
/// instead of a new one; the user picks. None: a new App ID.
async fn choose_app_id(name: &str, needed: usize, left: usize, free: bool, candidates: &[Candidate<'_>])
    -> Result<Option<String>, String>
{
    if candidates.is_empty() {
        return Ok(None);
    }
    let room = needed <= left;
    let mut options: Vec<String> = Vec::new();
    if room {
        options.push(if free { format!("A new App ID ({left} of {FREE_APP_IDS} left)") } else { "A new App ID".into() });
    }
    let labels: Vec<String> = candidates.iter().map(|c| {
        let a = c.app_id;
        match (c.on_device, c.same_app) {
            (true, true) => format!("Replace {name} on this device, keeping its data ({})", a.identifier),
            (true, false) => format!("Replace {} on this device ({})", a.name, a.identifier),
            (false, _) => format!("{} ({}, until {})", a.name, a.identifier, date(a.expires)),
        }
    }).collect();
    options.extend(labels.iter().cloned());
    let need = if room { String::new() } else {
        format!(" It needs {needed} new App IDs and {left} of {FREE_APP_IDS} are left.")
    };
    let message = format!("Which App ID does {name} take?{need} An App ID of an app on this device replaces that app; \
                           one of an app your other device uses keeps working there until its next refresh.");
    let pick = ask("App ID", &message, &options).await.ok_or("Cancelled.")?;
    Ok(labels.iter().position(|l| *l == pick).map(|i| candidates[i].app_id.identifier.clone()))
}

/// Makes the App IDs fit a free team's 10: the app's own may be another
/// app's (`choose_app_id`), and when more are still needed than are left,
/// its extensions take unused App IDs under it. A paid team has no limit.
async fn fit_app_ids(job: &Job, apps: &[&bundle::Bundle], main: &bundle::Bundle, ids: &mut BTreeMap<String, String>,
                     shared: &Shared, previous: bool) -> Result<(), String> {
    let existing = &shared.app_ids;
    let known = |id: &str| existing.iter().any(|a| a.identifier == id);
    let missing = |ids: &BTreeMap<String, String>| ids.values().filter(|id| !known(id)).count();
    let left = if job.team.free { FREE_APP_IDS.saturating_sub(existing.len()) } else { usize::MAX };
    let taken: Vec<String> = ids.values().cloned().collect();
    let mut spare: Vec<&AppId> = existing.iter()
        .filter(|a| !in_use(&a.identifier, &shared.on_device) && !taken.contains(&a.identifier)).collect();
    spare.sort_by_key(|a| a.expires);
    if !previous {
        let choices = candidates(existing, &shared.on_device, &main.id, &job.team.id);
        if let Some(pick) = choose_app_id(&main.name, missing(ids), left, job.team.free, &choices).await? {
            logf!("install: {} takes App ID {pick}", main.name);
            *ids = identifiers(apps, main, &pick, None);
            spare.retain(|a| a.identifier != pick);
        }
    }
    if missing(ids) > left {
        let main_new = ids[&main.dir].clone();
        for b in apps.iter().filter(|b| b.dir != main.dir) {
            if known(&ids[&b.dir]) {
                continue;
            }
            if let Some(pos) = spare.iter().position(|a| a.identifier.starts_with(&format!("{main_new}."))) {
                let pick = spare.remove(pos);
                logf!("install: reusing App ID {} for {}", pick.identifier, b.name);
                ids.insert(b.dir.clone(), pick.identifier.clone());
            }
        }
    }
    if missing(ids) > left {
        let when = existing.iter().map(|a| a.expires).filter(|e| *e > 0).min()
            .map(|e| format!(" The next one frees up on {}.", date(e))).unwrap_or_default();
        return Err(format!("Not enough App IDs: this app needs {}, {left} of {FREE_APP_IDS} are left.{when} \
                            Remove extensions needs fewer.", missing(ids)));
    }
    Ok(())
}

pub struct Prepared {
    pub ipa: PathBuf,
    pub main_id: String,
    pub expires: u64,
    pub version: String,
    pub ids: BTreeMap<String, String>,
    pub kind: &'static str,
    pub cert_serial: String,
}

/// Apple's intermediate and root certificates, to put the chain into the
/// signature.
fn chain_for(leaf: &der::CertInfo<'_>) -> Result<Vec<Vec<u8>>, String> {
    const INTERMEDIATES: [&[u8]; 5] = [
        include_bytes!("../../assets/certs/AppleWWDRCAG3.cer"), include_bytes!("../../assets/certs/AppleWWDRCAG4.cer"),
        include_bytes!("../../assets/certs/AppleWWDRCAG5.cer"), include_bytes!("../../assets/certs/AppleWWDRCAG6.cer"),
        include_bytes!("../../assets/certs/AppleWWDRCAG2.cer"),
    ];
    const ROOTS: [&[u8]; 2] = [include_bytes!("../../assets/certs/AppleRootCA.cer"),
                               include_bytes!("../../assets/certs/AppleRootCAG3.cer")];
    for cert in INTERMEDIATES {
        let Ok(info) = der::cert_info(cert) else { continue };
        if info.subject != leaf.issuer {
            continue;
        }
        let mut chain = vec![cert.to_vec()];
        if let Some(root) = ROOTS.iter().find(|r| der::cert_info(r).is_ok_and(|ri| ri.subject == info.issuer)) {
            chain.push(root.to_vec());
        }
        return Ok(chain);
    }
    Err("The certificate Apple issued chains to an Apple CA Selo does not know.".into())
}

fn signed_path() -> PathBuf {
    state::path("signed.ipa")
}

/// App IDs, profiles and the signature; the signed IPA at `signed_path`.
/// `previous`: on a refresh or update, the app's identifier and its bundles'.
async fn prepare_and_sign(job: &Job, shared: &mut Shared, ipa_path: &Path, opts: &Options,
                          previous: Option<(&str, &BTreeMap<String, String>)>) -> Result<Prepared, String> {
    let portal = job.portal();
    let team = job.team.id.as_str();
    let mut ipa = rt::block_in_place(|| Ipa::read(ipa_path, &|done, total| {
        progress("Reading the app", (done * 100 / total.max(1)) as u32);
    }))?;
    if opts.remove_extensions {
        let n = ipa.drop_extensions()?;
        logf!("install: removed {n} extension files");
    }
    // What the app is comes from the IPA as it was.
    let kind = kind_for(&ipa.main_app()?.id, has_sidestore_framework(&ipa));
    customize(&mut ipa, &opts.custom)?;
    let main = ipa.main_app()?;
    let version = main.info.get("CFBundleShortVersionString").and_then(Value::as_string).unwrap_or("").to_string();
    let bundles = ipa.bundles()?;
    let mut apps: Vec<&bundle::Bundle> = bundles.iter().filter(|b| b.kind != Kind::Framework).collect();
    apps.sort_by_key(|b| b.depth());
    let main_new = match previous {
        Some((id, ids)) => ids.get(&main.dir).cloned().unwrap_or_else(|| id.to_string()),
        None => fresh_identifier(&main.id, team, &shared.on_device),
    };
    let mut ids = identifiers(&apps, &main, &main_new, previous.map(|(_, ids)| ids));
    fit_app_ids(job, &apps, &main, &mut ids, shared, previous.is_some()).await?;
    let cert = shared.cert.clone();
    let leaf_info = der::cert_info(&cert.der)?;
    let common_name = der::name_value(leaf_info.subject, "2.5.4.3").unwrap_or_default();

    let mut app_ids: HashMap<&str, AppId> = HashMap::new();
    for b in &apps {
        let new_id = &ids[&b.dir];
        let app_id = match shared.app_ids.iter().find(|a| &a.identifier == new_id) {
            Some(a) => a.clone(),
            None => {
                step(format!("New App ID for {}", b.name));
                let added = portal.add_app_id(team, new_id, &b.name).await
                    .map_err(|e| format!("Apple refused the App ID {new_id} for {} ({e}).", b.name))?;
                logf!("install: new App ID {} for {}", added.identifier, b.name);
                shared.app_ids.push(added.clone());
                added
            }
        };
        app_ids.insert(b.dir.as_str(), app_id);
    }
    if !shared.on_device.contains(&ids[&main.dir]) {
        shared.on_device.push(ids[&main.dir].clone());
    }
    let group = group_for(&main.id, team, &ipa);
    let group_id = match &group {
        Some(group) => portal.group_id(team, group).await.map_err(|e| e.to_string())?,
        None => None,
    };
    step(format!("Profile{} for {}", if apps.len() == 1 { "" } else { "s" }, main.name));
    let portal = &portal;
    let main_dir = main.dir.as_str();
    let answers = futures_util::future::join_all(apps.iter().map(|b| {
        let (app_id, group_id) = (&app_ids[b.dir.as_str()], group_id.as_deref());
        async move {
            let grouped = match group_id {
                Some(group_id) => portal.assign_group(team, app_id, group_id).await.map_err(|e| e.to_string())?,
                None => false,
            };
            // Increased Memory Limit (works on free teams, as GetMoreRam and
            // isideload show) comes into the new profile.
            if opts.increased_memory && b.dir == main_dir {
                if let Err(e) = portal.add_increased_memory(team, app_id).await {
                    logf!("install: Increased Memory Limit refused: {e}");
                }
            }
            let profile = portal.profile(team, app_id).await.map_err(|e| e.to_string())?;
            Ok::<_, String>((grouped, profile))
        }
    })).await;
    let mut plan_bundles = HashMap::new();
    let mut info_edits: HashMap<String, Dictionary> = HashMap::new();
    let mut expires = u64::MAX;
    for (b, answer) in apps.iter().zip(answers) {
        let (grouped, profile) = answer?;
        let new_id = ids[&b.dir].clone();
        if let (true, Some(group)) = (grouped, &group) {
            let mut d = Dictionary::new();
            d.insert("ALTAppGroups".into(), Value::Array(vec![Value::String(group.clone())]));
            info_edits.insert(b.dir.clone(), d);
        }
        let p = bundle::profile_plist(&profile)?;
        expires = expires.min(profile_end(&p));
        let mut entitlements = p.get("Entitlements").and_then(Value::as_dictionary).cloned()
            .ok_or("The profile has no entitlements.")?;
        entitlements.insert("application-identifier".into(), Value::String(format!("{team}.{new_id}")));
        entitlements.insert("com.apple.developer.team-identifier".into(), Value::String(team.into()));
        for key in opts.custom.drop_entitlements.iter().filter(|k| !REQUIRED_ENTITLEMENTS.contains(&k.as_str())) {
            entitlements.remove(key);
        }
        plan_bundles.insert(b.dir.clone(), Signing { new_id, profile, entitlements });
    }
    let add_files = alt_certificate(&bundles, &main, &cert, &job.udid, &mut info_edits)?;
    let cert_serial = cert.serial.clone();
    let plan = Plan {
        identity: Identity { leaf: cert.der.clone(), chain: chain_for(&leaf_info)?, key: cert.key, team: team.into(), common_name },
        bundles: plan_bundles,
        info_edits,
        add_files,
    };
    rt::block_in_place(|| {
        bundle::sign(&mut ipa, &plan, &mut |n, t| progress(format!("Signing {n} of {t}"), (n * 100 / t.max(1)) as u32))?;
        step("Packing the app");
        ipa.write(&signed_path())
    })?;
    Ok(Prepared { ipa: signed_path(), main_id: ids[&main.dir].clone(), expires: if expires == u64::MAX { 0 } else { expires },
                  version, ids, kind, cert_serial })
}

/// Unix seconds when a profile ends (0 when it does not say).
fn profile_end(p: &Dictionary) -> u64 {
    match p.get("ExpirationDate") {
        Some(Value::Date(d)) => std::time::SystemTime::from(*d).duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs()).unwrap_or(0),
        _ => 0,
    }
}

/// AltStore-family apps refresh themselves with the certificate they were
/// signed with: SideStore and AltStore read ALTCertificate.p12 from their
/// bundle, the certificate named by ALTCertificateID, opened with the
/// certificate's machine identifier (SideStore's CertificateProvisioningFlow;
/// isideload does the same). In LiveContainer+SideStore the target is the
/// embedded SideStore framework. AltStore also learns the UDID (ALTDeviceID).
fn alt_certificate(bundles: &[bundle::Bundle], main: &bundle::Bundle, cert: &DevCert, udid: &str,
                   info_edits: &mut HashMap<String, Dictionary>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let target = bundles.iter().find(|b| b.kind == Kind::Framework && b.id == "com.SideStore.SideStore")
        .or_else(|| [main].into_iter().find(|m| m.id.starts_with("com.SideStore.SideStore")
                                             || m.id.starts_with("com.rileytestut.AltStore")));
    let Some(target) = target else { return Ok(vec![]) };
    if cert.machine_id.is_empty() || cert.serial.is_empty() {
        logf!("install: the portal did not list the certificate's serial or machine id; no ALTCertificate.p12");
        return Ok(vec![]);
    }
    let p12 = crate::sign::p12::pkcs12(&cert.der, &cert.key, &cert.machine_id, "Selo")?;
    let edits = info_edits.entry(target.dir.clone()).or_default();
    edits.insert("ALTCertificateID".into(), Value::String(cert.serial.clone()));
    if main.id.starts_with("com.rileytestut.AltStore") {
        info_edits.entry(main.dir.clone()).or_default().insert("ALTDeviceID".into(), Value::String(udid.into()));
    }
    Ok(vec![(format!("{}/ALTCertificate.p12", target.dir), p12)])
}

/// A quick refresh: the profiles' end and the certificate the app is signed
/// with.
struct Refreshed {
    expires: u64,
    cert_serial: String,
}

/// The quick refresh, as AltStore and SideStore do it: an app on the device
/// signed with the certificate Selo still signs with only needs fresh
/// profiles for its App IDs; misagent installs them and nothing is signed
/// or uploaded. Per app: the result, or why it needs a full refresh.
async fn refresh_profiles(job: &Job, entries: &[Installed], shared: &Shared) -> Vec<Result<Refreshed, String>> {
    let (portal, team) = (job.portal(), job.team.id.as_str());
    let (cert, existing) = (&shared.cert, &shared.app_ids);
    let plans: Vec<Result<Vec<&AppId>, String>> = entries.iter().map(|e| {
        if e.cert_serial != cert.serial {
            return Err("it is signed with another certificate".into());
        }
        let ids: Vec<&String> = if e.ids.is_empty() { vec![&e.bundle_id] } else { e.ids.values().collect() };
        ids.into_iter().map(|id| existing.iter().find(|a| a.identifier == *id)
            .ok_or(format!("its App ID {id} expired and is registered again"))).collect()
    }).collect();
    let mut wanted: Vec<&AppId> = plans.iter().flatten().flatten().copied().collect();
    wanted.sort_by(|a, b| a.id.cmp(&b.id));
    wanted.dedup_by(|a, b| a.id == b.id);
    if wanted.is_empty() {
        return plans.into_iter().map(|p| p.map(|_| Refreshed { expires: 0, cert_serial: cert.serial.clone() })).collect();
    }
    step(format!("Getting {} new profile{}", wanted.len(), if wanted.len() == 1 { "" } else { "s" }));
    let (cert_der, portal) = (cert.der.as_slice(), &portal);
    let fetched = futures_util::future::join_all(wanted.iter().map(|app| async move {
        let profile = portal.profile(team, app).await.map_err(|e| e.to_string())?;
        let p = bundle::profile_plist(&profile)?;
        let lists_cert = p.get("DeveloperCertificates").and_then(Value::as_array).into_iter().flatten()
            .any(|c| c.as_data() == Some(cert_der));
        if !lists_cert {
            return Err("the new profile does not list the app's certificate".to_string());
        }
        Ok::<_, String>((profile, profile_end(&p)))
    })).await;
    let profiles: HashMap<&str, Result<(Vec<u8>, u64), String>> = wanted.iter().map(|a| a.id.as_str()).zip(fetched).collect();
    step("Installing the new profiles");
    let mut done_for: HashMap<&str, Result<u64, String>> = HashMap::new();
    let mut out = Vec::new();
    for plan in plans {
        let apps = match plan {
            Ok(apps) => apps,
            Err(e) => {
                out.push(Err(e));
                continue;
            }
        };
        let (mut expires, mut failed) = (u64::MAX, None);
        for app in apps {
            let done = match done_for.get(app.id.as_str()) {
                Some(done) => done.clone(),
                None => {
                    let done = match &profiles[app.id.as_str()] {
                        Ok((profile, until)) => services::install_profile(&job.session, profile).await.map(|_| *until),
                        Err(e) => Err(e.clone()),
                    };
                    done_for.insert(app.id.as_str(), done.clone());
                    done
                }
            };
            match done {
                Ok(until) => expires = expires.min(until),
                Err(e) => failed = Some(e),
            }
        }
        out.push(match failed {
            Some(e) => Err(e),
            None => Ok(Refreshed { expires: if expires == u64::MAX { 0 } else { expires }, cert_serial: cert.serial.clone() }),
        });
    }
    out
}

/// A password for a .p12: letters and digits that cannot be mistaken for
/// each other.
pub fn p12_password() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    (0..10).map(|_| ALPHABET[rand::random::<usize>() % ALPHABET.len()] as char).collect()
}

fn percent_encode(text: &str) -> String {
    text.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

/// LiveContainer's certificate import (LCSettingsView.handleURL, the
/// callback SideStore's certificate export calls): the p12 in base64 and its
/// password; LiveContainer stores both in its app group for JIT-less mode.
fn livecontainer_certificate_url(p12: &[u8], password: &str) -> String {
    use base64::Engine;
    let cert = base64::engine::general_purpose::STANDARD.encode(p12);
    format!("livecontainer://certificate?cert={}&password={}", percent_encode(&cert), percent_encode(password))
}

/// Writes the pairing record into apps that refresh themselves over the
/// loopback. Destinations as SideInstaller and StikDebug document them:
/// SideStore nightlies read Documents/PairingFile_RemoteRP.plist once their
/// preferences say isPairingReset = false and activePairingProtocol =
/// rppairing; older SideStore and LiveContainer's built-in one read
/// ALTPairingFile.mobiledevicepairing; AltStore Classic 2.3.1+ reads
/// Documents/ALTPairingFile.plist; StikDebug reads
/// Documents/pairingFile.plist. LiveContainer alone reads none.
async fn place_pairing_file(session: &Session, installed_id: &str, kind: &str, record: &PairingRecord)
    -> Result<bool, String>
{
    let (files, prefs): (&[&str], Option<String>) = match kind {
        SIDESTORE => (&["/Documents/ALTPairingFile.mobiledevicepairing", "/Documents/PairingFile_RemoteRP.plist"],
                      Some(format!("/Library/Preferences/{installed_id}.plist"))),
        LIVECONTAINER_SIDESTORE => (&["/Documents/SideStore/Documents/ALTPairingFile.mobiledevicepairing",
                                      "/Documents/SideStore/Documents/PairingFile_RemoteRP.plist"],
                                    Some("/Documents/SideStore/Library/Preferences/com.SideStore.SideStore.plist".into())),
        ALTSTORE => (&["/Documents/ALTPairingFile.plist"], None),
        STIKDEBUG => (&["/Documents/pairingFile.plist"], None),
        _ => return Ok(false),
    };
    let mut afc = services::app_container(session, installed_id, false).await?;
    let xml = record.to_remote_only_xml();
    for path in files {
        afc.make_parents(path).await;
        afc.write_file(path, &mut &xml[..], xml.len() as u64, &mut |_, _| {}).await?;
    }
    if let Some(prefs_path) = prefs {
        afc.make_parents(&prefs_path).await;
        let existing = afc.read_file(&prefs_path, 1 << 20).await.unwrap_or_default();
        let mut prefs: Dictionary = plist::from_bytes::<Value>(&existing).ok().and_then(Value::into_dictionary).unwrap_or_default();
        prefs.insert("isPairingReset".into(), Value::Boolean(false));
        prefs.insert("activePairingProtocol".into(), Value::String("rppairing".into()));
        let xml = crate::pairing::record::plist_xml(&prefs);
        afc.write_file(&prefs_path, &mut &xml[..], xml.len() as u64, &mut |_, _| {}).await?;
    }
    logf!("apps: pairing file written into {installed_id}");
    Ok(true)
}

// --- operations ---------------------------------------------------------------

/// Selo's own entry, added the first time the list is read: the installer
/// installed it, signed with the certificate it delivered.
fn with_selo(mut list: Vec<Installed>) -> Vec<Installed> {
    let Ok((id, version, expires)) = super::selo() else { return list };
    let ids: BTreeMap<String, String> = [("Payload/Selo.app".to_string(), id.clone())].into();
    match list.iter_mut().find(|e| e.kind == SELO) {
        // Reinstalled by the installer (another version, team or App ID).
        Some(e) if e.bundle_id != id || e.version != version || e.expires < expires => {
            if e.bundle_id != id {
                e.cert_serial.clear();
            }
            (e.bundle_id, e.version, e.ids, e.expires) = (id, version, ids, e.expires.max(expires));
        }
        Some(_) => return list,
        None => list.insert(0, Installed {
            bundle_id: id, original_id: "io.github.fortmea.Selo".into(), name: "Selo".into(), version, expires,
            installed_at: now(), kind: SELO.into(), ids, ..Default::default()
        }),
    }
    save_installed(&list);
    list
}

pub fn list() -> Result<Json, String> {
    let list = with_selo(installed());
    let updates = store::updates(&list);
    Ok(Json::Array(list.iter().map(|e| json!({
        "bundleId": e.bundle_id, "name": e.name, "version": e.version, "expires": e.expires, "kind": e.kind,
        "iconURL": e.icon_url, "update": updates.get(&e.bundle_id),
        "readsPairing": reads_pairing_file(&e.kind), "takesCertificate": takes_certificate(&e.kind),
    })).collect()))
}

/// The app an IPA holds, before installing it.
pub fn peek(path: &str) -> Result<Json, String> {
    let p = bundle::peek(Path::new(path))?;
    let entitlements: Vec<Json> = p.entitlements.iter().map(|k| json!({"key": k, "free": FREE_ENTITLEMENTS.contains(&k.as_str())}))
        .collect();
    Ok(json!({"name": p.name, "bundleId": p.id, "version": p.version, "extensions": p.extensions,
              "removable": p.removable, "entitlements": entitlements}))
}

/// Copies an IPA the app received into Selo's own folder (kept for a full
/// refresh) and installs it.
pub async fn install(path: &str, opts: Options, from: Option<Installed>) -> Result<Json, String> {
    let dir = state::path("ipas");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let source = Path::new(path);
    let kept = if source.parent() == Some(dir.as_path()) {
        source.to_path_buf()
    } else {
        let kept = dir.join(format!("{}.ipa", uuid::Uuid::new_v4().simple()));
        std::fs::copy(source, &kept).map_err(|e| format!("The file cannot be read ({e})."))?;
        kept
    };
    let received = from.is_none();
    let done = install_kept(&kept, opts, from).await;
    // A file the user handed over is not kept when it did not install (a
    // catalog download stays in its cache for the next try).
    if received && done.is_err() && !installed().iter().any(|e| Path::new(&e.ipa_path) == kept) {
        let _ = std::fs::remove_file(&kept);
    }
    done
}

async fn install_kept(kept: &Path, opts: Options, from: Option<Installed>) -> Result<Json, String> {
    let info = bundle::peek(kept)?;
    let entry = from.unwrap_or(Installed {
        original_id: info.id, name: info.name, version: info.version, ..Default::default()
    });
    let mut job = job().await?;
    step("Checking the certificate, App IDs and apps");
    let mut shared = shared(&job).await?;
    let custom = Custom { tweaks: keep_tweaks(&opts.custom.tweaks)?, ..opts.custom };
    let name = if custom.name.is_empty() { entry.name } else { custom.name.clone() };
    let version = if custom.version.is_empty() { entry.version } else { custom.version.clone() };
    let entry = Installed { ipa_path: kept.to_string_lossy().into(), remove_extensions: opts.remove_extensions,
                            increased_memory: opts.increased_memory, custom: custom.clone(), name, version, ..entry };
    let done = sign_and_install(&mut job, &mut shared, entry, None).await;
    if done.is_err() {
        forget_tweaks(&custom, &installed());
    }
    Ok(json!(done? + &finish(&shared).await))
}

async fn sign_and_install(job: &mut Job, shared: &mut Shared, mut entry: Installed,
                          previous: Option<(String, BTreeMap<String, String>)>) -> Result<String, String> {
    let opts = Options::of(&entry);
    let prepared = prepare_and_sign(job, shared, Path::new(&entry.ipa_path), &opts,
                                    previous.as_ref().map(|(id, ids)| (id.as_str(), ids))).await?;
    if entry.version.is_empty() {
        entry.version = prepared.version.clone();
    }
    entry.bundle_id = prepared.main_id.clone();
    if entry.kind != SELO {
        entry.kind = prepared.kind.to_string();
    }
    entry.cert_serial = prepared.cert_serial.clone();
    entry.ids = prepared.ids.clone();
    entry.team = job.team.id.clone();
    entry.expires = prepared.expires;
    let remember = |entry: &Installed| {
        let mut list = installed();
        list.retain(|i| i.bundle_id != entry.bundle_id);
        list.push(Installed { installed_at: now(), ..entry.clone() });
        save_installed(&list);
    };
    // Installing Selo over itself ends it before the install answers.
    if entry.kind == SELO {
        remember(&entry);
        step("Selo closes as it updates: open it again in a minute.");
    }
    let sent = services::install(&job.session, &prepared.ipa, &mut |stage, pct| {
        progress(if stage == "Uploading" { "Uploading" } else { "Installing" }, pct);
    }).await;
    let _ = std::fs::remove_file(&prepared.ipa);
    sent?;
    remember(&entry);
    if reads_pairing_file(&entry.kind) {
        step("Giving the app the pairing file");
        if let Err(e) = place_pairing_file(&job.session, &entry.bundle_id, &entry.kind, &job.record).await {
            logf!("install: pairing file not placed: {e}");
        }
    }
    Ok(format!("{} is installed.", entry.name))
}

/// The end of a task: LiveContainer signed by it with a certificate it was
/// not given yet gets that one for its JIT-less mode (it opens and stores
/// it). What the done message adds.
async fn finish(shared: &Shared) -> String {
    let cert = &shared.cert;
    let Some(lc) = installed().into_iter().find(|e| takes_certificate(&e.kind) && e.cert_serial == cert.serial
        && e.lc_cert != cert.serial) else { return String::new() };
    step(format!("Giving {} the certificate", lc.name));
    match hand_certificate(cert).await {
        Ok(true) => format!(" {} stored the certificate for its JIT-less mode.", lc.name),
        _ => format!(" {} needs the certificate for its JIT-less mode: Settings › Give LiveContainer the certificate.", lc.name),
    }
}

/// LiveContainer's certificate import with the certificate Selo signs with
/// (a .p12 with a new password); whether it was opened.
async fn hand_certificate(cert: &DevCert) -> Result<bool, String> {
    let password = p12_password();
    let p12 = crate::sign::p12::pkcs12(&cert.der, &cert.key, &password, "Selo")?;
    let opened = open_url("LiveContainer opens and stores the certificate for its JIT-less mode.", "Open LiveContainer",
                          &livecontainer_certificate_url(&p12, &password)).await;
    if opened {
        let mut list = installed();
        for e in list.iter_mut().filter(|e| takes_certificate(&e.kind) && e.cert_serial == cert.serial) {
            e.lc_cert = cert.serial.clone();
        }
        save_installed(&list);
        logf!("livecontainer: given certificate {}", cert.serial);
    }
    Ok(opened)
}

pub async fn give_certificate() -> Result<Json, String> {
    let (gs, account) = super::apple().await?;
    let team = super::team()?;
    step("Loading the signing certificate");
    let cert = super::signing_cert(&crate::apple::portal::Portal { gs: &gs, account: &account }, &team.id).await?;
    if hand_certificate(&cert).await? {
        Ok(json!("Sent to LiveContainer: its Settings show the certificate."))
    } else {
        Err("Not sent: LiveContainer was not opened.".into())
    }
}

pub async fn give_pairing(bundle_id: &str) -> Result<Json, String> {
    let kind = installed().into_iter().find(|i| i.bundle_id == bundle_id).map(|i| i.kind).unwrap_or_default();
    if !reads_pairing_file(&kind) {
        return Err("This app does not read a pairing file.".into());
    }
    let (session, record) = super::device_session().await?;
    step("Writing the pairing file");
    place_pairing_file(&session, bundle_id, &kind, &record).await?;
    Ok(json!("The app has the pairing file now."))
}

/// An app from the catalog: downloaded, then installed (over the same app
/// from the same place, when Selo installed it before).
pub async fn install_version(key: &str, source: &str, channel: &str) -> Result<Json, String> {
    let (app, version) = store::find(key, source, channel)?;
    let path = store::download(&version, &|done, total| {
        progress(format!("Downloading {} of {} MB", done / 1_000_000, total.max(done) / 1_000_000),
                 (done * 100).checked_div(total).unwrap_or(0) as u32);
    }).await?;
    let entry = Installed {
        original_id: app.bundle_id.clone(), name: app.name.clone(), version: version.version.clone(),
        source_url: version.url.clone(), icon_url: app.icon.clone(), store_key: app.key.clone(),
        origin: version.source_url.clone(), channel: version.channel.clone(), ..Default::default()
    };
    install(&path.to_string_lossy(), Options::default(), Some(entry)).await
}

/// Apps Selo installed that the device no longer has are forgotten (never
/// installed again, their App IDs left to expire). The ones forgotten.
fn forget_missing(on_device: &[String]) -> Vec<Installed> {
    if on_device.is_empty() {
        return Vec::new();
    }
    let (kept, gone): (Vec<Installed>, Vec<Installed>) = installed().into_iter()
        .partition(|e| on_device.contains(&e.bundle_id));
    if !gone.is_empty() {
        for g in &gone {
            logf!("apps: {} ({}) is no longer on the device; forgotten", g.name, g.bundle_id);
            forget_tweaks(&g.custom, &kept);
        }
        save_installed(&kept);
    }
    gone
}

/// Refreshes one app, or all: the quick refresh where it works (new
/// profiles only), else signed and installed again from the kept IPA.
/// Selo itself is signed again from its own release. Apps another saved
/// Apple ID signed are refreshed with that one (033), each in turn.
pub async fn refresh(bundle_id: Option<&str>) -> Result<Json, String> {
    let wanted: Vec<Installed> = with_selo(installed()).into_iter().filter(|e| bundle_id.is_none_or(|b| b == e.bundle_id)).collect();
    if wanted.is_empty() {
        return Err("Selo did not install this app.".into());
    }
    let active = super::account_teams().into_iter().next().unwrap_or_default();
    let teams: Vec<String> = wanted.iter().map(|e| e.team.clone()).filter(|t| !t.is_empty() && *t != active).collect();
    let others = super::accounts_for(&teams);
    let theirs = |e: &Installed| others.iter().any(|(_, t)| *t == e.team);
    let mut results = Vec::new();
    if wanted.iter().any(|e| !theirs(e)) {
        results.push(refresh_with(bundle_id, &|e| !theirs(e)).await);
    }
    for (email, team) in &others {
        step(format!("Refreshing with {email}"));
        let borrowed = super::borrow(email);
        results.push(match borrowed {
            Ok(_back) => refresh_with(bundle_id, &|e| e.team == *team).await,
            Err(e) => Err(e),
        });
    }
    let (done, failed): (Vec<_>, Vec<_>) = results.into_iter().partition(Result::is_ok);
    let text = |r: Result<Json, String>| match r {
        Ok(v) => v.as_str().unwrap_or("").to_string(),
        Err(e) => e,
    };
    let done = done.into_iter().map(text).collect::<Vec<_>>().join(" ");
    if failed.is_empty() {
        Ok(json!(done.trim()))
    } else {
        Err(format!("{done}\n{}", failed.into_iter().map(text).collect::<Vec<_>>().join("\n")).trim().to_string())
    }
}

/// One Apple ID's refresh: the apps `mine` picks.
async fn refresh_with(bundle_id: Option<&str>, mine: &dyn Fn(&Installed) -> bool) -> Result<Json, String> {
    let mut job = job().await?;
    step("Checking the certificate, App IDs and apps");
    let mut shared = shared(&job).await?;
    let gone = forget_missing(&shared.on_device);
    let mut saved = with_selo(installed());
    // Selo was signed with the certificate the installer delivered.
    if let Some(selo) = saved.iter_mut().find(|e| e.kind == SELO && e.cert_serial.is_empty()) {
        if delivered_cert().as_deref() == Some(shared.cert.der.as_slice()) {
            selo.cert_serial = shared.cert.serial.clone();
        }
    }
    save_installed(&saved);
    let list: Vec<Installed> = saved.into_iter().filter(|e| bundle_id.is_none_or(|b| b == e.bundle_id) && mine(e)).collect();
    let results = refresh_profiles(&job, &list, &shared).await;
    let (mut refreshed, mut slow) = (Vec::new(), Vec::new());
    let mut saved = installed();
    for (entry, result) in list.into_iter().zip(results) {
        match result {
            Ok(r) => {
                if let Some(e) = saved.iter_mut().find(|e| e.bundle_id == entry.bundle_id) {
                    e.expires = r.expires;
                    e.cert_serial = r.cert_serial;
                }
                refreshed.push(entry.bundle_id);
            }
            Err(why) => {
                logf!("refresh: {}: quick refresh not possible ({why})", entry.name);
                slow.push(entry);
            }
        }
    }
    save_installed(&saved);
    let mut failed = Vec::new();
    for entry in slow {
        let name = entry.name.clone();
        let id = entry.bundle_id.clone();
        let again = if entry.kind == SELO {
            let version = entry.version.clone();
            selo_from_release(&mut job, &mut shared, entry, &version).await
        } else {
            resign(&mut job, &mut shared, entry).await
        };
        match again {
            Ok(_) => refreshed.push(id),
            Err(e) => failed.push(format!("{name}: {e}")),
        }
    }
    let lc = finish(&shared).await;
    let until = installed().iter().filter(|e| refreshed.contains(&e.bundle_id)).map(|e| e.expires).filter(|e| *e > 0).min();
    let more = until.map(|u| match (u.saturating_sub(now()) + 43_200) / 86_400 {
        0 => " for less than a day".to_string(),
        1 => " for 1 more day".to_string(),
        days => format!(" for {days} more days"),
    }).unwrap_or_default();
    let mut text = match refreshed.len() {
        0 => String::new(),
        1 => format!("{} is refreshed{more}.", installed().iter().find(|e| e.bundle_id == refreshed[0]).map_or("The app", |e| &e.name)),
        n => format!("{n} apps refreshed{more}."),
    };
    if !gone.is_empty() {
        let names: Vec<&str> = gone.iter().map(|g| g.name.as_str()).collect();
        text = format!("{text} {} {} no longer on this device: Selo forgot {}.", names.join(", "),
                       if names.len() == 1 { "is" } else { "are" }, if names.len() == 1 { "it" } else { "them" });
    }
    text.push_str(&lc);
    if failed.is_empty() {
        Ok(json!(text.trim()))
    } else {
        Err(format!("{}\nNot refreshed:\n{}", text.trim(), failed.join("\n")).trim().to_string())
    }
}

/// The certificate in the installer's delivery (Documents/Certificate.p12).
fn delivered_cert() -> Option<Vec<u8>> {
    let documents = &super::setup().ok()?.documents;
    let p12 = std::fs::read(documents.join("Certificate.p12")).ok()?;
    let password = std::fs::read_to_string(documents.join("Certificate.password")).ok()?;
    crate::sign::p12::open(&p12, password.trim()).ok().map(|(cert, _)| cert)
}

/// The full refresh: signed and installed again from the kept IPA
/// (downloaded again when it is gone).
async fn resign(job: &mut Job, shared: &mut Shared, mut entry: Installed) -> Result<String, String> {
    if !Path::new(&entry.ipa_path).is_file() {
        if entry.source_url.is_empty() {
            return Err("The IPA it was installed from is gone: install it again.".into());
        }
        let v = store::Version::download_only(&entry.source_url, &entry.version);
        entry.ipa_path = store::download(&v, &|done, total| {
            progress("Downloading", (done * 100).checked_div(total).unwrap_or(0) as u32);
        }).await?.to_string_lossy().into();
    }
    let previous = (entry.bundle_id.clone(), entry.ids.clone());
    sign_and_install(job, shared, entry, Some(previous)).await
}

/// Whether a newer Selo is published (stable builds follow stable releases,
/// prereleases follow prereleases too).
pub async fn check_selo() -> Result<Json, String> {
    let (_, current, _) = super::selo()?;
    let releases = release::list().await?;
    Ok(json!({"current": current, "latest": release::update_for(&releases, &current).map(|(v, _)| v)}))
}

/// Updates Selo to its newest release, signed like any app it installed:
/// same App ID, same certificate, its Documents kept. iOS ends Selo as the
/// install finishes.
pub async fn update_selo() -> Result<Json, String> {
    let (_, current, _) = super::selo()?;
    let releases = release::list().await?;
    let (version, _) = release::update_for(&releases, &current).ok_or("Selo is up to date.")?;
    let mut job = job().await?;
    let mut shared = shared(&job).await?;
    let selo = with_selo(installed()).into_iter().find(|e| e.kind == SELO).ok_or("Selo's record is missing.")?;
    selo_from_release(&mut job, &mut shared, selo, &version).await.map(Json::String)
}

/// Selo's release `version`, downloaded, checked, signed and installed over
/// Selo under its own identifiers.
async fn selo_from_release(job: &mut Job, shared: &mut Shared, selo: Installed, version: &str) -> Result<String, String> {
    let releases = release::list().await?;
    let url = release::url_for(&releases, version).ok_or_else(|| format!("Selo {version} is no longer published."))?;
    let dir = state::path("ipas");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("Selo.ipa");
    release::download(&url, &path, &|done, total| {
        progress(format!("Downloading Selo {version}"), (done * 100).checked_div(total).unwrap_or(0) as u32);
    }).await?;
    if bundle::peek(&path)?.id != selo.original_id {
        return Err("The download is not Selo.".into());
    }
    let previous = (selo.bundle_id.clone(), selo.ids.clone());
    let entry = Installed { ipa_path: path.to_string_lossy().into(), version: version.into(), ..selo };
    sign_and_install(job, shared, entry, Some(previous)).await
}

/// Installs the newer version its source offers over the app, keeping its
/// App IDs.
pub async fn update(bundle_id: &str) -> Result<Json, String> {
    let mut entry = installed().into_iter().find(|i| i.bundle_id == bundle_id).ok_or("Selo did not install this app.")?;
    let version = store::offer(&entry).ok_or("Its source no longer offers it.")?;
    let path = store::download(&version, &|done, total| {
        progress(format!("Downloading {} of {} MB", done / 1_000_000, total.max(done) / 1_000_000),
                 (done * 100).checked_div(total).unwrap_or(0) as u32);
    }).await?;
    let old = std::mem::replace(&mut entry.ipa_path, path.to_string_lossy().into());
    if old != entry.ipa_path {
        let _ = std::fs::remove_file(&old);
    }
    entry.version = version.version.clone();
    // The new version is its own, whatever the old one was shown as.
    entry.custom.version.clear();
    entry.source_url = version.url.clone();
    let name = entry.name.clone();
    let mut job = job().await?;
    let mut shared = shared(&job).await?;
    let previous = (entry.bundle_id.clone(), entry.ids.clone());
    sign_and_install(&mut job, &mut shared, entry, Some(previous)).await?;
    let lc = finish(&shared).await;
    Ok(json!(format!("{name} is updated to {}.{lc}", version.version)))
}

pub async fn delete(bundle_id: &str) -> Result<Json, String> {
    let (session, _) = super::device_session().await?;
    step("Deleting");
    services::uninstall(&session, bundle_id).await?;
    let mut list = installed();
    if let Some(e) = list.iter().find(|i| i.bundle_id == bundle_id) {
        if list.iter().filter(|o| o.ipa_path == e.ipa_path).count() == 1 {
            let _ = std::fs::remove_file(&e.ipa_path);
        }
    }
    let gone: Vec<Installed> = list.iter().filter(|i| i.bundle_id == bundle_id).cloned().collect();
    list.retain(|i| i.bundle_id != bundle_id);
    save_installed(&list);
    for e in gone {
        forget_tweaks(&e.custom, &list);
    }
    Ok(json!("Deleted. Its App IDs stay reserved until they end, and can be reused."))
}

/// A connection to the device with the developer disk image mounted
/// (downloaded once, after asking).
async fn jit_session() -> Result<Session, String> {
    let (session, record) = super::device_session().await?;
    step("Checking the developer disk image");
    if !crate::device::jit::ddi_installed(&session).await? {
        let bytes = crate::device::jit::ddi_download_size().await?;
        if bytes > 0 {
            let message = format!("The first time, JIT needs Apple's developer disk image: about {} MB is downloaded once.",
                                  bytes.div_ceil(1_000_000));
            if ask("Developer disk image", &message, &["Download".to_string()]).await.as_deref() != Some("Download") {
                return Err("Cancelled: nothing was downloaded.".into());
            }
        }
    }
    if crate::device::jit::ensure_ddi(&session, &|text: String| step(text)).await? {
        // The debugger's service appears with the image: connect again.
        drop(session);
        return super::open_session(&record).await;
    }
    Ok(session)
}

/// JIT for an app Selo installed: started under the debugger and served,
/// or, for LiveContainer, its processes already running served.
pub async fn jit(bundle_id: &str) -> Result<Json, String> {
    let (name, kind) = installed().into_iter().find(|i| i.bundle_id == bundle_id).map(|i| (i.name, i.kind))
        .ok_or("Selo did not install this app.")?;
    let session = jit_session().await?;
    let app_path = services::installed_apps(&session).await?.iter()
        .find(|d| d.get("CFBundleIdentifier").and_then(Value::as_string) == Some(bundle_id))
        .and_then(|d| d.get("Path")).and_then(Value::as_string).map(str::to_string)
        .ok_or("This app is not on the device.")?;
    let host = super::jit_host(&|t| step(t), &super::serving);
    crate::device::jit::enable(&session, bundle_id, &app_path, &name, takes_certificate(&kind), &host)
        .await.map(Json::String)
}

/// Every app on the device (032): who signed it, how big it is, whether
/// Selo knows it, and whether one of the user's teams signed it (Selo can
/// then keep it refreshed).
pub async fn device_apps() -> Result<Json, String> {
    let (session, _) = super::device_session().await?;
    let apps = services::installed_apps(&session).await?;
    let known = installed();
    let teams = super::account_teams();
    let mut list: Vec<Json> = apps.iter().map(|d| {
        let text = |k: &str| d.get(k).and_then(Value::as_string).unwrap_or("").to_string();
        let id = text("CFBundleIdentifier");
        let entitlements = d.get("Entitlements").and_then(Value::as_dictionary);
        let team = entitlements.and_then(|e| e.get("com.apple.developer.team-identifier")).and_then(Value::as_string)
            .or_else(|| entitlements.and_then(|e| e.get("application-identifier")).and_then(Value::as_string)
                .and_then(|a| a.split('.').next()))
            .unwrap_or("").to_string();
        let size = ["StaticDiskUsage", "DynamicDiskUsage"].iter()
            .filter_map(|k| d.get(k).and_then(Value::as_unsigned_integer)).sum::<u64>();
        let name = [text("CFBundleDisplayName"), text("CFBundleName"), id.clone()].into_iter().find(|n| !n.is_empty()).unwrap_or_default();
        json!({"bundleId": id, "name": name, "version": text("CFBundleShortVersionString"), "team": team, "size": size,
               "appStore": text("SignerIdentity") == "Apple iPhone OS Application Signing",
               "managed": known.iter().any(|e| e.bundle_id == id), "ours": !team.is_empty() && teams.contains(&team)})
    }).collect();
    list.sort_by_key(|a| a["name"].as_str().unwrap_or("").to_lowercase());
    Ok(Json::Array(list))
}

/// Keeps an app another tool installed with the team's certificate
/// refreshed (032): its profiles are renewed like Selo's own apps'. Selo has
/// no IPA for it: when a quick refresh is not possible it asks for one.
pub async fn adopt(bundle_id: &str) -> Result<Json, String> {
    let job = job().await?;
    let app = services::installed_apps(&job.session).await?.into_iter()
        .find(|d| d.get("CFBundleIdentifier").and_then(Value::as_string) == Some(bundle_id))
        .ok_or("This app is not on the device.")?;
    let team = app.get("Entitlements").and_then(Value::as_dictionary)
        .and_then(|e| e.get("com.apple.developer.team-identifier")).and_then(Value::as_string).unwrap_or("");
    if team != job.team.id {
        return Err(format!("It is signed by team {team}, not {}: sign in with that Apple ID first.", job.team.name));
    }
    step("Checking the certificate and App IDs");
    let shared = shared(&job).await?;
    let ids: BTreeMap<String, String> = shared.app_ids.iter()
        .filter(|a| a.identifier == bundle_id || a.identifier.starts_with(&format!("{bundle_id}.")))
        .map(|a| (a.identifier.clone(), a.identifier.clone())).collect();
    if ids.is_empty() {
        return Err("Its App ID is not the team's any more: install it again from an IPA.".into());
    }
    let text = |k: &str| app.get(k).and_then(Value::as_string).unwrap_or("").to_string();
    let name = [text("CFBundleDisplayName"), text("CFBundleName"), bundle_id.to_string()].into_iter()
        .find(|n| !n.is_empty()).unwrap_or_default();
    let entry = Installed { bundle_id: bundle_id.into(), original_id: bundle_id.into(), name: name.clone(),
                            version: text("CFBundleShortVersionString"), team: team.into(), ids,
                            cert_serial: shared.cert.serial.clone(), installed_at: now(), ..Default::default() };
    let mut list = installed();
    list.retain(|e| e.bundle_id != bundle_id);
    list.push(entry);
    save_installed(&list);
    logf!("apps: adopted {bundle_id}");
    Ok(json!(format!("Selo keeps {name} refreshed now. Refresh it once to check.")))
}

/// What Selo keeps: IPAs kept for apps' full refresh, other downloads
/// (the catalog's cache), and the developer disk image; bytes each.
pub fn storage() -> Result<Json, String> {
    let kept: Vec<PathBuf> = installed().into_iter().map(|e| PathBuf::from(e.ipa_path)).collect();
    let (mut apps, mut cache) = (0u64, 0u64);
    for entry in std::fs::read_dir(state::path("ipas")).into_iter().flatten().flatten() {
        let size = entry.metadata().map_or(0, |m| m.len());
        if kept.contains(&entry.path()) { apps += size } else { cache += size }
    }
    let ddi: u64 = std::fs::read_dir(state::path("ddi")).into_iter().flatten().flatten()
        .map(|e| e.metadata().map_or(0, |m| m.len())).sum();
    Ok(json!({"apps": apps, "cache": cache, "ddi": ddi}))
}

/// Removes downloads no installed app needs (their full refresh downloads
/// again what it needs).
pub fn clear_cache() -> Result<Json, String> {
    let kept: Vec<PathBuf> = installed().into_iter().map(|e| PathBuf::from(e.ipa_path)).collect();
    let mut freed = 0u64;
    for entry in std::fs::read_dir(state::path("ipas")).into_iter().flatten().flatten() {
        if !kept.contains(&entry.path()) {
            freed += entry.metadata().map_or(0, |m| m.len());
            let _ = std::fs::remove_file(entry.path());
        }
    }
    logf!("storage: cleared {freed} bytes");
    Ok(json!(format!("{} MB freed.", freed / 1_000_000)))
}

/// A script as the link carries it: base64 (StikDebug's documented form),
/// else the script's text itself.
fn script_text(data: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(data.trim()).ok()
        .and_then(|b| String::from_utf8(b).ok()).unwrap_or_else(|| data.to_string())
}

/// JIT another app asked for through Selo's JIT link (LiveContainer's JIT
/// enabler): process `pid` of `bundle_id`, served with the script it named
/// or gave (base64), Selo's universal driver otherwise.
pub async fn jit_pid(bundle_id: &str, pid: Option<u64>, script_name: Option<&str>, script_data: Option<&str>)
    -> Result<Json, String>
{
    use crate::device::jit::Driver;
    let driver = match (script_data, script_name) {
        (Some(data), _) if !data.trim().is_empty() => Driver::Custom(script_text(data)),
        (None, Some("legacy.js")) => Driver::Legacy,
        _ => Driver::Universal,
    };
    let name = installed().into_iter().find(|i| i.bundle_id == bundle_id).map_or_else(|| bundle_id.to_string(), |i| i.name);
    logf!("jit: {bundle_id} asks JIT for pid {pid:?} ({})", match &driver {
        Driver::Universal => "universal".to_string(), Driver::Legacy => "legacy".into(),
        Driver::Custom(s) => format!("its own script, {} bytes", s.len()) });
    let session = jit_session().await?;
    let host = super::jit_host(&|t| step(t), &super::serving);
    match pid {
        Some(pid) => crate::device::jit::serve(&session, pid, &name, &driver, &host).await,
        // LiveContainer names itself, not a process (StikDebug finds it).
        None => {
            let app_path = services::installed_apps(&session).await?.iter()
                .find(|d| d.get("CFBundleIdentifier").and_then(Value::as_string) == Some(bundle_id))
                .and_then(|d| d.get("Path")).and_then(Value::as_string).map(str::to_string)
                .ok_or_else(|| format!("{bundle_id} is not on this device."))?;
            crate::device::jit::serve_running(&session, &app_path, &name, &driver, &host).await
        }
    }.map(Json::String)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn livecontainer_url() {
        let url = livecontainer_certificate_url(&[0xFB, 0xFF, 0xBF, 0x00, 0x3E], "a b&c");
        assert_eq!(url, "livecontainer://certificate?cert=%2B%2F%2B%2FAD4%3D&password=a%20b%26c");
        let pw = p12_password();
        assert_eq!(pw.len(), 10);
        assert!(pw.chars().all(|c| c.is_ascii_alphanumeric() && !"lo01i".contains(c)));
    }

    #[test]
    fn new_app_ids_never_take_an_apps_place() {
        let on = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(fresh_identifier("com.a.b", "T1", &on(&[])), "com.a.b.T1");
        assert_eq!(fresh_identifier("com.a.b", "T1", &on(&["com.x.y.T1"])), "com.a.b.T1");
        assert_eq!(fresh_identifier("com.a.b", "T1", &on(&["com.a.b.T1"])), "com.a.b2.T1");
        assert_eq!(fresh_identifier("com.a.b.T1", "T1", &on(&["com.a.b.T1", "com.a.b2.T1"])), "com.a.b3.T1");
    }

    #[test]
    fn kinds_come_from_the_ipa() {
        assert_eq!(kind_for("com.kdt.livecontainer", false), LIVECONTAINER);
        assert_eq!(kind_for("com.kdt.livecontainer", true), LIVECONTAINER_SIDESTORE);
        assert_eq!(kind_for("com.rileytestut.AltStore.Beta", false), "");
        assert_eq!(kind_for("com.SideStore.SideStore", false), SIDESTORE);
        assert_eq!(kind_for("com.stik.stikdebug", false), STIKDEBUG);
        assert!(!reads_pairing_file(LIVECONTAINER) && reads_pairing_file(LIVECONTAINER_SIDESTORE));
    }

    #[test]
    fn app_ids_to_take() {
        let id = |i: &str, expires: u64| AppId { id: i.into(), identifier: i.into(), name: i.into(),
                                                 features: Dictionary::new(), expires };
        let existing = [id("com.other.T", 5), id("com.google.ios.youtube.T", 9), id("com.google.ios.youtube.T.widget", 1),
                        id("com.gone.T", 3), id("com.google.ios.youtube2.T", 2), id("com.google.ios.youtubemusic.T", 1)];
        let on = ["com.other.T".to_string(), "com.google.ios.youtube.T".to_string()];
        let list = candidates(&existing, &on, "com.google.ios.youtube", "T");
        let order: Vec<(&str, bool, bool)> = list.iter().map(|c| (c.app_id.identifier.as_str(), c.on_device, c.same_app)).collect();
        assert_eq!(order, [("com.google.ios.youtube.T", true, true), ("com.google.ios.youtube2.T", false, true),
                           ("com.google.ios.youtubemusic.T", false, false), ("com.gone.T", false, false),
                           ("com.other.T", true, false)]);
    }

    #[test]
    fn install_requests_carry_the_changes() {
        let o = Options::from_request(&json!({"removeExtensions": true, "name": " Mine ", "customId": "a.b", "anyDevice": true,
                                              "tweaks": ["/tmp/T.deb"], "dropEntitlements": ["get-task-allow"]}));
        assert!(o.remove_extensions && !o.increased_memory && o.custom.any_device);
        assert_eq!((o.custom.name.as_str(), o.custom.bundle_id.as_str(), o.custom.version.as_str()), ("Mine", "a.b", ""));
        assert_eq!(o.custom.tweaks, [Tweak { path: "/tmp/T.deb".into(), load: true }]);
        assert_eq!(o.custom.drop_entitlements, ["get-task-allow"]);
        let old: Installed = serde_json::from_str(r#"{"bundle_id":"a","original_id":"a","name":"A","version":"1","source_url":"",
            "ipa_path":"","team":"T","expires":0,"installed_at":0,"remove_extensions":false,"icon_url":"","ids":{},"kind":"",
            "cert_serial":"","store_key":"","origin":"","channel":"","lc_cert":""}"#).unwrap();
        assert_eq!(old.custom, Custom::default());
        assert!(keep_tweaks(&[Tweak { path: "/nonexistent/T.dylib".into(), load: true }]).is_err());
    }

    #[test]
    fn scripts_come_as_base64_or_text() {
        assert_eq!(script_text("bG9nKCdoaScp"), "log('hi')");
        assert_eq!(script_text("log('hi');"), "log('hi');");
    }

    #[test]
    fn extensions_follow_their_app() {
        let b = |dir: &str, id: &str| bundle::Bundle { dir: dir.into(), kind: Kind::App, id: id.into(), name: String::new(),
                                                        executable: String::new(), info: Dictionary::new() };
        let main = b("Payload/A.app", "com.a");
        let ext = b("Payload/A.app/PlugIns/W.appex", "com.a.widget");
        let other = b("Payload/A.app/PlugIns/X.appex", "org.x.share");
        let ids = identifiers(&[&main, &ext, &other], &main, "com.z.T", None);
        assert_eq!(ids["Payload/A.app"], "com.z.T");
        assert_eq!(ids["Payload/A.app/PlugIns/W.appex"], "com.z.T.widget");
        assert_eq!(ids["Payload/A.app/PlugIns/X.appex"], "com.z.T.share");
        assert!(in_use("com.z.T.widget", &["com.z.T".to_string()]) && !in_use("com.zz", &["com.z".to_string()]));
    }
}
