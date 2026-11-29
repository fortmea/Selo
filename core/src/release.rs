//! Selo's own releases on GitHub: which one the installer installs, and
//! whether the app has a newer one to update itself to (specs/012-self-update).

use std::cmp::Ordering;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::http;

/// Selo's releases and the catalog picks', published with the site by
/// .github/workflows/pages.yml: GitHub's API allows an address 60 requests
/// an hour without a token, and devices behind one address ran out.
const MANIFEST: &str = "https://fortmea.github.io/Selo/releases.json";
const PACKAGE: &str = "Selo.ipa";

/// A release's version ("0.1.0-alpha.6", from the tag "v0.1.0-alpha.6"),
/// ordered as semantic versions: numbers first, then a release above its
/// prereleases, prerelease parts compared as numbers when both are.
#[derive(Debug, Clone)]
pub struct Version {
    core: Vec<u64>,
    pre: Vec<String>,
}

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.trim().trim_start_matches('v');
        let (core, pre) = text.split_once('-').map_or((text, ""), |(c, p)| (c, p));
        let core: Vec<u64> = core.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let pre = if pre.is_empty() { Vec::new() } else { pre.split('.').map(str::to_string).collect() };
        (!core.is_empty()).then_some(Version { core, pre })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let len = self.core.len().max(other.core.len());
        let at = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
        for i in 0..len {
            match at(&self.core, i).cmp(&at(&other.core, i)) {
                Ordering::Equal => {}
                o => return o,
            }
        }
        match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Greater,
            (false, true) => return Ordering::Less,
            _ => {}
        }
        for (a, b) in self.pre.iter().zip(&other.pre) {
            let o = match (a.parse::<u64>(), b.parse::<u64>()) {
                (Ok(x), Ok(y)) => x.cmp(&y),
                (Ok(_), Err(_)) => Ordering::Less,
                (Err(_), Ok(_)) => Ordering::Greater,
                _ => a.cmp(b),
            };
            if o != Ordering::Equal {
                return o;
            }
        }
        self.pre.len().cmp(&other.pre.len())
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The releases that carry Selo.ipa: version and download address.
fn packages(releases: &Value) -> Vec<(Version, String, bool)> {
    releases.as_array().into_iter().flatten().filter(|r| r["draft"] != true).filter_map(|r| {
        let url = r["assets"].as_array()?.iter().find(|x| x["name"] == PACKAGE)?["browser_download_url"].as_str()?;
        let version = Version::parse(r["tag_name"].as_str()?)?;
        Some((version, url.to_string(), r["prerelease"] == true))
    }).collect()
}

/// What the installer installs: the newest stable release, else the newest
/// prerelease.
pub fn install_url(releases: &Value) -> Option<String> {
    let list = packages(releases);
    let newest = |stable: bool| list.iter().filter(|(_, _, pre)| !*pre || !stable).max_by(|a, b| a.0.cmp(&b.0));
    newest(true).or_else(|| newest(false)).map(|(_, url, _)| url.clone())
}

/// A version newer than `current` to update to: a stable build follows
/// stable releases only; a prerelease build follows prereleases too.
pub fn update_for(releases: &Value, current: &str) -> Option<(String, String)> {
    let current = Version::parse(current)?;
    packages(releases).into_iter()
        .filter(|(v, _, pre)| *v > current && (current.is_prerelease() || !*pre))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(v, url, _)| (format_version(&v), url))
}

/// The download address of exactly `version` (to sign Selo again as it is).
pub fn url_for(releases: &Value, version: &str) -> Option<String> {
    let wanted = Version::parse(version)?;
    packages(releases).into_iter().find(|(v, _, _)| *v == wanted).map(|(_, url, _)| url)
}

fn format_version(v: &Version) -> String {
    let core: Vec<String> = v.core.iter().map(u64::to_string).collect();
    if v.pre.is_empty() { core.join(".") } else { format!("{}-{}", core.join("."), v.pre.join(".")) }
}

/// releases.json, when the site answers.
pub async fn manifest() -> Option<Value> {
    let answer = http::client().get(MANIFEST).send().await.and_then(|r| r.error_for_status());
    match answer {
        Ok(r) => r.json::<Value>().await.ok().filter(|v| v["selo"].is_array()),
        Err(e) => {
            crate::logf!("release: releases.json: {e}");
            None
        }
    }
}

/// The releases of `repo` (GitHub's shape, newest first): from
/// releases.json when it has them, else from GitHub's API.
pub async fn of(repo: &str, manifest: Option<&Value>) -> Result<Value, String> {
    let listed = manifest.map(|m| if repo == "fortmea/Selo" { &m["selo"] } else { &m["picks"][repo] });
    if let Some(list) = listed.filter(|l| l.is_array()) {
        return Ok(list.clone());
    }
    let url = format!("https://api.github.com/repos/{repo}/releases?per_page=30");
    let resp = http::client().get(&url).header("Accept", "application/vnd.github+json").send().await
        .map_err(|e| format!("GitHub did not answer: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub answered HTTP {} (it allows 60 requests an hour; try again later).", resp.status()));
    }
    resp.json().await.map_err(|e| format!("GitHub's answer was unreadable: {e}"))
}

/// Selo's releases, newest first.
pub async fn list() -> Result<Value, String> {
    of("fortmea/Selo", manifest().await.as_ref()).await
}

/// Downloads `url` into `path`.
pub async fn download(url: &str, path: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    use std::io::Write;
    crate::logf!("release: downloading {url}");
    let mut resp = http::client().get(url).timeout(Duration::from_secs(1800)).send().await
        .and_then(|r| r.error_for_status()).map_err(|e| format!("The download failed: {e}"))?;
    let total = resp.content_length().unwrap_or(0);
    let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut done = 0u64;
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("The download broke: {e}"))? {
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        progress(done, total.max(done));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v(t: &str) -> Version {
        Version::parse(t).unwrap()
    }

    #[test]
    fn versions_are_ordered_as_semver() {
        assert!(v("v0.1.0-alpha.10") > v("0.1.0-alpha.9"));
        assert!(v("0.1.0") > v("0.1.0-alpha.9"));
        assert!(v("0.1.0-beta.1") > v("0.1.0-alpha.9"));
        assert!(v("0.2.0-alpha.1") > v("0.1.0"));
        assert!(v("1.0") == v("1.0.0"));
        assert!(Version::parse("nightly").is_none());
    }

    fn releases() -> Value {
        let asset = |t: &str| json!({"name": "Selo.ipa", "browser_download_url": format!("https://x/{t}/Selo.ipa")});
        json!([
            {"tag_name": "v0.2.0-alpha.1", "prerelease": true, "draft": false, "assets": [asset("0.2.0-alpha.1")]},
            {"tag_name": "v0.1.1", "prerelease": false, "draft": true, "assets": [asset("draft")]},
            {"tag_name": "v0.1.0", "prerelease": false, "draft": false, "assets": [asset("0.1.0")]},
            {"tag_name": "v0.1.0-alpha.6", "prerelease": true, "draft": false, "assets": [asset("0.1.0-alpha.6")]},
            {"tag_name": "v0.0.9", "prerelease": false, "draft": false, "assets": [{"name": "other.zip"}]},
        ])
    }

    /// releases.json answers for Selo and for each pick, with no request.
    #[test]
    fn the_manifest_answers_first() {
        let manifest = json!({"selo": releases(), "picks": {"LiveContainer/LiveContainer": [{"tag_name": "nightly"}]}});
        let selo = crate::rt::block_on(of("fortmea/Selo", Some(&manifest))).unwrap();
        assert_eq!(install_url(&selo).as_deref(), Some("https://x/0.1.0/Selo.ipa"));
        let lc = crate::rt::block_on(of("LiveContainer/LiveContainer", Some(&manifest))).unwrap();
        assert_eq!(lc[0]["tag_name"], "nightly");
    }

    #[test]
    fn the_installer_takes_stable_first() {
        assert_eq!(install_url(&releases()).as_deref(), Some("https://x/0.1.0/Selo.ipa"));
        let only_pre = json!([releases()[3].clone()]);
        assert_eq!(install_url(&only_pre).as_deref(), Some("https://x/0.1.0-alpha.6/Selo.ipa"));
        assert_eq!(install_url(&json!([])), None);
    }

    #[test]
    fn updates_follow_the_build_channel() {
        let r = releases();
        assert_eq!(update_for(&r, "0.1.0-alpha.6").map(|u| u.0).as_deref(), Some("0.2.0-alpha.1"));
        assert_eq!(update_for(&r, "0.0.5").map(|u| u.0).as_deref(), Some("0.1.0"));
        assert_eq!(update_for(&r, "0.1.0"), None);
        assert_eq!(update_for(&r, "0.2.0-alpha.1"), None);
        assert_eq!(update_for(&r, "unknown"), None);
        assert_eq!(url_for(&r, "0.1.0-alpha.6").as_deref(), Some("https://x/0.1.0-alpha.6/Selo.ipa"));
        assert_eq!(url_for(&r, "0.1.1"), None);
    }
}
