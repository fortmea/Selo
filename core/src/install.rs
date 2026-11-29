//! Selo onto the device: its unsigned package from Selo's releases, the
//! certificate, App ID and profile, signing, the install, and the files
//! Selo reads from its Documents (specs/001-minimal-selo-app/contracts/
//! documents-folder.md). One app, no extensions, no app groups.
//! The signing steps follow BariStore's install.rs (MIT).

use std::path::{Path, PathBuf};
use std::time::Duration;

use plist::Value;
use rsa::RsaPrivateKey;

use selo_core::apple::gsa::{Account, GrandSlam};
use selo_core::apple::portal::{self, AppId, DevCert, Portal, Team, FREE_APP_IDS};
use selo_core::device::{services, session::Session};
use selo_core::pairing::record::PairingRecord;
use selo_core::sign::bundle::{self, Ipa, Kind, Plan, Signing};
use selo_core::sign::codesign::Identity;
use crate::ui;
use selo_core::{der, logf, rt, state};

/// Selo's identifier in its package; installed as `<SELO_ID>.<TEAM>`.
pub const SELO_ID: &str = "io.github.fortmea.Selo";
const RELEASES: &str = "https://api.github.com/repos/fortmea/Selo/releases?per_page=30";
const PACKAGE: &str = "Selo.ipa";

/// What Selo reads from its Documents (feature 001's contract).
pub const PAIRING_FILE: &str = "/Documents/Pairing.plist";
pub const CERTIFICATE_FILE: &str = "/Documents/Certificate.p12";
pub const PASSWORD_FILE: &str = "/Documents/Certificate.password";

pub fn installed_id(team: &str) -> String {
    format!("{SELO_ID}.{team}")
}

fn date(unix: u64) -> String {
    let (y, m, d) = der::civil_from_days((unix / 86400) as i64);
    format!("{y}-{m:02}-{d:02}")
}

/// The download address of `Selo.ipa` in GitHub's list of releases (newest
/// first): the newest stable release's, else the newest prerelease's.
pub fn package_url(releases: &serde_json::Value) -> Option<String> {
    let with_package = |r: &&serde_json::Value| {
        r["draft"] != true && r["assets"].as_array().is_some_and(|a| a.iter().any(|x| x["name"] == PACKAGE))
    };
    let list = releases.as_array()?;
    let release = list.iter().filter(with_package).find(|r| r["prerelease"] != true)
        .or_else(|| list.iter().find(with_package))?;
    release["assets"].as_array()?.iter().find(|x| x["name"] == PACKAGE)?["browser_download_url"]
        .as_str().map(str::to_string)
}

/// Downloads Selo's unsigned package into ~/.selo/selo.ipa.
pub async fn download_selo(progress: &dyn Fn(u64, u64)) -> Result<PathBuf, String> {
    use std::io::Write;
    let client = selo_core::http::client();
    let releases: serde_json::Value = client.get(RELEASES).header("Accept", "application/vnd.github+json")
        .send().await.and_then(|r| r.error_for_status()).map_err(|e| format!("GitHub did not answer: {e}"))?
        .json().await.map_err(|e| format!("GitHub's answer was unreadable: {e}"))?;
    let url = package_url(&releases).ok_or("No Selo release was found on GitHub. Try again later.")?;
    logf!("install: downloading {url}");
    let mut resp = client.get(&url).timeout(Duration::from_secs(1800)).send().await
        .and_then(|r| r.error_for_status()).map_err(|e| format!("The download failed: {e}"))?;
    let total = resp.content_length().unwrap_or(0);
    let path = state::path("selo.ipa");
    let mut file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let mut done = 0u64;
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("The download broke: {e}"))? {
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        progress(done, total.max(done));
    }
    Ok(path)
}

/// The signing certificate. When the Apple ID has no room for another one,
/// the user picks one to revoke: nothing is revoked without asking (a Selo
/// certificate this device cannot sign with is most likely Selo's on
/// another device with the same Apple ID).
async fn certificate(portal: &Portal<'_>, team: &str) -> Result<DevCert, String> {
    match portal.certificate(team).await {
        Err(e) if e.code == portal::CERTS_FULL => {
            let certs = portal.certificate_list(team).await.map_err(|e| e.to_string())?;
            let mut options: Vec<String> = certs.iter().map(|c| {
                let until = if c.expires > 0 { format!(", until {}", date(c.expires)) } else { String::new() };
                format!("Revoke {}{until} ({})", c.name, &c.serial[c.serial.len().saturating_sub(6)..])
            }).collect();
            options.push("Cancel".into());
            let question = if certs.iter().any(|c| c.name == portal::MACHINE_NAME) {
                "Your Apple ID has no room for another certificate. Its Selo certificate was made on \
                 another device (or before this one was reset): revoking it stops the apps signed \
                 with it there."
            } else {
                "Your Apple ID has no room for another certificate. Revoke one? Apps signed with it \
                 stop opening until they are installed again."
            };
            let pick = ui::choose(question, &options).filter(|&i| i < certs.len())
                .ok_or("Cancelled: no certificate was revoked.")?;
            logf!("install: revoking certificate {} ({})", certs[pick].serial, certs[pick].name);
            portal.revoke(team, &certs[pick].serial).await.map_err(|e| e.to_string())?;
            portal.certificate(team).await.map_err(|e| e.to_string())
        }
        other => other.map_err(|e| e.to_string()),
    }
}

/// The identifier Selo is installed under: its own App ID when the team
/// lists it, else one it took over earlier (saved in ~/.selo/selo-id), else
/// its own, to be made.
fn selo_id(ids: &[AppId], team: &str, saved: &str) -> String {
    let own = installed_id(team);
    let listed = |i: &str| ids.iter().any(|a| a.identifier == i);
    if !listed(&own) && listed(saved.trim()) { saved.trim().to_string() } else { own }
}

fn no_room(ids: &[AppId]) -> String {
    let next = ids.iter().map(|a| a.expires).filter(|e| *e > 0).min()
        .map(|e| format!(" The next one frees up on {}.", date(e))).unwrap_or_default();
    format!("No App ID left: {} of {FREE_APP_IDS} are in use.{next}", ids.len())
}

/// The team's App IDs no app on the device is installed under, soonest
/// ending first: an app signed with one of them replaces nothing.
fn spare(ids: &[AppId], on_device: &[String]) -> Vec<AppId> {
    let mut spare: Vec<AppId> = ids.iter().filter(|a| !on_device.contains(&a.identifier)).cloned().collect();
    spare.sort_by_key(|a| a.expires);
    spare
}

/// Which App ID Selo gets when its own is not made yet: a new one while
/// the team has room, or, when the user picks it (or a free team has none
/// left), the App ID of an app not on this device. `None` means make one.
fn choose_app_id(ids: &[AppId], on_device: &[String], free: bool) -> Result<Option<AppId>, String> {
    let room = !free || ids.len() < FREE_APP_IDS;
    let spare = spare(ids, on_device);
    if room && spare.is_empty() {
        return Ok(None);
    }
    if !room {
        ui::text(&no_room(ids));
    }
    ui::text("Your App IDs:");
    for a in ids {
        let here = if on_device.contains(&a.identifier) { ", on this device" } else { "" };
        ui::text(&format!("- {} (until {}{here})", a.identifier, date(a.expires)));
    }
    if spare.is_empty() {
        return Err("Each App ID belongs to an app on this device: delete one of those apps, or wait for the date above.".into());
    }
    let mut labels: Vec<String> = spare.iter().map(|a| a.identifier.clone()).collect();
    labels.insert(0, if !room {
        "None: stop here".into()
    } else if free {
        format!("A new App ID ({} of {FREE_APP_IDS} left)", FREE_APP_IDS - ids.len())
    } else {
        "A new App ID".into()
    });
    let pick = ui::choose("Sign Selo with a new App ID, or one of an app not on this device:", &labels)
        .ok_or("Cancelled.")?;
    match pick {
        0 if room => Ok(None),
        0 => Err(no_room(ids)),
        i => Ok(Some(spare[i - 1].clone())),
    }
}

/// Apple's intermediate and root certificates, to put the chain into the
/// signature.
fn chain_for(leaf: &der::CertInfo<'_>) -> Result<Vec<Vec<u8>>, String> {
    const INTERMEDIATES: [&[u8]; 5] = [
        include_bytes!("../assets/certs/AppleWWDRCAG3.cer"), include_bytes!("../assets/certs/AppleWWDRCAG4.cer"),
        include_bytes!("../assets/certs/AppleWWDRCAG5.cer"), include_bytes!("../assets/certs/AppleWWDRCAG6.cer"),
        include_bytes!("../assets/certs/AppleWWDRCAG2.cer"),
    ];
    const ROOTS: [&[u8]; 2] = [include_bytes!("../assets/certs/AppleRootCA.cer"),
                               include_bytes!("../assets/certs/AppleRootCAG3.cer")];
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

pub struct Job<'a> {
    pub gs: &'a GrandSlam,
    pub account: &'a Account,
    pub team: &'a Team,
    pub udid: &'a str,
    pub device_name: &'a str,
    pub session: &'a Session,
}

pub struct Installed {
    pub id: String,
    /// Unix seconds: when Selo's profile ends.
    pub expires: u64,
    /// Selo was not on the device before: the Apple ID may need trusting.
    pub first: bool,
    pub cert: DevCert,
}

/// Signs `package` for this device and installs it.
pub async fn install_selo(job: &Job<'_>, package: &Path, progress: &dyn Fn(&str, u32)) -> Result<Installed, String> {
    let portal = Portal { gs: job.gs, account: job.account };
    let team = job.team.id.as_str();
    let (cert, device, app_ids, on_device) = tokio::join!(certificate(&portal, team),
        portal.ensure_device(team, job.udid, job.device_name), portal.app_ids(team),
        services::installed_apps(job.session));
    device.map_err(|e| e.to_string())?;
    let (cert, app_ids) = (cert?, app_ids.map_err(|e| e.to_string())?);
    let on_device: Vec<String> = on_device?.iter()
        .filter_map(|d| d.get("CFBundleIdentifier").and_then(Value::as_string).map(str::to_string)).collect();

    let mut ipa = rt::block_in_place(|| Ipa::read(package, &|done, total| {
        progress("Reading Selo", (done * 100 / total.max(1)) as u32);
    }))?;
    let main = ipa.main_app()?;
    if main.id != SELO_ID || ipa.bundles()?.iter().any(|b| b.kind == Kind::Extension) {
        return Err(format!("The downloaded package is not Selo ({}).", main.id));
    }

    let id = selo_id(&app_ids, team, &std::fs::read_to_string(state::path("selo-id")).unwrap_or_default());
    let app_id = match app_ids.iter().find(|a| a.identifier == id) {
        Some(a) => a.clone(),
        None => match choose_app_id(&app_ids, &on_device, job.team.free)? {
            None => {
                let added = portal.add_app_id(team, &id, "Selo").await.map_err(|e| e.to_string())?;
                logf!("install: new App ID {}", added.identifier);
                added
            }
            Some(taken) => {
                state::write_private(&state::path("selo-id"), taken.identifier.as_bytes())
                    .map_err(|e| e.to_string())?;
                logf!("install: Selo takes over App ID {}", taken.identifier);
                taken
            }
        },
    };
    let id = app_id.identifier.clone();
    let first = !on_device.contains(&id);
    let profile = portal.profile(team, &app_id).await.map_err(|e| e.to_string())?;
    let p = bundle::profile_plist(&profile)?;
    let expires = match p.get("ExpirationDate") {
        Some(Value::Date(d)) => std::time::SystemTime::from(*d).duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs()).unwrap_or(0),
        _ => 0,
    };
    let mut entitlements = p.get("Entitlements").and_then(Value::as_dictionary).cloned()
        .ok_or("Selo's profile has no entitlements.")?;
    entitlements.insert("application-identifier".into(), Value::String(format!("{team}.{id}")));
    entitlements.insert("com.apple.developer.team-identifier".into(), Value::String(team.into()));

    let leaf_info = der::cert_info(&cert.der)?;
    let plan = Plan {
        identity: Identity {
            leaf: cert.der.clone(), chain: chain_for(&leaf_info)?, key: cert.key.clone(), team: team.into(),
            common_name: der::name_value(leaf_info.subject, "2.5.4.3").unwrap_or_default(),
        },
        bundles: [(main.dir.clone(), Signing { new_id: id.clone(), profile, entitlements })].into(),
        info_edits: Default::default(),
        add_files: Vec::new(),
    };
    let signed = state::path("signed.ipa");
    rt::block_in_place(|| {
        bundle::sign(&mut ipa, &plan, &mut |n, t| progress("Signing", (n * 100 / t.max(1)) as u32))?;
        ipa.write(&signed)
    })?;
    let sent = services::install(job.session, &signed, &mut |stage, pct| {
        progress(if stage == "Uploading" { "Uploading" } else { "Installing" }, pct);
    }).await;
    let _ = std::fs::remove_file(&signed);
    let _ = std::fs::remove_file(package);
    sent?;
    logf!("install: Selo installed as {id}, profile until {}", date(expires));
    Ok(Installed { id, expires, first, cert })
}

/// A password for the delivered .p12: letters and digits that cannot be
/// mistaken for each other.
fn p12_password() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    (0..16).map(|_| ALPHABET[rand::random::<usize>() % ALPHABET.len()] as char).collect()
}

/// The three files Selo reads from its Documents, by path.
pub fn delivery(record: &PairingRecord, cert: &[u8], key: &RsaPrivateKey) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let password = p12_password();
    Ok(vec![
        (PAIRING_FILE, record.to_xml()),
        (CERTIFICATE_FILE, selo_core::sign::p12::pkcs12(cert, key, &password, "Selo")?),
        (PASSWORD_FILE, password.into_bytes()),
    ])
}

/// Writes the delivery into Selo's Documents through house_arrest.
pub async fn deliver(session: &Session, id: &str, files: &[(&str, Vec<u8>)]) -> Result<(), String> {
    let mut afc = services::app_container(session, id, false).await?;
    let _ = afc.mkdir("/Documents").await;
    for (path, data) in files {
        afc.write_file(path, &mut &data[..], data.len() as u64, &mut |_, _| {}).await?;
    }
    logf!("install: delivered {} files into {id}", files.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("selo-{:08x}-{name}", rand::random::<u32>()))
    }

    #[test]
    fn stable_release_first_then_prerelease() {
        let asset = |v: &str| json!({"name": "Selo.ipa", "browser_download_url": format!("https://x/{v}/Selo.ipa")});
        let releases = json!([
            {"tag_name": "v0.2.0-alpha.1", "prerelease": true, "draft": false, "assets": [asset("pre")]},
            {"tag_name": "v0.1.0", "prerelease": false, "draft": false, "assets": [asset("stable")]},
        ]);
        assert_eq!(package_url(&releases).as_deref(), Some("https://x/stable/Selo.ipa"));
        let only_pre = json!([
            {"prerelease": false, "draft": false, "assets": [{"name": "other.zip"}]},
            {"prerelease": true, "draft": false, "assets": [asset("pre")]},
        ]);
        assert_eq!(package_url(&only_pre).as_deref(), Some("https://x/pre/Selo.ipa"));
        assert_eq!(package_url(&json!([])), None);
    }

    #[test]
    fn free_team_app_id_limit() {
        let ids: Vec<AppId> = (0..10).map(|i| AppId {
            id: i.to_string(), identifier: format!("a.{i}"), name: String::new(), features: Default::default(), expires: 1_796_515_200 + (9 - i) * 86_400,
        }).collect();
        assert_eq!(no_room(&ids), "No App ID left: 10 of 10 are in use. The next one frees up on 2026-12-06.");
        let on_device: Vec<String> = (0..8).map(|i| format!("a.{i}")).collect();
        let spare: Vec<String> = spare(&ids, &on_device).into_iter().map(|a| a.identifier).collect();
        assert_eq!(spare, ["a.9", "a.8"]);
        assert!(super::spare(&ids, &ids.iter().map(|a| a.identifier.clone()).collect::<Vec<_>>()).is_empty());
    }

    #[test]
    fn selo_keeps_its_identifier() {
        let app = |i: &str| AppId { id: i.into(), identifier: i.into(), name: String::new(), features: Default::default(), expires: 0 };
        let own = installed_id("T");
        assert_eq!(selo_id(&[app("a.1")], "T", ""), own);
        assert_eq!(selo_id(&[app("a.1")], "T", "a.1\n"), "a.1");
        assert_eq!(selo_id(&[app("a.1"), app(&own)], "T", "a.1"), own);
        assert_eq!(selo_id(&[app("a.2")], "T", "a.1"), own);
    }

    /// What Selo checks (feature 001): the pairing file has its four keys,
    /// and the .p12 opens with the delivered password.
    #[test]
    fn delivery_is_what_selo_reads() {
        use selo_core::pairing::record::{HostIdentity, Peer};
        use rsa::pkcs8::DecodePrivateKey;
        let record = PairingRecord { host: HostIdentity::generate(), peer: Peer { name: "Test".into(), ..Default::default() } };
        let dir = scratch("delivery");
        std::fs::create_dir_all(&dir).unwrap();
        let (key_path, cert_path) = (dir.join("k.pem"), dir.join("c.der"));
        assert!(std::process::Command::new("openssl")
            .args(["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-subj", "/CN=Apple Development: Test/OU=TEAMID1234",
                   "-days", "1", "-outform", "DER", "-keyout", key_path.to_str().unwrap(), "-out", cert_path.to_str().unwrap()])
            .output().unwrap().status.success());
        let key = RsaPrivateKey::from_pkcs8_pem(&std::fs::read_to_string(&key_path).unwrap()).unwrap();
        let cert = std::fs::read(&cert_path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let files = delivery(&record, &cert, &key).unwrap();
        assert_eq!(files.iter().map(|f| f.0).collect::<Vec<_>>(), [PAIRING_FILE, CERTIFICATE_FILE, PASSWORD_FILE]);
        let pairing = plist::from_bytes::<plist::Dictionary>(&files[0].1).unwrap();
        for k in ["identifier", "public_key", "private_key", "alt_irk"] {
            assert!(pairing.contains_key(k), "{k}");
        }
        assert_eq!(pairing["private_key"].as_data().unwrap().len(), 32);
        let password = String::from_utf8(files[2].1.clone()).unwrap();
        assert!(password.len() == 16 && password.chars().all(|c| c.is_ascii_alphanumeric()));
        let dir = scratch("delivery-p12");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("c.p12"), &files[1].1).unwrap();
        let out = std::process::Command::new("openssl")
            .args(["pkcs12", "-in", dir.join("c.p12").to_str().unwrap(), "-passin", &format!("pass:{password}"),
                   "-nodes"]).output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(String::from_utf8_lossy(&out.stdout).contains("friendlyName: Selo"));
    }
}
