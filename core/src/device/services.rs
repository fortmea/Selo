// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! Lockdown-style services reached through RSD ("*.shim.remote"): u32 BE
//! length + XML plist, opened with the RSDCheckin exchange. On top: AFC,
//! installation_proxy, house_arrest and lockdown GetValue.

use plist::{Dictionary, Value};
use super::session::Session;
use super::tcp::TcpConn;

pub const LOCKDOWN: &[&str] = &["com.apple.mobile.lockdown.remote.trusted", "com.apple.mobile.lockdown.remote.untrusted"];
pub const AFC: &[&str] = &["com.apple.afc.shim.remote"];
pub const MISAGENT: &[&str] = &["com.apple.misagent.shim.remote"];
pub const INSTALL: &[&str] = &["com.apple.mobile.installation_proxy.shim.remote"];
pub const HOUSE_ARREST: &[&str] = &["com.apple.mobile.house_arrest.shim.remote"];
pub const CRASH_MOVER: &[&str] = &["com.apple.crashreportmover.shim.remote"];
pub const CRASH_COPY: &[&str] = &["com.apple.crashreportcopymobile.shim.remote"];
pub const SYSLOG: &[&str] = &["com.apple.syslog_relay.shim.remote"];

fn io(e: std::io::Error) -> String {
    e.to_string()
}

pub struct ServiceConn {
    conn: TcpConn,
}

impl ServiceConn {
    pub async fn open(session: &Session, names: &[&str]) -> Result<ServiceConn, String> {
        let conn = session.connect(names).await?;
        let mut s = ServiceConn { conn };
        let mut checkin = Dictionary::new();
        checkin.insert("Label".into(), Value::String("Selo".into()));
        checkin.insert("ProtocolVersion".into(), Value::String("2".into()));
        checkin.insert("Request".into(), Value::String("RSDCheckin".into()));
        s.send(&checkin).await?;
        let first = s.recv().await?;
        if first.get("Request").and_then(Value::as_string) != Some("RSDCheckin") {
            return Err(format!("unexpected RSDCheckin answer: {first:?}"));
        }
        let second = s.recv().await?;
        if let Some(e) = second.get("Error") {
            return Err(format!("the device refused {}: {e:?}", names[0]));
        }
        if second.get("Request").and_then(Value::as_string) != Some("StartService") {
            return Err(format!("unexpected StartService answer: {second:?}"));
        }
        Ok(s)
    }

    pub async fn send(&mut self, value: &Dictionary) -> Result<(), String> {
        let mut body = Vec::new();
        plist::to_writer_xml(&mut body, &Value::Dictionary(value.clone())).map_err(|e| e.to_string())?;
        let mut frame = (body.len() as u32).to_be_bytes().to_vec();
        frame.extend_from_slice(&body);
        self.conn.write_all(&frame).await.map_err(io)
    }

    pub async fn recv(&mut self) -> Result<Dictionary, String> {
        let head = self.conn.read_exact(4).await.map_err(io)?;
        let len = u32::from_be_bytes(head.try_into().unwrap()) as usize;
        if len == 0 || len > 64 << 20 {
            return Err(format!("bad plist length {len}"));
        }
        let body = self.conn.read_exact(len).await.map_err(io)?;
        plist::from_bytes::<Value>(&body)
            .map_err(|e| e.to_string())?
            .into_dictionary()
            .ok_or_else(|| "service answered with a non-dictionary".into())
    }

    pub async fn request(&mut self, value: &Dictionary) -> Result<Dictionary, String> {
        self.send(value).await?;
        self.recv().await
    }

    /// The next bytes of a service that streams them (syslog_relay).
    pub async fn read_some(&mut self) -> Result<Vec<u8>, String> {
        self.conn.read_some().await.map_err(io)
    }

    pub async fn read_exact(&mut self, n: usize) -> Result<Vec<u8>, String> {
        self.conn.read_exact(n).await.map_err(io)
    }
}

fn dict(pairs: &[(&str, Value)]) -> Dictionary {
    let mut d = Dictionary::new();
    for (k, v) in pairs {
        d.insert((*k).into(), v.clone());
    }
    d
}

// --- lockdown --------------------------------------------------------------

/// Some(true/false) for Developer Mode, None when the device does not say.
pub async fn developer_mode(session: &Session) -> Result<Option<bool>, String> {
    let mut s = ServiceConn::open(session, LOCKDOWN).await?;
    let reply = s.request(&dict(&[
        ("Label", Value::String("Selo".into())),
        ("Request", Value::String("GetValue".into())),
        ("Domain", Value::String("com.apple.security.mac.amfi".into())),
        ("Key", Value::String("DeveloperModeStatus".into())),
    ])).await?;
    Ok(reply.get("Value").and_then(Value::as_boolean))
}

// --- AFC -------------------------------------------------------------------

const AFC_MAGIC: &[u8; 8] = b"CFA6LPAA";
const OP_STATUS: u64 = 0x01;
const OP_DATA: u64 = 0x02;
const OP_READ_DIR: u64 = 0x03;
const OP_FILE_INFO: u64 = 0x0A;
const OP_REMOVE: u64 = 0x08;
const OP_MKDIR: u64 = 0x09;
const OP_OPEN: u64 = 0x0D;
const OP_READ: u64 = 0x0F;
const OP_OPEN_RESULT: u64 = 0x0E;
const OP_WRITE: u64 = 0x10;
const OP_CLOSE: u64 = 0x14;
pub const READ: u64 = 1;
pub const WRITE_TRUNCATE: u64 = 3;

pub struct Afc {
    s: ServiceConn,
    packet: u64,
}

impl Afc {
    pub async fn open(session: &Session) -> Result<Afc, String> {
        Ok(Afc { s: ServiceConn::open(session, AFC).await?, packet: 0 })
    }

    pub fn from_service(s: ServiceConn) -> Afc {
        Afc { s, packet: 0 }
    }

    async fn op(&mut self, op: u64, header_payload: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
        let this = 40 + header_payload.len() as u64;
        let total = this + data.len() as u64;
        let mut out = AFC_MAGIC.to_vec();
        for v in [total, this, self.packet, op] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(header_payload);
        out.extend_from_slice(data);
        self.packet += 1;
        self.s.conn.write_all(&out).await.map_err(io)?;
        let head = self.s.conn.read_exact(40).await.map_err(io)?;
        if &head[..8] != AFC_MAGIC {
            return Err("bad AFC reply".into());
        }
        let entire = u64::from_le_bytes(head[8..16].try_into().unwrap());
        let rop = u64::from_le_bytes(head[32..40].try_into().unwrap());
        if !(40..=(64 << 20)).contains(&entire) {
            return Err(format!("bad AFC length {entire}"));
        }
        let body = if entire > 40 { self.s.conn.read_exact((entire - 40) as usize).await.map_err(io)? } else { Vec::new() };
        match rop {
            OP_STATUS => {
                let code = body.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).unwrap_or(0);
                if code != 0 {
                    return Err(format!("AFC error {code} (operation 0x{op:X})"));
                }
                Ok(Vec::new())
            }
            OP_DATA | OP_OPEN_RESULT => Ok(body),
            other => Err(format!("unexpected AFC reply 0x{other:X}")),
        }
    }

    fn path(p: &str) -> Vec<u8> {
        let mut v = p.as_bytes().to_vec();
        v.push(0);
        v
    }

    pub async fn mkdir(&mut self, path: &str) -> Result<(), String> {
        self.op(OP_MKDIR, &Self::path(path), &[]).await.map(|_| ())
    }

    pub async fn remove(&mut self, path: &str) -> Result<(), String> {
        self.op(OP_REMOVE, &Self::path(path), &[]).await.map(|_| ())
    }

    async fn fopen(&mut self, path: &str, mode: u64) -> Result<u64, String> {
        let mut payload = mode.to_le_bytes().to_vec();
        payload.extend_from_slice(&Self::path(path));
        let body = self.op(OP_OPEN, &payload, &[]).await?;
        body.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).ok_or_else(|| "AFC open without handle".into())
    }

    async fn fclose(&mut self, handle: u64) -> Result<(), String> {
        self.op(OP_CLOSE, &handle.to_le_bytes(), &[]).await.map(|_| ())
    }

    /// Writes `total` bytes from `data` (bytes in memory, or a file read a
    /// piece at a time) to `path`.
    pub async fn write_file(&mut self, path: &str, data: &mut dyn std::io::Read, total: u64,
                            progress: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
        let handle = self.fopen(path, WRITE_TRUNCATE).await?;
        let mut sent = 0;
        // 1 MiB per write, as libimobiledevice's afcclient and idevice use.
        // Filled by several reads: one read of a file brings 32 KB in
        // rootshell (`rootshell::files`), and each write waits for the
        // device's answer (a write per read made 32 times as many).
        let mut chunk = vec![0u8; 1 << 20];
        loop {
            let mut n = 0;
            while n < chunk.len() {
                match data.read(&mut chunk[n..]) {
                    Ok(0) => break,
                    Ok(k) => n += k,
                    Err(e) => {
                        let _ = self.fclose(handle).await;
                        return Err(e.to_string());
                    }
                }
            }
            if n == 0 {
                break;
            }
            if let Err(e) = self.op(OP_WRITE, &handle.to_le_bytes(), &chunk[..n]).await {
                let _ = self.fclose(handle).await;
                return Err(e);
            }
            sent += n as u64;
            progress(sent, total);
        }
        self.fclose(handle).await
    }

    pub async fn read_file(&mut self, path: &str, limit: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        self.copy_out(path, &mut out, limit as u64).await?;
        Ok(out)
    }

    /// Writes the file at `path` into `out`, at most `limit` bytes; how many.
    pub async fn copy_out(&mut self, path: &str, out: &mut dyn std::io::Write, limit: u64) -> Result<u64, String> {
        let handle = self.fopen(path, READ).await?;
        let mut done = 0u64;
        let copied = async {
            while done < limit {
                let mut req = handle.to_le_bytes().to_vec();
                req.extend_from_slice(&(1u64 << 20).min(limit - done).to_le_bytes());
                let block = self.op(OP_READ, &req, &[]).await?;
                if block.is_empty() {
                    break;
                }
                out.write_all(&block).map_err(|e| e.to_string())?;
                done += block.len() as u64;
            }
            Ok::<_, String>(())
        }.await;
        let _ = self.fclose(handle).await;
        copied.map(|()| done)
    }

    /// The names in a directory (without . and ..).
    pub async fn read_dir(&mut self, path: &str) -> Result<Vec<String>, String> {
        let body = self.op(OP_READ_DIR, &Self::path(path), &[]).await?;
        Ok(body.split(|b| *b == 0).filter(|n| !n.is_empty() && *n != b"." && *n != b"..")
            .map(|n| String::from_utf8_lossy(n).into_owned()).collect())
    }

    /// Whether `path` is a directory, and its size.
    pub async fn info(&mut self, path: &str) -> Result<(bool, u64), String> {
        let body = self.op(OP_FILE_INFO, &Self::path(path), &[]).await?;
        let fields: Vec<String> = body.split(|b| *b == 0).map(|f| String::from_utf8_lossy(f).into_owned()).collect();
        let value = |key: &str| fields.iter().position(|f| f == key).and_then(|i| fields.get(i + 1)).cloned().unwrap_or_default();
        Ok((value("st_ifmt") == "S_IFDIR", value("st_size").parse().unwrap_or(0)))
    }

    /// Every file under `root` (recursively): path and size. Links and
    /// what cannot be read are left out.
    pub async fn files(&mut self, root: &str) -> Result<Vec<(String, u64)>, String> {
        let (mut out, mut dirs) = (Vec::new(), vec![root.trim_end_matches('/').to_string()]);
        while let Some(dir) = dirs.pop() {
            let Ok(names) = self.read_dir(if dir.is_empty() { "/" } else { &dir }).await else { continue };
            for name in names {
                let path = format!("{dir}/{name}");
                match self.info(&path).await {
                    Ok((true, _)) => dirs.push(path),
                    Ok((false, size)) => out.push((path, size)),
                    Err(_) => {}
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// Creates `path`'s parent directories.
    pub async fn make_parents(&mut self, path: &str) {
        let mut current = String::new();
        let parent = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        for part in parent.split('/').filter(|p| !p.is_empty()) {
            current.push('/');
            current.push_str(part);
            let _ = self.mkdir(&current).await;
        }
    }

}

// --- installation_proxy ----------------------------------------------------

/// Uploads the IPA at `ipa` (read from the file a piece at a time) to
/// /PublicStaging and installs it as a developer package.
pub async fn install(session: &Session, ipa: &std::path::Path, progress: &mut dyn FnMut(&str, u32))
    -> Result<(), String>
{
    let remote = format!("/PublicStaging/selo-{}.ipa", &uuid::Uuid::new_v4().simple().to_string()[..12]);
    {
        let started = std::time::Instant::now();
        let mut file = std::fs::File::open(ipa).map_err(|e| e.to_string())?;
        let size = file.metadata().map_err(|e| e.to_string())?.len();
        let mut afc = Afc::open(session).await?;
        let _ = afc.mkdir("/PublicStaging").await;
        afc.write_file(&remote, &mut file, size, &mut |done, total| {
            progress("Uploading", (done * 100 / total.max(1)) as u32);
        }).await?;
        let secs = started.elapsed().as_secs_f64();
        crate::logf!("install: sent {} MB in {secs:.1} s ({:.1} MB/s)", size / 1_000_000,
                     size as f64 / 1e6 / secs.max(0.001));
    }
    let result = async {
        let mut s = ServiceConn::open(session, INSTALL).await?;
        s.send(&dict(&[
            ("Command", Value::String("Install".into())),
            ("ClientOptions", Value::Dictionary(dict(&[("PackageType", Value::String("Developer".into()))]))),
            ("PackagePath", Value::String(remote.clone())),
        ])).await?;
        loop {
            let reply = s.recv().await?;
            if let Some(e) = reply.get("Error") {
                let detail = reply.get("ErrorDescription").and_then(Value::as_string).unwrap_or("");
                return Err(format!("install failed: {} {detail}", e.as_string().unwrap_or("error")));
            }
            let status = reply.get("Status").and_then(Value::as_string).unwrap_or("");
            if status == "Complete" {
                return Ok(());
            }
            let pct = reply.get("PercentComplete").and_then(Value::as_unsigned_integer).unwrap_or(0);
            progress(status, pct as u32);
        }
    }.await;
    if let Ok(mut afc) = Afc::open(session).await {
        let _ = afc.remove(&remote).await;
    }
    result
}

/// User apps: bundle id, names, version, signer.
pub async fn uninstall(session: &Session, bundle_id: &str) -> Result<(), String> {
    let mut s = ServiceConn::open(session, INSTALL).await?;
    s.send(&dict(&[
        ("Command", Value::String("Uninstall".into())),
        ("ApplicationIdentifier", Value::String(bundle_id.into())),
    ])).await?;
    loop {
        let reply = s.recv().await?;
        if let Some(e) = reply.get("Error") {
            return Err(format!("uninstall failed: {e:?}"));
        }
        if reply.get("Status").and_then(Value::as_string) == Some("Complete") {
            return Ok(());
        }
    }
}

/// Installs a provisioning profile (misagent, as idevice's MIT client and
/// AltServer/SideStore's refresh use it): an installed app signed with a
/// certificate the profile lists runs until the new profile expires.
pub async fn install_profile(session: &Session, profile: &[u8]) -> Result<(), String> {
    let mut s = ServiceConn::open(session, MISAGENT).await?;
    let reply = s.request(&dict(&[
        ("MessageType", Value::String("Install".into())),
        ("Profile", Value::Data(profile.to_vec())),
        ("ProfileType", Value::String("Provisioning".into())),
    ])).await?;
    match reply.get("Status").and_then(Value::as_unsigned_integer) {
        Some(0) => Ok(()),
        status => Err(format!("the device refused the profile (status {status:?})")),
    }
}

pub async fn installed_apps(session: &Session) -> Result<Vec<Dictionary>, String> {
    let mut s = ServiceConn::open(session, INSTALL).await?;
    let attrs: Vec<Value> = ["CFBundleIdentifier", "CFBundleDisplayName", "CFBundleName",
        "CFBundleShortVersionString", "CFBundleVersion", "SignerIdentity", "ProfileValidated", "Path", "Entitlements",
        "StaticDiskUsage", "DynamicDiskUsage"]
        .iter().map(|s| Value::String((*s).into())).collect();
    s.send(&dict(&[
        ("Command", Value::String("Browse".into())),
        ("ClientOptions", Value::Dictionary(dict(&[
            ("ApplicationType", Value::String("User".into())),
            ("ReturnAttributes", Value::Array(attrs)),
        ]))),
    ])).await?;
    let mut apps = Vec::new();
    loop {
        let reply = s.recv().await?;
        if let Some(Value::Array(list)) = reply.get("CurrentList") {
            apps.extend(list.iter().filter_map(|v| v.as_dictionary().cloned()));
        }
        if let Some(e) = reply.get("Error") {
            return Err(format!("listing apps failed: {e:?}"));
        }
        if reply.get("Status").and_then(Value::as_string) == Some("Complete") {
            return Ok(apps);
        }
    }
}

// --- crash reports and the system log --------------------------------------

/// AFC over the device's crash reports, moved there first from where the
/// system writes them (crashreportmover answers "ping" once done).
pub async fn crash_reports(session: &Session) -> Result<Afc, String> {
    let mut mover = ServiceConn::open(session, CRASH_MOVER).await?;
    let ping = mover.read_exact(4).await?;
    if &ping[..] != b"ping" {
        crate::logf!("crash reports: the mover answered {ping:?}");
    }
    Ok(Afc::from_service(ServiceConn::open(session, CRASH_COPY).await?))
}

/// The system log as it is written: lines end in a newline and a NUL.
pub async fn syslog(session: &Session) -> Result<ServiceConn, String> {
    ServiceConn::open(session, SYSLOG).await
}

// --- house_arrest ----------------------------------------------------------

/// AFC rooted in an app's container (VendContainer) or Documents (VendDocuments).
pub async fn app_container(session: &Session, bundle_id: &str, documents_only: bool) -> Result<Afc, String> {
    let mut s = ServiceConn::open(session, HOUSE_ARREST).await?;
    let reply = s.request(&dict(&[
        ("Command", Value::String(if documents_only { "VendDocuments" } else { "VendContainer" }.into())),
        ("Identifier", Value::String(bundle_id.into())),
    ])).await?;
    if let Some(e) = reply.get("Error") {
        return Err(format!("cannot open the container of {bundle_id}: {e:?}"));
    }
    Ok(Afc::from_service(s))
}
