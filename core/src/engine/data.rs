//! What is on the device besides apps: an app's data backed up and
//! restored through house_arrest (030), crash reports and the system log
//! (031). Backups and recorded logs stay in Selo's private folder; the app
//! shares them.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{progress, step};
use crate::device::services;
use crate::{logf, state};

/// Folders of a container a backup leaves out: the system rebuilds them.
const SKIPPED: [&str; 3] = ["/Library/Caches/", "/tmp/", "/SystemData/"];

fn backups_dir() -> PathBuf {
    state::path("backups")
}

fn logs_dir() -> PathBuf {
    state::path("logs")
}

fn stamp() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let (y, m, d) = crate::der::civil_from_days((now / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}-{:02}{:02}{:02}", now / 3600 % 24, now / 60 % 60, now % 60)
}

/// Files in `dir`, newest first: name, path, size.
fn listed(dir: &Path) -> Value {
    let mut files: Vec<(String, PathBuf, u64, std::time::SystemTime)> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((e.file_name().to_string_lossy().into_owned(), e.path(), m.len(), m.modified().ok()?))
        }).collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.3));
    Value::Array(files.into_iter().map(|(name, path, size, _)| json!({"name": name, "path": path, "size": size})).collect())
}

/// A file Selo made in one of its folders, by name (never a path elsewhere).
fn own_file(dir: &Path, name: &str) -> Result<PathBuf, String> {
    if name.contains('/') || name.starts_with('.') {
        return Err("Selo has no such file.".into());
    }
    Ok(dir.join(name))
}

// --- app data ----------------------------------------------------------------

/// The app's container (Documents, Library) into a zip.
pub async fn backup(bundle_id: &str) -> Result<Value, String> {
    let (session, _) = super::device_session().await?;
    step("Reading the app's files");
    let mut afc = services::app_container(&session, bundle_id, false).await
        .map_err(|e| format!("Selo cannot open this app's data ({e}). Only apps signed for development can be backed up."))?;
    let files: Vec<(String, u64)> = afc.files("").await?.into_iter()
        .filter(|(p, _)| !SKIPPED.iter().any(|s| p.starts_with(s))).collect();
    let total: u64 = files.iter().map(|(_, size)| size).sum();
    std::fs::create_dir_all(backups_dir()).map_err(|e| e.to_string())?;
    let path = backups_dir().join(format!("{bundle_id}-{}.zip", stamp()));
    let written = async {
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(file));
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(1)).large_file(true);
        let mut done = 0u64;
        for (file, size) in &files {
            zip.start_file(file.trim_start_matches('/'), options).map_err(|e| e.to_string())?;
            afc.copy_out(file, &mut zip, u64::MAX).await?;
            done += size;
            progress(format!("Backing up {} of {} MB", done / 1_000_000, total / 1_000_000),
                     (done * 100).checked_div(total).unwrap_or(100) as u32);
        }
        zip.finish().map_err(|e| e.to_string())?;
        Ok::<_, String>(())
    }.await;
    if let Err(e) = written {
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    logf!("backup: {bundle_id}: {} files, {total} bytes", files.len());
    Ok(json!(format!("Backed up {} files ({} MB): Settings › Backups.", files.len(), total.div_ceil(1_000_000))))
}

/// A backup's files written back into the app's container (over what is
/// there; files the backup does not have stay).
pub async fn restore(bundle_id: &str, path: &str) -> Result<Value, String> {
    let file = std::fs::File::open(path).map_err(|_| "That backup cannot be read.".to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| "That is not a backup (a zip).".to_string())?;
    let (session, _) = super::device_session().await?;
    let mut afc = services::app_container(&session, bundle_id, false).await
        .map_err(|e| format!("Selo cannot open this app's data ({e})."))?;
    let count = zip.len();
    for i in 0..count {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(name) = entry.enclosed_name().map(|p| p.to_string_lossy().replace('\\', "/")) else { continue };
        if entry.is_dir() || !(name.starts_with("Documents/") || name.starts_with("Library/")) {
            continue;
        }
        let remote = format!("/{name}");
        afc.make_parents(&remote).await;
        let size = entry.size();
        afc.write_file(&remote, &mut entry, size, &mut |_, _| {}).await?;
        progress(format!("Restoring {} of {count}", i + 1), ((i + 1) * 100 / count) as u32);
    }
    logf!("backup: restored {count} entries into {bundle_id}");
    Ok(json!("Restored. Open the app again to see its data."))
}

pub fn backups() -> Result<Value, String> {
    Ok(listed(&backups_dir()))
}

pub fn delete_backup(name: &str) -> Result<Value, String> {
    std::fs::remove_file(own_file(&backups_dir(), name)?).map_err(|e| e.to_string())?;
    Ok(json!("Deleted."))
}

// --- crash reports -------------------------------------------------------------

/// The device's crash reports, newest name last.
pub async fn crash_logs() -> Result<Value, String> {
    let (session, _) = super::device_session().await?;
    let mut afc = services::crash_reports(&session).await?;
    let files = afc.files("").await?;
    Ok(Value::Array(files.into_iter().filter(|(p, _)| [".ips", ".crash", ".log"].iter().any(|e| p.ends_with(e)))
        .map(|(path, size)| json!({"path": path, "name": path.rsplit('/').next().unwrap_or(&path), "size": size})).collect()))
}

/// One crash report, copied into Selo (to read and share).
pub async fn crash_log(remote: &str) -> Result<Value, String> {
    let (session, _) = super::device_session().await?;
    let mut afc = services::crash_reports(&session).await?;
    let mut data = Vec::new();
    afc.copy_out(remote, &mut data, 16 << 20).await?;
    let dir = state::path("crashes");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(remote.rsplit('/').next().unwrap_or("crash.ips"));
    std::fs::write(&path, &data).map_err(|e| e.to_string())?;
    Ok(json!({"path": path, "text": String::from_utf8_lossy(&data[..data.len().min(512 << 10)])}))
}

pub async fn delete_crash_log(remote: &str) -> Result<Value, String> {
    let (session, _) = super::device_session().await?;
    services::crash_reports(&session).await?.remove(remote).await?;
    Ok(json!("Deleted."))
}

// --- the system log ---------------------------------------------------------------

/// Resets "stops itself" however the recording ends.
struct Recording;

impl Drop for Recording {
    fn drop(&mut self) {
        super::stops_itself(false);
    }
}

/// Records the device's log into a file until the user stops it; only the
/// lines with `filter` in them (any case) when it is not empty.
pub async fn record_log(filter: &str) -> Result<Value, String> {
    let (session, _) = super::device_session().await?;
    let mut log = services::syslog(&session).await?;
    std::fs::create_dir_all(logs_dir()).map_err(|e| e.to_string())?;
    let path = logs_dir().join(format!("device-{}.log", stamp()));
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).map_err(|e| e.to_string())?);
    let filter = filter.trim().to_lowercase();
    let _recording = Recording;
    super::stops_itself(true);
    step("Recording the device's log. Tap Stop when you are done.");
    let (mut pending, mut kept, mut shown) = (Vec::<u8>::new(), 0u64, std::time::Instant::now());
    let ended = loop {
        let stop = async {
            while !super::cancelled() {
                crate::rt::time::sleep(std::time::Duration::from_millis(200)).await;
            }
        };
        let bytes = tokio::select! {
            bytes = log.read_some() => bytes,
            () = stop => break None,
        };
        let bytes = match bytes {
            Ok(b) => b,
            Err(e) => break Some(e),
        };
        pending.extend(bytes.into_iter().filter(|b| *b != 0));
        while let Some(end) = pending.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let text = String::from_utf8_lossy(&line);
            if filter.is_empty() || text.to_lowercase().contains(&filter) {
                out.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
                kept += 1;
                if shown.elapsed().as_millis() > 500 {
                    step(format!("{kept} lines. {}", text.trim().chars().take(120).collect::<String>()));
                    shown = std::time::Instant::now();
                }
            }
        }
    };
    out.flush().map_err(|e| e.to_string())?;
    if let Some(e) = ended {
        logf!("log: the device ended the log ({e})");
    }
    Ok(json!(format!("{kept} lines recorded: Settings › Device Log.")))
}

pub fn logs() -> Result<Value, String> {
    Ok(listed(&logs_dir()))
}

pub fn delete_log(name: &str) -> Result<Value, String> {
    std::fs::remove_file(own_file(&logs_dir(), name)?).map_err(|e| e.to_string())?;
    Ok(json!("Deleted."))
}
