// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! The catalog: Selo's picks (LiveContainer, LiveContainer + SideStore,
//! SideStore, AltStore; stable and nightly, resolved live from each
//! project's GitHub releases) plus every app from the user's AltSources.
//! An app offered by several sources keeps one entry with one version per
//! source, so the user picks where it comes from. Only plain LiveContainer
//! is recommended: the stores and LiveContainer + SideStore stay in the list.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::json;

use super::apps::Installed;
use crate::{http, logf, rt, state};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub url: String,
    pub name: String,
    /// Why the last fetch failed; never read back from sources.json.
    #[serde(default, skip_deserializing)]
    pub error: String,
}

/// Open-source, widely used AltSources: preloaded on first run, and offered
/// again under Sources › Suggested once removed.
pub const DEFAULT_SOURCES: &[(&str, &str)] = &[
    ("https://community-apps.sidestore.io/sidecommunity.json", "SideStore Community"),
    ("https://stikdebug.xyz/index.json", "StikDebug"),
    ("https://alt.getutm.app", "UTM"),
    ("https://provenance-emu.com/apps.json", "Provenance"),
    ("https://raw.githubusercontent.com/Aidoku/Aidoku/altstore/apps.json", "Aidoku"),
    ("https://xitrix.github.io/iTorrent/AltStore.json", "iTorrent"),
    ("https://raw.githubusercontent.com/chachillie/Flycast-iOS/main/flycast-ios.json", "Flycast"),
    // Husk, AetherPS4, Utsuro, Henge… (the source Leviidev's README names).
    ("https://raw.githubusercontent.com/Leviidev/Husk/main/altsource.json", "Leviidev"),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub source: String,       // source name ("Selo" for the picks)
    pub source_url: String,
    /// "stable" / "nightly" for the picks; "" for an AltSource's own
    /// version, or the name of one of its beta tracks ("nightly", "alpha"…).
    pub channel: String,
    pub version: String,
    pub date: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub min_os: String,
    pub notes: String,
    pub warning: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub key: String,          // "bundle id" or "bundle id|ipa asset" for the picks
    pub bundle_id: String,
    pub name: String,
    pub developer: String,
    pub subtitle: String,
    pub description: String,
    pub icon: String,
    pub tint: String,
    /// AltStore's category identifier ("games", "utilities", …; "" = other).
    pub category: String,
    /// One of Selo's picks (resolved from GitHub releases).
    pub featured: bool,
    /// Shown under Recommended.
    #[serde(default)]
    pub recommended: bool,
    /// Screenshot URLs (iPhone ones first), at most six.
    #[serde(default)]
    pub screenshots: Vec<String>,
    pub versions: Vec<Version>,
}

/// The user's sources. A default source added in a later version joins an
/// existing list once (`defaults-seen` records which were offered), so one
/// the user removed stays removed.
fn sources() -> Vec<Source> {
    let source = |(u, n): &(&str, &str)| Source { url: u.to_string(), name: n.to_string(), error: String::new() };
    let Some(mut list) = std::fs::read(state::path("sources.json")).ok()
        .and_then(|b| serde_json::from_slice::<Vec<Source>>(&b).ok()) else {
        return DEFAULT_SOURCES.iter().map(source).collect();
    };
    let seen = std::fs::read_to_string(state::path("defaults-seen")).unwrap_or_default();
    let new: Vec<&(&str, &str)> = DEFAULT_SOURCES.iter().filter(|(u, _)| !seen.lines().any(|l| l == *u)).collect();
    if !new.is_empty() {
        for d in &new {
            if !list.iter().any(|s| s.url == d.0) {
                list.push(source(d));
            }
        }
        save_sources(&list);
    }
    list
}

/// Default sources the user's list does not have.
fn suggested(list: &[Source]) -> Vec<Source> {
    DEFAULT_SOURCES.iter().filter(|(u, _)| !list.iter().any(|s| s.url == *u))
        .map(|(u, n)| Source { url: u.to_string(), name: n.to_string(), error: String::new() }).collect()
}

fn save_sources(list: &[Source]) {
    let list: Vec<Source> = list.iter().map(|s| Source { error: String::new(), ..s.clone() }).collect();
    if let Ok(b) = serde_json::to_vec_pretty(&list) {
        let _ = std::fs::write(state::path("sources.json"), b);
    }
    // A list saved by the user has seen every current default.
    let all: Vec<&str> = DEFAULT_SOURCES.iter().map(|(u, _)| *u).collect();
    let _ = std::fs::write(state::path("defaults-seen"), all.join("\n"));
}

/// A GET tried again (after 1 s, then 3 s) when it got no answer at all or
/// a server error: a connection can get lost (back from the background
/// especially), and a source that failed at once answered a moment later.
async fn get(http: &http::Client, url: &str, accept: &str) -> Result<http::Response, String> {
    let mut waits = [1u64, 3].into_iter();
    loop {
        let sent = http.get(url).header("Accept", accept).send().await;
        let why = match &sent {
            Ok(r) if r.status().is_server_error() => format!("HTTP {}", r.status()),
            Err(e) => e.to_string(),
            _ => return sent.map_err(|e| e.to_string()),
        };
        match waits.next() {
            Some(wait) => {
                logf!("store: {url}: {why}; trying again in {wait} s");
                rt::time::sleep(Duration::from_secs(wait)).await;
            }
            None => return sent.map_err(|e| e.to_string()),
        }
    }
}

fn text(v: &Json, k: &str) -> String {
    match v.get(k) {
        Some(Json::String(s)) => s.clone(),
        Some(Json::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Screenshots as AltSources give them: `screenshots` as URLs, as
/// {imageURL, width, height} objects, or as {iphone: […], ipad: […]}; or
/// the legacy `screenshotURLs`.
fn screenshots(a: &Json) -> Vec<String> {
    let url = |v: &Json| match v {
        Json::String(s) => Some(s.clone()),
        Json::Object(_) => v.get("imageURL").and_then(Json::as_str).map(str::to_string),
        _ => None,
    };
    let list = |v: Option<&Json>| -> Vec<String> {
        v.and_then(Json::as_array).into_iter().flatten().filter_map(url).collect()
    };
    let mut out = match a.get("screenshots") {
        Some(Json::Object(_)) => {
            let s = a.get("screenshots");
            [list(s.and_then(|s| s.get("iphone"))), list(s.and_then(|s| s.get("ipad")))].concat()
        }
        other => list(other),
    };
    if out.is_empty() {
        out = list(a.get("screenshotURLs"));
    }
    out.retain(|u| u.starts_with("https://") || u.starts_with("http://"));
    out.truncate(6);
    out
}

/// Parses an AltSource document (versions[] or the legacy flat fields),
/// with the beta tracks of SideStore's format (`releaseChannels`: a track
/// name and its releases, newest first).
fn parse_source(doc: &Json, source: &Source) -> (String, Vec<App>) {
    let name = { let n = text(doc, "name"); if n.is_empty() { source.name.clone() } else { n } };
    let version = |v: &Json, channel: &str| Version {
        source: name.clone(), source_url: source.url.clone(), channel: channel.into(),
        version: text(v, "version"), date: text(v, "date"), url: text(v, "downloadURL"),
        size: v.get("size").and_then(Json::as_u64).unwrap_or(0), sha256: text(v, "sha256"),
        min_os: text(v, "minOSVersion"), notes: text(v, "localizedDescription"),
        warning: if channel.is_empty() { String::new() } else {
            format!("A beta track ({channel}): pre-release builds may be unstable.")
        },
    };
    let mut apps = Vec::new();
    for a in doc.get("apps").and_then(Json::as_array).into_iter().flatten() {
        let bundle_id = text(a, "bundleIdentifier");
        if bundle_id.is_empty() {
            continue;
        }
        let tracks: Vec<(String, &Json)> = a.get("releaseChannels").and_then(Json::as_array).into_iter().flatten()
            .filter_map(|t| Some((text(t, "track").trim().to_lowercase(), t.get("releases")?.as_array()?.first()?)))
            .filter(|(track, _)| !track.is_empty())
            .collect();
        let mut versions: Vec<Version> = a.get("versions").and_then(Json::as_array).into_iter().flatten()
            .take(1).map(|v| version(v, "")).collect();
        if versions.is_empty() {
            versions.extend(tracks.iter().filter(|(t, _)| t == "stable").map(|(_, v)| version(v, "")));
        }
        if versions.is_empty() && !text(a, "downloadURL").is_empty() {
            versions.push(Version {
                source: name.clone(), source_url: source.url.clone(), channel: String::new(),
                version: text(a, "version"), date: text(a, "versionDate"), url: text(a, "downloadURL"),
                size: a.get("size").and_then(Json::as_u64).unwrap_or(0), sha256: String::new(),
                min_os: text(a, "minOSVersion"), notes: text(a, "versionDescription"), warning: String::new(),
            });
        }
        for (track, v) in tracks.iter().filter(|(t, _)| t != "stable") {
            if !versions.iter().any(|x| x.channel == *track) {
                versions.push(version(v, track));
            }
        }
        versions.retain(|v| !v.url.is_empty());
        if versions.is_empty() {
            continue;
        }
        apps.push(App {
            key: bundle_id.clone(), bundle_id, name: text(a, "name"), developer: text(a, "developerName"),
            subtitle: text(a, "subtitle"), description: text(a, "localizedDescription"),
            icon: text(a, "iconURL"), tint: text(a, "tintColor"), category: text(a, "category").to_lowercase(),
            featured: false, recommended: false, screenshots: screenshots(a), versions,
        });
    }
    (name, apps)
}

struct Pick {
    name: &'static str,
    bundle_id: &'static str,
    repo: &'static str,
    asset: &'static str,
    developer: &'static str,
    subtitle: &'static str,
    description: &'static str,
    icon: &'static str,
    nightly: bool,
    recommended: bool,
    category: &'static str,
}

const PICKS: &[Pick] = &[
    Pick { name: "SideStore", bundle_id: "com.SideStore.SideStore", repo: "SideStore/SideStore", asset: "SideStore.ipa",
           developer: "SideStore Team", subtitle: "Sideload apps and refresh them on your device", nightly: true,
           recommended: false, category: "stores",
           description: "An app store that installs and refreshes apps on the device itself over LocalDevVPN. \
                         Selo gives it the pairing file and the signing certificate.",
           icon: "https://raw.githubusercontent.com/SideStore/SideStore/develop/AltStore/Resources/Icons.xcassets/AppIcon.appiconset/180.png" },
    Pick { name: "LiveContainer + SideStore", bundle_id: "com.kdt.livecontainer", repo: "LiveContainer/LiveContainer",
           asset: "LiveContainer+SideStore.ipa", developer: "LiveContainer", nightly: true, recommended: false,
           category: "stores",
           subtitle: "Run apps inside one container, with SideStore built in",
           description: "LiveContainer with SideStore built in. Selo gives the built-in SideStore the pairing file and \
                         the signing certificate.",
           icon: "https://raw.githubusercontent.com/LiveContainer/LiveContainer/main/screenshots/AppIcon1024.png" },
    Pick { name: "LiveContainer", bundle_id: "com.kdt.livecontainer", repo: "LiveContainer/LiveContainer",
           asset: "LiveContainer.ipa", developer: "LiveContainer", nightly: true, recommended: true,
           category: "utilities",
           subtitle: "Run apps without installing them, beyond the 3-app limit",
           description: "Runs apps inside one app, so a free Apple ID's limit of 3 apps and 10 App IDs no longer \
                         matters. Settings › Give LiveContainer the certificate turns on its JIT-less mode.",
           icon: "https://raw.githubusercontent.com/LiveContainer/LiveContainer/main/screenshots/AppIcon1024.png" },
    Pick { name: "AltStore Classic", bundle_id: "com.rileytestut.AltStore", repo: "altstoreio/AltStore", asset: ".ipa",
           developer: "Riley Testut", subtitle: "The original alternative app store", nightly: false,
           recommended: false, category: "stores",
           description: "The original alternative app store. Selo gives it the pairing file and the signing \
                         certificate.",
           // AltStore 2.0's icon, at the commit that added it (the branch moved).
           icon: "https://raw.githubusercontent.com/altstoreio/AltStore/252bea18795f8beef2e1ea5aa8ea4d36427f675c/AltStore/Resources/Assets.xcassets/AppIcon.appiconset/AltStore-180.png" },
];

fn release_version(rel: &Json, asset: &Json, channel: &str, pick: &Pick) -> Version {
    let body = text(rel, "body");
    let title = text(rel, "name");
    let upper = format!("{title}\n{body}").to_uppercase();
    let mut warning = String::new();
    if channel == "nightly" {
        warning = "Nightly builds are pre-release and may be unstable.".into();
    }
    if upper.contains("OUTDATED") {
        warning = "The developers mark this build as outdated and recommend the nightly.".into();
    }
    let digest = text(asset, "digest");
    Version {
        source: "Selo".into(),
        source_url: format!("https://github.com/{}/releases", pick.repo),
        channel: channel.into(),
        version: if channel == "nightly" { format!("nightly {}", &text(asset, "updated_at").get(..10).unwrap_or("")) } else { text(rel, "tag_name") },
        date: text(asset, "updated_at").get(..10).unwrap_or("").to_string(),
        url: text(asset, "browser_download_url"),
        size: asset.get("size").and_then(Json::as_u64).unwrap_or(0),
        sha256: digest.strip_prefix("sha256:").unwrap_or("").to_string(),
        min_os: String::new(),
        notes: body.chars().take(1500).collect(),
        warning,
    }
}

fn is_unusable(rel: &Json) -> bool {
    let all = format!("{}\n{}", text(rel, "name"), text(rel, "body")).to_uppercase();
    all.contains("DO NOT USE") || all.contains("SIGN-IN IS BROKEN")
}

fn stable_tag(tag: &str) -> bool {
    let t = tag.to_lowercase();
    !(t.contains("alpha") || t.contains("beta") || t.contains("rc") || t == "nightly")
}

/// Stable: the newest non-pre-release whose tag is not alpha/beta/rc; if the
/// developers mark it unusable, no stable is offered (we do not fall back to an
/// older one). Nightly: the release tagged "nightly" (rolling; its asset date
/// is the version shown).
/// From Selo's releases.json (GitHub's API only when the site does not
/// answer: it allows an address 60 requests an hour).
async fn picks() -> Vec<App> {
    let mut out = Vec::new();
    let manifest = crate::release::manifest().await;
    let mut cache: BTreeMap<&str, Vec<Json>> = BTreeMap::new();
    for pick in PICKS {
        if !cache.contains_key(pick.repo) {
            let list = match crate::release::of(pick.repo, manifest.as_ref()).await {
                Ok(Json::Array(list)) => list,
                Ok(_) => Vec::new(),
                Err(e) => { logf!("store: {}: {e}", pick.repo); Vec::new() }
            };
            cache.insert(pick.repo, list);
        }
        let releases = &cache[pick.repo];
        let asset_of = |rel: &Json| -> Option<Json> {
            rel.get("assets")?.as_array()?.iter().find(|a| {
                let n = text(a, "name");
                if pick.asset.starts_with('.') { n.ends_with(pick.asset) } else { n == pick.asset }
            }).cloned()
        };
        let mut versions = Vec::new();
        if let Some(rel) = releases.iter().find(|r| r.get("draft") != Some(&Json::Bool(true))
            && r.get("prerelease") != Some(&Json::Bool(true)) && stable_tag(&text(r, "tag_name")))
        {
            if !is_unusable(rel) {
                if let Some(a) = asset_of(rel) {
                    versions.push(release_version(rel, &a, "stable", pick));
                }
            }
        }
        if pick.nightly {
            if let Some(rel) = releases.iter().find(|r| text(r, "tag_name") == "nightly") {
                if let Some(a) = asset_of(rel) {
                    versions.push(release_version(rel, &a, "nightly", pick));
                }
            }
        }
        if versions.is_empty() {
            continue;
        }
        out.push(App {
            key: format!("{}|{}", pick.bundle_id, pick.asset),
            bundle_id: pick.bundle_id.into(), name: pick.name.into(), developer: pick.developer.into(),
            subtitle: pick.subtitle.into(), description: pick.description.into(), icon: pick.icon.into(),
            tint: String::new(), category: pick.category.into(), featured: true, recommended: pick.recommended,
            screenshots: Vec::new(), versions,
        });
    }
    out
}

/// Fetches everything (concurrently); falls back to the cached catalog for
/// sources that do not answer.
async fn refresh() -> (Vec<App>, Vec<Source>) {
    let http = http::client();
    let mut list = sources();
    let fetches = list.iter().map(|s| {
        let http = http.clone();
        let s = s.clone();
        async move {
            let doc = match get(&http, &s.url, "application/json").await {
                Ok(r) if r.status().is_success() => r.json::<Json>().await.map_err(|e| format!("not an AltSource: {e}")),
                Ok(r) => Err(format!("the source answered HTTP {}", r.status())),
                Err(e) => Err(format!("could not reach the source ({e})")),
            };
            if let Err(e) = &doc {
                logf!("store: {}: {e}", s.url);
            }
            (s, doc)
        }
    });
    let (picked, results) = tokio::join!(picks(), futures_util::future::join_all(fetches));
    let cached = cached_catalog();
    let mut merged: BTreeMap<String, App> = BTreeMap::new();
    for app in picked {
        merged.insert(app.key.clone(), app);
    }
    if !merged.values().any(|a| a.featured) {
        for app in cached.iter().filter(|a| a.featured) {
            merged.insert(app.key.clone(), app.clone());
        }
    }
    for (i, (source, doc)) in results.into_iter().enumerate() {
        let apps = match doc {
            Ok(doc) => {
                let (name, apps) = parse_source(&doc, &source);
                list[i].name = name;
                list[i].error.clear();
                apps
            }
            Err(e) => {
                list[i].error = e;
                cached.iter().filter(|a| a.versions.iter().any(|v| v.source_url == source.url)).cloned().collect()
            }
        };
        for app in apps {
            match merged.get_mut(&app.key) {
                Some(existing) if !existing.featured => {
                    for v in app.versions {
                        if !existing.versions.iter().any(|x| x.source_url == v.source_url && x.channel == v.channel) {
                            existing.versions.push(v);
                        }
                    }
                    if existing.icon.is_empty() {
                        existing.icon = app.icon;
                    }
                    if existing.screenshots.is_empty() {
                        existing.screenshots = app.screenshots;
                    }
                    if existing.category.is_empty() {
                        existing.category = app.category;
                    }
                }
                Some(_) => {}
                None => {
                    merged.insert(app.key.clone(), app);
                }
            }
        }
    }
    let catalog: Vec<App> = merged.into_values().collect();
    if let Ok(b) = serde_json::to_vec(&catalog) {
        let _ = std::fs::write(state::path("catalog.json"), b);
    }
    save_sources(&list);
    (catalog, list)
}

fn cached_catalog() -> Vec<App> {
    std::fs::read(state::path("catalog.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Where `download` keeps `v`.
fn cache_path(v: &Version) -> std::path::PathBuf {
    use sha2::{Digest, Sha256};
    let name = hex::encode(&Sha256::digest(format!("{}|{}|{}", v.url, v.version, v.date))[..12]);
    state::path("ipas").join(format!("{name}.ipa"))
}

/// SHA-256 of a file in hex, read 1 MiB at a time.
fn file_sha256(path: &std::path::Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let (mut hasher, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        rt::check_in();
        match file.read(&mut buf).ok()? {
            0 => return Some(hex::encode(hasher.finalize())),
            n => hasher.update(&buf[..n]),
        }
    }
}

/// Downloads `v` into Selo's ipas/ folder, reusing a complete earlier copy.
pub async fn download(v: &Version, progress: &dyn Fn(u64, u64)) -> Result<std::path::PathBuf, String> {
    use sha2::{Digest, Sha256};
    use std::io::Write;
    let dir = state::path("ipas");
    crate::rootshell::files::make_dirs(&dir).map_err(|e| e.to_string())?;
    let path = cache_path(v);
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if let Ok(meta) = std::fs::metadata(&path) {
        let size_ok = v.size == 0 || meta.len() == v.size;
        // A piece at a time: never the whole IPA in memory.
        let sha_ok = v.sha256.is_empty() || rt::block_in_place(|| file_sha256(&path))
            .is_some_and(|h| h == v.sha256.to_lowercase());
        if size_ok && sha_ok {
            return Ok(path);
        }
    }
    let mut resp = http::client().get(&v.url).timeout(Duration::from_secs(1800)).send().await
        .map_err(|e| format!("download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("download failed: HTTP {}", resp.status()));
    }
    let total = resp.content_length().unwrap_or(v.size);
    // Streamed to disk a mebibyte at a time.
    let partial = dir.join(format!("{name}.part"));
    let file = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
    let mut file = std::io::BufWriter::with_capacity(1 << 20, file);
    let mut hasher = Sha256::new();
    let (mut done, mut head) = (0u64, Vec::new());
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("download broke: {e}"))? {
        if head.len() < 2 {
            head.extend_from_slice(&chunk[..chunk.len().min(2)]);
        }
        hasher.update(&chunk);
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        progress(done, total);
    }
    let fail = |e: String| { let _ = std::fs::remove_file(&partial); Err(e) };
    if let Err(e) = file.into_inner().map_err(|e| e.error().to_string()) {
        return fail(format!("cannot save the download ({e})"));
    }
    if v.size > 0 && done != v.size {
        return fail(format!("download incomplete ({done} of {} bytes)", v.size));
    }
    if !v.sha256.is_empty() && hex::encode(hasher.finalize()) != v.sha256.to_lowercase() {
        return fail("the download does not match its published SHA-256".into());
    }
    if head.get(..2) != Some(b"PK") {
        return fail("the download is not an IPA".into());
    }
    crate::rootshell::files::replace(&partial, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

impl Version {
    /// A version known only by its address (an app whose kept IPA is gone).
    pub fn download_only(url: &str, version: &str) -> Version {
        Version { source: String::new(), source_url: String::new(), channel: String::new(), version: version.into(),
                  date: String::new(), url: url.into(), size: 0, sha256: String::new(), min_os: String::new(),
                  notes: String::new(), warning: String::new() }
    }
}

/// The catalog and the sources: the one saved, or fetched again.
pub async fn catalog(reload: bool) -> Result<Json, String> {
    let (apps, list) = if reload || cached_catalog().is_empty() {
        super::step("Loading the sources");
        refresh().await
    } else {
        (cached_catalog(), sources())
    };
    let suggested = suggested(&list);
    Ok(json!({"apps": apps, "sources": list, "suggested": suggested}))
}

/// Adds an AltSource once it answers as one.
pub async fn add_source(url: &str) -> Result<Json, String> {
    let url = url.trim();
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("A source's address starts with https://.".into());
    }
    let mut list = sources();
    if list.iter().any(|s| s.url == url) {
        return Err("This source is already in the list.".into());
    }
    super::step("Checking the source");
    let resp = get(&http::client(), url, "application/json").await.map_err(|e| format!("Could not reach the source ({e})."))?;
    if !resp.status().is_success() {
        return Err(format!("The source answered HTTP {}.", resp.status()));
    }
    let doc: Json = resp.json().await.map_err(|_| "That address is not an AltSource.".to_string())?;
    let source = Source { url: url.into(), name: String::new(), error: String::new() };
    let (name, apps) = parse_source(&doc, &source);
    if apps.is_empty() && doc.get("apps").is_none() {
        return Err("That address is not an AltSource.".into());
    }
    list.push(Source { name, ..source });
    save_sources(&list);
    catalog(true).await
}

pub fn remove_source(url: &str) -> Result<Json, String> {
    let mut list = sources();
    list.retain(|s| s.url != url);
    save_sources(&list);
    let catalog: Vec<App> = cached_catalog().into_iter().filter_map(|mut a| {
        a.versions.retain(|v| v.source_url != url);
        (!a.versions.is_empty()).then_some(a)
    }).collect();
    if let Ok(b) = serde_json::to_vec(&catalog) {
        let _ = std::fs::write(state::path("catalog.json"), b);
    }
    let suggested = suggested(&list);
    Ok(json!({"apps": catalog, "sources": list, "suggested": suggested}))
}

/// An app of the saved catalog and its version from `source` on `channel`.
pub fn find(key: &str, source: &str, channel: &str) -> Result<(App, Version), String> {
    let app = cached_catalog().into_iter().find(|a| a.key == key).ok_or("This app is no longer in the catalog.")?;
    let version = app.versions.iter().find(|v| v.source_url == source && v.channel == channel).cloned()
        .ok_or("This version is no longer offered.")?;
    Ok((app, version))
}

/// The catalog's version for an installed app: the same app from the same
/// source and channel.
pub fn offer(e: &Installed) -> Option<Version> {
    offer_in(&cached_catalog(), e)
}

fn offer_in(catalog: &[App], e: &Installed) -> Option<Version> {
    if e.store_key.is_empty() {
        return None;
    }
    catalog.iter().find(|a| a.key == e.store_key)?.versions.iter()
        .find(|v| v.source_url == e.origin && v.channel == e.channel).cloned()
}

/// Installed apps whose source offers another version: bundle id → version.
pub fn updates(list: &[Installed]) -> BTreeMap<String, String> {
    let catalog = cached_catalog();
    list.iter().filter_map(|e| {
        let v = offer_in(&catalog, e)?;
        (!v.version.is_empty() && v.version != e.version).then(|| (e.bundle_id.clone(), v.version))
    }).collect()
}

/// An AltSource of apps Selo keeps the IPAs of (034): a folder with the
/// source's apps.json and the IPAs, for the user to put on a web server at
/// `base_url` (each IPA's link is `base_url` + its file name).
pub fn make_source(name: &str, identifier: &str, base_url: &str, bundle_ids: &[String], folder: &str) -> Result<Json, String> {
    let (name, base_url) = (name.trim(), base_url.trim().trim_end_matches('/'));
    if name.is_empty() || !base_url.starts_with("http") {
        return Err("The source needs a name and the link where it will be (https://…).".into());
    }
    let dir = std::path::Path::new(folder).join(name.replace('/', "-"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut apps = Vec::new();
    for e in super::apps::installed().into_iter().filter(|e| bundle_ids.contains(&e.bundle_id)) {
        let ipa = std::path::Path::new(&e.ipa_path);
        let Ok(meta) = std::fs::metadata(ipa) else { continue };
        let file = format!("{}-{}.ipa", e.original_id, e.version).replace(['/', ' '], "-");
        let target = dir.join(&file);
        if std::fs::hard_link(ipa, &target).is_err() {
            std::fs::copy(ipa, &target).map_err(|e| e.to_string())?;
        }
        let date = super::apps::date(e.installed_at);
        apps.push(json!({
            "name": e.name, "bundleIdentifier": e.original_id, "developerName": "", "iconURL": e.icon_url,
            "localizedDescription": "",
            "versions": [{"version": e.version, "date": date, "downloadURL": format!("{base_url}/{file}"), "size": meta.len()}],
        }));
    }
    if apps.is_empty() {
        return Err("None of these apps has its IPA kept by Selo.".into());
    }
    let identifier = if identifier.trim().is_empty() { format!("io.github.selo.{}", name.to_lowercase().replace(' ', "-")) }
                     else { identifier.trim().to_string() };
    let source = json!({"name": name, "identifier": identifier, "sourceURL": format!("{base_url}/apps.json"),
                        "apps": apps, "news": []});
    let text = serde_json::to_vec_pretty(&source).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("apps.json"), text).map_err(|e| e.to_string())?;
    logf!("source: made {name} with {} apps", apps.len());
    Ok(json!({"path": dir}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versions_and_legacy() {
        let doc: Json = serde_json::json!({"name": "Demo", "apps": [
            {"name": "A", "bundleIdentifier": "a.b", "versions": [{"version": "2", "downloadURL": "https://x/a.ipa", "size": 5}]},
            {"name": "B", "bundleIdentifier": "c.d", "version": "1", "downloadURL": "https://x/b.ipa"},
            {"name": "C", "bundleIdentifier": ""}
        ]});
        let src = Source { url: "https://s".into(), name: "S".into(), error: String::new() };
        let (name, apps) = parse_source(&doc, &src);
        assert_eq!(name, "Demo");
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].versions[0].version, "2");
        assert_eq!(apps[1].versions[0].url, "https://x/b.ipa");
    }

    #[test]
    fn beta_tracks() {
        let doc: Json = serde_json::json!({"apps": [{"name": "S", "bundleIdentifier": "s",
            "versions": [{"version": "0.6.4", "downloadURL": "https://x/s.ipa"}],
            "releaseChannels": [
                {"track": "nightly", "releases": [{"version": "0.7.0-2", "downloadURL": "https://x/n.ipa"}]},
                {"track": "Alpha", "releases": [{"version": "0.7.0-1", "downloadURL": "https://x/a.ipa"}]},
                {"track": "stable", "releases": [{"version": "0.6.4", "downloadURL": "https://x/s.ipa"}]},
                {"track": "empty", "releases": []}]},
            {"name": "T", "bundleIdentifier": "t", "releaseChannels": [
                {"track": "stable", "releases": [{"version": "1", "downloadURL": "https://x/t.ipa"}]}]}]});
        let src = Source { url: "https://s".into(), name: "S".into(), error: String::new() };
        let (_, apps) = parse_source(&doc, &src);
        let channels: Vec<(&str, &str)> = apps[0].versions.iter().map(|v| (v.channel.as_str(), v.version.as_str())).collect();
        assert_eq!(channels, [("", "0.6.4"), ("nightly", "0.7.0-2"), ("alpha", "0.7.0-1")]);
        assert!(apps[0].versions[0].warning.is_empty() && !apps[0].versions[1].warning.is_empty());
        assert_eq!(apps[1].versions[0].channel, "");
    }

    #[test]
    fn screenshots_in_every_format() {
        let doc: Json = serde_json::json!({"apps": [
            {"name": "A", "bundleIdentifier": "a", "downloadURL": "https://x/a.ipa",
             "screenshots": ["https://s/1.png", {"imageURL": "https://s/2.png", "width": 1, "height": 2}]},
            {"name": "B", "bundleIdentifier": "b", "downloadURL": "https://x/b.ipa",
             "screenshots": {"ipad": [{"imageURL": "https://s/pad.png"}], "iphone": ["https://s/phone.png"]}},
            {"name": "C", "bundleIdentifier": "c", "downloadURL": "https://x/c.ipa", "category": "Games",
             "screenshotURLs": ["https://s/old.png", "file:///etc/passwd"]}
        ]});
        let src = Source { url: "https://s".into(), name: "S".into(), error: String::new() };
        let (_, apps) = parse_source(&doc, &src);
        assert_eq!(apps[0].screenshots, ["https://s/1.png", "https://s/2.png"]);
        assert_eq!(apps[1].screenshots, ["https://s/phone.png", "https://s/pad.png"]);
        assert_eq!(apps[2].screenshots, ["https://s/old.png"]);
        assert_eq!(apps[2].category, "games");
    }

    /// A connection lost at once is tried again; the answer after it counts.
    #[test]
    fn a_lost_connection_is_tried_again() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (first, _) = listener.accept().unwrap();
            drop(first);
            let (mut second, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = second.read(&mut buf);
            second.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").unwrap();
        });
        rt::block_on(async move {
            let started = std::time::Instant::now();
            let r = get(&http::Client::builder().build(), &format!("http://127.0.0.1:{port}/apps.json"), "application/json").await.unwrap();
            assert!(r.status().is_success());
            assert!(started.elapsed() >= Duration::from_secs(1));
            // Nothing listening at all: an error with its cause, after the tries.
            let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
            let e = get(&http::Client::builder().build(), &format!("http://127.0.0.1:{closed}/"), "application/json").await.unwrap_err();
            assert!(e.contains("refused"), "{e}");
        });
        server.join().unwrap();
    }

    #[test]
    fn updates_come_from_the_same_source_and_channel() {
        let v = |source: &str, channel: &str, version: &str| Version { source_url: source.into(), channel: channel.into(),
                                                                         ..Version::download_only("https://x/a.ipa", version) };
        let app = App { key: "a".into(), bundle_id: "a".into(), name: "A".into(), developer: String::new(),
                        subtitle: String::new(), description: String::new(), icon: String::new(), tint: String::new(),
                        category: String::new(), featured: false, recommended: false, screenshots: Vec::new(),
                        versions: vec![v("s1", "", "2"), v("s1", "nightly", "3"), v("s2", "", "9")] };
        let e = Installed { bundle_id: "a.T".into(), store_key: "a".into(), origin: "s1".into(), version: "1".into(),
                            ..Default::default() };
        assert_eq!(offer_in(std::slice::from_ref(&app), &e).map(|v| v.version), Some("2".into()));
        let nightly = Installed { channel: "nightly".into(), ..e.clone() };
        assert_eq!(offer_in(std::slice::from_ref(&app), &nightly).map(|v| v.version), Some("3".into()));
        assert_eq!(offer_in(&[app], &Installed { store_key: String::new(), ..e }).map(|v| v.version), None);
    }

    #[test]
    fn unusable_and_tags() {
        assert!(is_unusable(&serde_json::json!({"name": "0.6.4 (DO NOT USE)", "body": ""})));
        assert!(!stable_tag("0.7.0-alpha"));
        assert!(stable_tag("3.8.0"));
    }
}
