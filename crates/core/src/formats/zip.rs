//! Just enough ZIP to read files of dictionaries: stored and deflated ones.

use crate::{bad, engine::Vfs, io::{read_vec, ReadAt}, Error, Result, Source};
use std::{collections::HashMap, io::Read};

use super::resource_key;

pub struct Zip {
    src: Source,
    files: HashMap<String, (u64, u64)>,
}

fn u16_at(b: &[u8], p: usize) -> u64 {
    b.get(p..p + 2).map_or(0, |b| u16::from_le_bytes(b.try_into().unwrap()) as u64)
}
fn u32_at(b: &[u8], p: usize) -> u64 {
    b.get(p..p + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()) as u64)
}
fn u64_at(b: &[u8], p: usize) -> u64 {
    u32_at(b, p) | u32_at(b, p + 4) << 32
}

/// Old archivers wrote names in the DOS code page.
fn decode(name: &[u8]) -> String {
    match std::str::from_utf8(name) {
        Ok(s) => s.to_string(),
        Err(_) => encoding_rs::IBM866.decode(name).0.into_owned(),
    }
}

/// Position and size of the list of files.
pub fn directory(src: &dyn ReadAt) -> Result<(u64, u64)> {
    let size = src.len();
    let tail_at = size.saturating_sub(66_000);
    let tail = read_vec(src, tail_at, size - tail_at)?;
    let Some(e) = tail.windows(4).rposition(|w| w == b"PK\x05\x06") else {
        return bad("no ZIP directory");
    };
    let (len, at) = (u32_at(&tail, e + 12), u32_at(&tail, e + 16));
    if at != 0xffff_ffff && len != 0xffff_ffff {
        return Ok((at, len));
    }
    // ZIP64: the locator sits right before the classic record.
    let Some(l) = e.checked_sub(20).filter(|&l| tail[l..].starts_with(b"PK\x06\x07")) else {
        return bad("no ZIP64 directory");
    };
    let rec = read_vec(src, u64_at(&tail, l + 8), 56)?;
    Ok((u64_at(&rec, 48), u64_at(&rec, 40)))
}

/// Calls `f` with the name and place of every file.
pub fn list(src: &dyn ReadAt, mut f: impl FnMut(&str, (u64, u64))) -> Result<()> {
    let (at, len) = directory(src)?;
    let dir = read_vec(src, at, len)?;
    let mut p = 0;
    while dir[p.min(dir.len())..].starts_with(b"PK\x01\x02") {
        let mut packed = u32_at(&dir, p + 20);
        let full = u32_at(&dir, p + 24);
        let (n, x, c) = (u16_at(&dir, p + 28) as usize, u16_at(&dir, p + 30) as usize, u16_at(&dir, p + 32) as usize);
        let mut at = u32_at(&dir, p + 42);
        let (Some(name), Some(extra)) = (dir.get(p + 46..p + 46 + n), dir.get(p + 46 + n..p + 46 + n + x)) else {
            return bad("ZIP directory is cut");
        };
        let mut q = 0;
        while q + 4 <= extra.len() {
            if u16_at(extra, q) == 1 {
                let mut v = q + 4 + if full == 0xffff_ffff { 8 } else { 0 };
                if packed == 0xffff_ffff {
                    packed = u64_at(extra, v);
                    v += 8;
                }
                if at == 0xffff_ffff {
                    at = u64_at(extra, v);
                }
            }
            q += 4 + u16_at(extra, q + 2) as usize;
        }
        f(&decode(name), (at, packed));
        p += 46 + n + x + c;
    }
    Ok(())
}

/// The name of the file that is kept at a place.
pub fn name_at(src: &dyn ReadAt, at: u64) -> Result<String> {
    let head = read_vec(src, at, 30)?;
    Ok(decode(&read_vec(src, at + 30, u16_at(&head, 26))?))
}

pub fn unpack(src: &dyn ReadAt, (at, packed): (u64, u64)) -> Result<Vec<u8>> {
    let head = read_vec(src, at, 30)?;
    let data = read_vec(src, at + 30 + u16_at(&head, 26) + u16_at(&head, 28), packed)?;
    match u16_at(&head, 8) {
        0 => Ok(data),
        8 => {
            let mut out = Vec::new();
            flate2::read::DeflateDecoder::new(&data[..]).read_to_end(&mut out)?;
            Ok(out)
        }
        m => Err(Error::Unsupported(format!("ZIP compression {m}"))),
    }
}

impl Zip {
    pub fn open(src: Source) -> Result<Self> {
        let mut files = HashMap::new();
        list(&*src, |name, loc| {
            files.insert(resource_key(name), loc);
        })?;
        Ok(Zip { src, files })
    }

    /// `name.dsl.files.zip` next to `name.dsl` or `name.dsl.dz`.
    pub fn beside(vfs: &dyn Vfs, path: &str) -> Result<Option<Self>> {
        let stem = path.strip_suffix(".dz").or(path.strip_suffix(".DZ")).unwrap_or(path);
        vfs.open(&format!("{stem}.files.zip")).ok().map(Zip::open).transpose()
    }

    pub fn read(&self, key: &str) -> Result<Option<Vec<u8>>> {
        self.files.get(key).map(|&loc| unpack(&*self.src, loc)).transpose()
    }
}
