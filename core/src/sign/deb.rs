//! The libraries in a tweak's .deb (028): an ar archive whose data.tar
//! (gzip, xz, lzma, zstd or none) holds the files the jailbreak would get.
//! Tweaks are the dylibs Substrate loads (`DynamicLibraries/`,
//! `TweakInject/`); every other dylib is a library they use.

use std::io::Read;

/// A dylib from the package: its file name, bytes, and whether it is a tweak.
pub struct Dylib {
    pub name: String,
    pub data: Vec<u8>,
    pub tweak: bool,
}

pub fn dylibs(deb: &[u8]) -> Result<Vec<Dylib>, String> {
    let (name, data) = member(deb, "data.tar")?;
    let tar = match name.rsplit('.').next() {
        Some("tar") => data.to_vec(),
        Some("gz") => read_all(flate2::read::GzDecoder::new(data))?,
        Some("zst") => read_all(ruzstd::decoding::StreamingDecoder::new(data).map_err(|e| e.to_string())?)?,
        Some("xz") => {
            let mut out = Vec::new();
            lzma_rs::xz_decompress(&mut std::io::BufReader::new(data), &mut out).map_err(|e| e.to_string())?;
            out
        }
        Some("lzma") => {
            let mut out = Vec::new();
            lzma_rs::lzma_decompress(&mut std::io::BufReader::new(data), &mut out).map_err(|e| e.to_string())?;
            out
        }
        _ => return Err(format!("This package's {name} is compressed in a way Selo does not read.")),
    };
    Ok(files(&tar).into_iter().filter(|(path, _)| path.ends_with(".dylib")).map(|(path, data)| Dylib {
        name: path.rsplit('/').next().unwrap_or(&path).to_string(),
        tweak: path.contains("/DynamicLibraries/") || path.contains("/TweakInject/"),
        data,
    }).collect())
}

fn read_all(mut r: impl Read) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    r.read_to_end(&mut out).map_err(|e| format!("The package cannot be unpacked ({e})."))?;
    Ok(out)
}

/// The first ar member whose name starts with `prefix`: its name and bytes.
fn member<'a>(deb: &'a [u8], prefix: &str) -> Result<(String, &'a [u8]), String> {
    if !deb.starts_with(b"!<arch>\n") {
        return Err("This is not a .deb package.".into());
    }
    let mut at = 8;
    while at + 60 <= deb.len() {
        let header = &deb[at..at + 60];
        let name = String::from_utf8_lossy(&header[..16]).trim_end().trim_end_matches('/').to_string();
        let size: usize = String::from_utf8_lossy(&header[48..58]).trim().parse().map_err(|_| "The package is damaged.")?;
        let body = deb.get(at + 60..at + 60 + size).ok_or("The package is damaged.")?;
        if name.starts_with(prefix) {
            return Ok((name, body));
        }
        at += 60 + size + size % 2;
    }
    Err("The package has no files.".into())
}

/// The regular files of a tar archive (ustar and GNU long names).
fn files(tar: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let (mut at, mut long_name) = (0, None::<String>);
    while at + 512 <= tar.len() {
        let header = &tar[at..at + 512];
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let text = |range: std::ops::Range<usize>| {
            let field = &header[range];
            String::from_utf8_lossy(&field[..field.iter().position(|b| *b == 0).unwrap_or(field.len())]).into_owned()
        };
        let size = usize::from_str_radix(text(124..136).trim(), 8).unwrap_or(0);
        let body = &tar[(at + 512).min(tar.len())..(at + 512 + size).min(tar.len())];
        let kind = header[156];
        let prefix = text(345..500);
        let name = long_name.take().unwrap_or_else(|| if prefix.is_empty() { text(0..100) } else { format!("{prefix}/{}", text(0..100)) });
        match kind {
            b'L' => long_name = Some(String::from_utf8_lossy(body).trim_end_matches('\0').to_string()),
            b'0' | 0 => out.push((name, body.to_vec())),
            _ => {}
        }
        at += 512 + size.next_multiple_of(512);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tar_entry(name: &str, data: &[u8]) -> Vec<u8> {
        let mut h = vec![0u8; 512];
        h[..name.len()].copy_from_slice(name.as_bytes());
        h[124..135].copy_from_slice(format!("{:011o}", data.len()).as_bytes());
        h[156] = b'0';
        let mut out = h;
        out.extend_from_slice(data);
        out.resize(512 + data.len().next_multiple_of(512), 0);
        out
    }

    fn ar(members: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = b"!<arch>\n".to_vec();
        for (name, data) in members {
            out.extend_from_slice(format!("{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n", name, 0, 0, 0, 100644, data.len()).as_bytes());
            out.extend_from_slice(data);
            if data.len() % 2 == 1 {
                out.push(b'\n');
            }
        }
        out
    }

    #[test]
    fn finds_tweaks_and_libraries() {
        let mut tar = tar_entry("./var/jb/Library/MobileSubstrate/DynamicLibraries/Tweak.dylib", b"tweak");
        tar.extend(tar_entry("./var/jb/Library/MobileSubstrate/DynamicLibraries/Tweak.plist", b"filter"));
        tar.extend(tar_entry("./var/jb/usr/lib/libhelper.dylib", b"lib"));
        tar.extend([0u8; 1024]);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        let deb = ar(&[("debian-binary", b"2.0\n"), ("control.tar.gz", b"x"), ("data.tar.gz", &gz.finish().unwrap())]);
        let found = dylibs(&deb).unwrap();
        assert_eq!(found.iter().map(|d| (d.name.as_str(), d.tweak, d.data.as_slice())).collect::<Vec<_>>(),
                   [("Tweak.dylib", true, &b"tweak"[..]), ("libhelper.dylib", false, &b"lib"[..])]);
        assert!(dylibs(b"PK\x03\x04").is_err());
    }
}
