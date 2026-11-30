//! Load commands of a Mach-O (thin or fat): the libraries it loads, a new
//! one added in the header's free space, one rewritten in place. For tweaks
//! (028): the app's executable gets a load command per tweak, and a tweak's
//! jailbreak paths (Substrate, its libraries) point into the app instead.

const MH_MAGIC_64: u32 = 0xFEED_FACF;
const FAT_MAGIC: u32 = 0xCAFE_BABE;
const LC_SEGMENT_64: u32 = 0x19;
const LC_LOAD_DYLIB: u32 = 0x0C;
const LC_LOAD_WEAK_DYLIB: u32 = 0x8000_0018;
const LC_REEXPORT_DYLIB: u32 = 0x8000_001F;
const LC_LAZY_LOAD_DYLIB: u32 = 0x20;
const HEADER_64: usize = 32;

fn u32_le(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn u32_be(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

/// The 64-bit images in `data`: (offset, size) of each (the whole file
/// when thin).
fn images(data: &[u8]) -> Result<Vec<(usize, usize)>, String> {
    if u32_le(data, 0) == Some(MH_MAGIC_64) {
        return Ok(vec![(0, data.len())]);
    }
    if u32_be(data, 0) != Some(FAT_MAGIC) {
        return Err("not a 64-bit Mach-O".into());
    }
    let count = u32_be(data, 4).ok_or("truncated Mach-O")? as usize;
    let mut out = Vec::new();
    for i in 0..count {
        let at = 8 + i * 20;
        let (offset, size) = (u32_be(data, at + 8).ok_or("truncated Mach-O")? as usize,
                              u32_be(data, at + 12).ok_or("truncated Mach-O")? as usize);
        if u32_le(data, offset) == Some(MH_MAGIC_64) && offset + size <= data.len() {
            out.push((offset, size));
        }
    }
    if out.is_empty() {
        return Err("no 64-bit slice".into());
    }
    Ok(out)
}

/// One load command: where it starts, its kind and size.
struct Command {
    at: usize,
    cmd: u32,
    size: usize,
}

fn commands(image: &[u8]) -> Result<Vec<Command>, String> {
    let ncmds = u32_le(image, 16).ok_or("truncated Mach-O")? as usize;
    let mut at = HEADER_64;
    let mut out = Vec::with_capacity(ncmds);
    for _ in 0..ncmds {
        let (cmd, size) = (u32_le(image, at).ok_or("truncated Mach-O")?, u32_le(image, at + 4).ok_or("truncated Mach-O")? as usize);
        if size < 8 || at + size > image.len() {
            return Err("bad load command".into());
        }
        out.push(Command { at, cmd, size });
        at += size;
    }
    Ok(out)
}

fn is_dylib_load(cmd: u32) -> bool {
    matches!(cmd, LC_LOAD_DYLIB | LC_LOAD_WEAK_DYLIB | LC_REEXPORT_DYLIB | LC_LAZY_LOAD_DYLIB)
}

/// The path a dylib command names, and how many bytes it may take.
fn dylib_path(image: &[u8], c: &Command) -> Option<(String, usize, usize)> {
    let offset = u32_le(image, c.at + 8)? as usize;
    let bytes = image.get(c.at + offset..c.at + c.size)?;
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    Some((String::from_utf8_lossy(&bytes[..end]).into_owned(), c.at + offset, bytes.len()))
}

/// The libraries the first image loads.
pub fn dylibs(data: &[u8]) -> Result<Vec<String>, String> {
    let (offset, size) = images(data)?[0];
    let image = &data[offset..offset + size];
    Ok(commands(image)?.iter().filter(|c| is_dylib_load(c.cmd)).filter_map(|c| dylib_path(image, c)).map(|p| p.0).collect())
}

/// Where the first section's bytes start: load commands may grow up to there.
fn free_until(image: &[u8], cmds: &[Command]) -> usize {
    let mut first = image.len();
    for c in cmds.iter().filter(|c| c.cmd == LC_SEGMENT_64) {
        let nsects = u32_le(image, c.at + 64).unwrap_or(0) as usize;
        for s in 0..nsects {
            let offset = u32_le(image, c.at + 72 + s * 80 + 48).unwrap_or(0) as usize;
            if offset > 0 {
                first = first.min(offset);
            }
        }
    }
    first
}

/// Adds `LC_LOAD_DYLIB path` to every image (nothing when it is loaded
/// already). Fails when a header has no room left.
pub fn add_dylib(data: &[u8], path: &str) -> Result<Vec<u8>, String> {
    let mut out = data.to_vec();
    let size = (24 + path.len() + 1).next_multiple_of(8);
    for (offset, len) in images(data)? {
        let image = &mut out[offset..offset + len];
        let cmds = commands(image)?;
        if cmds.iter().filter(|c| is_dylib_load(c.cmd)).any(|c| dylib_path(image, c).is_some_and(|p| p.0 == path)) {
            continue;
        }
        let end = HEADER_64 + u32_le(image, 20).ok_or("truncated Mach-O")? as usize;
        if end + size > free_until(image, &cmds) || image[end..end + size].iter().any(|b| *b != 0) {
            return Err("the app's executable has no room for another library".into());
        }
        let mut cmd = Vec::with_capacity(size);
        for v in [LC_LOAD_DYLIB, size as u32, 24, 2, 0x1_0000, 0x1_0000] {
            cmd.extend_from_slice(&v.to_le_bytes());
        }
        cmd.extend_from_slice(path.as_bytes());
        cmd.resize(size, 0);
        image[end..end + size].copy_from_slice(&cmd);
        let ncmds = u32_le(image, 16).unwrap_or(0) + 1;
        let sizeofcmds = u32_le(image, 20).unwrap_or(0) + size as u32;
        image[16..20].copy_from_slice(&ncmds.to_le_bytes());
        image[20..24].copy_from_slice(&sizeofcmds.to_le_bytes());
    }
    Ok(out)
}

/// Rewrites the libraries `to` gives new paths for (in order of
/// preference: the first that fits its command's room) in every image, in
/// place; none fitting is an error.
pub fn rewrite_dylibs(data: &[u8], to: &dyn Fn(&str) -> Vec<String>) -> Result<Vec<u8>, String> {
    let mut out = data.to_vec();
    for (offset, len) in images(data)? {
        let image = &mut out[offset..offset + len];
        for c in commands(image)?.iter().filter(|c| is_dylib_load(c.cmd)) {
            let Some((old, at, room)) = dylib_path(image, c) else { continue };
            let wanted = to(&old);
            if wanted.is_empty() {
                continue;
            }
            let new = wanted.iter().find(|n| n.len() < room).ok_or_else(|| format!("no room to point {old} at {}", wanted[0]))?;
            image[at..at + room].fill(0);
            image[at..at + new.len()].copy_from_slice(new.as_bytes());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thin arm64 image: one segment with one section at 0x400, one library.
    fn image() -> Vec<u8> {
        let mut d = vec![0u8; 0x800];
        let w = |d: &mut Vec<u8>, at: usize, v: u32| d[at..at + 4].copy_from_slice(&v.to_le_bytes());
        w(&mut d, 0, MH_MAGIC_64);
        w(&mut d, 16, 2);
        let seg = HEADER_64;
        w(&mut d, seg, LC_SEGMENT_64);
        w(&mut d, seg + 4, 72 + 80);
        w(&mut d, seg + 64, 1);
        w(&mut d, seg + 72 + 48, 0x400);
        let lib = seg + 152;
        let path = b"/usr/lib/libsubstrate.dylib";
        let size = (24 + path.len() + 1).next_multiple_of(8);
        w(&mut d, lib, LC_LOAD_DYLIB);
        w(&mut d, lib + 4, size as u32);
        w(&mut d, lib + 8, 24);
        d[lib + 24..lib + 24 + path.len()].copy_from_slice(path);
        w(&mut d, 20, (152 + size) as u32);
        d
    }

    #[test]
    fn adds_and_rewrites_libraries() {
        let added = add_dylib(&image(), "@executable_path/Frameworks/Tweak.dylib").unwrap();
        assert_eq!(dylibs(&added).unwrap(), ["/usr/lib/libsubstrate.dylib", "@executable_path/Frameworks/Tweak.dylib"]);
        assert_eq!(add_dylib(&added, "@executable_path/Frameworks/Tweak.dylib").unwrap(), added);
        let to = |long: usize| move |p: &str| if p.contains("substrate") { vec!["x".repeat(long), "@rpath/CydiaSubstrate.dylib".into()] } else { vec![] };
        let moved = rewrite_dylibs(&added, &to(40)).unwrap();
        assert_eq!(dylibs(&moved).unwrap()[0], "@rpath/CydiaSubstrate.dylib");
        assert_eq!(dylibs(&rewrite_dylibs(&added, &to(30)).unwrap()).unwrap()[0], "x".repeat(30));
        assert!(rewrite_dylibs(&added, &|_| vec!["x".repeat(40)]).is_err());
        let long = "x".repeat(0x400);
        assert!(add_dylib(&image(), &long).is_err());
    }
}
