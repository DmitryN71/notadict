//! Just enough ZIP to read `.dsl.files.zip`: stored and deflated files.

use crate::{bad, io::read_vec, Error, Result, Source};
use std::{collections::HashMap, io::Read};

use super::resource_key;

pub struct Zip {
    src: Source,
    files: HashMap<String, (u64, u64, u16)>,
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

impl Zip {
    pub fn open(src: Source) -> Result<Self> {
        let size = src.len();
        let tail_at = size.saturating_sub(66_000);
        let tail = read_vec(&*src, tail_at, size - tail_at)?;
        let Some(e) = tail.windows(4).rposition(|w| w == b"PK\x05\x06") else {
            return bad("no ZIP directory");
        };
        let (mut len, mut at) = (u32_at(&tail, e + 12), u32_at(&tail, e + 16));
        if at == 0xffff_ffff || len == 0xffff_ffff {
            // ZIP64: the locator sits right before the classic record.
            let Some(l) = e.checked_sub(20).filter(|&l| tail[l..].starts_with(b"PK\x06\x07")) else {
                return bad("no ZIP64 directory");
            };
            let rec = read_vec(&*src, u64_at(&tail, l + 8), 56)?;
            (len, at) = (u64_at(&rec, 40), u64_at(&rec, 48));
        }
        let dir = read_vec(&*src, at, len)?;
        let mut files = HashMap::new();
        let mut p = 0;
        while dir[p.min(dir.len())..].starts_with(b"PK\x01\x02") {
            let method = u16_at(&dir, p + 10) as u16;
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
            // Old archivers wrote names in the DOS code page.
            let name = match std::str::from_utf8(name) {
                Ok(s) => s.to_string(),
                Err(_) => encoding_rs::IBM866.decode(name).0.into_owned(),
            };
            files.insert(resource_key(&name), (at, packed, method));
            p += 46 + n + x + c;
        }
        Ok(Zip { src, files })
    }

    pub fn read(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let Some(&(at, packed, method)) = self.files.get(key) else { return Ok(None) };
        let head = read_vec(&*self.src, at, 30)?;
        let data = read_vec(&*self.src, at + 30 + u16_at(&head, 26) + u16_at(&head, 28), packed)?;
        match method {
            0 => Ok(Some(data)),
            8 => {
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(&data[..]).read_to_end(&mut out)?;
                Ok(Some(out))
            }
            m => Err(Error::Unsupported(format!("ZIP compression {m}"))),
        }
    }
}
