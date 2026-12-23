//! Random access to bytes, whatever the platform keeps them in.

use crate::{bad, Result};
use flate2::{Decompress, FlushDecompress};
use std::io::Read;
use std::sync::{Arc, Mutex};

pub trait ReadAt: Send + Sync {
    fn len(&self) -> u64;
    /// Fills `buf` completely or fails.
    fn read_at(&self, pos: u64, buf: &mut [u8]) -> std::io::Result<()>;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub type Source = Arc<dyn ReadAt>;

impl ReadAt for Vec<u8> {
    fn len(&self) -> u64 {
        self.as_slice().len() as u64
    }
    fn read_at(&self, pos: u64, buf: &mut [u8]) -> std::io::Result<()> {
        let from = usize::try_from(pos).unwrap_or(usize::MAX);
        let part = from
            .checked_add(buf.len())
            .and_then(|to| self.get(from..to))
            .ok_or(std::io::ErrorKind::UnexpectedEof)?;
        buf.copy_from_slice(part);
        Ok(())
    }
}

#[cfg(unix)]
impl ReadAt for std::fs::File {
    fn len(&self) -> u64 {
        self.metadata().map(|m| m.len()).unwrap_or(0)
    }
    fn read_at(&self, pos: u64, buf: &mut [u8]) -> std::io::Result<()> {
        std::os::unix::fs::FileExt::read_exact_at(self, buf, pos)
    }
}

#[cfg(windows)]
impl ReadAt for std::fs::File {
    fn len(&self) -> u64 {
        self.metadata().map(|m| m.len()).unwrap_or(0)
    }
    fn read_at(&self, mut pos: u64, mut buf: &mut [u8]) -> std::io::Result<()> {
        while !buf.is_empty() {
            let n = std::os::windows::fs::FileExt::seek_read(self, buf, pos)?;
            if n == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            pos += n as u64;
            buf = &mut buf[n..];
        }
        Ok(())
    }
}

/// Reads a range after checking it against the file size, so a damaged length
/// field cannot make us allocate gigabytes.
pub fn read_vec(src: &dyn ReadAt, pos: u64, len: u64) -> Result<Vec<u8>> {
    if pos.checked_add(len).is_none_or(|end| end > src.len()) {
        return bad("a block points outside the file");
    }
    let mut buf = vec![0; len as usize];
    src.read_at(pos, &mut buf)?;
    Ok(buf)
}

pub fn read_all(src: &dyn ReadAt) -> Result<Vec<u8>> {
    read_vec(src, 0, src.len())
}

/// Opens `.dz`/`.gz` transparently. Dictzip files are read by chunks; a plain
/// gzip has no chunk table and has to be unpacked into memory.
pub fn open_gz(src: Source) -> Result<Source> {
    match DictZip::open(src.clone())? {
        Some(dz) => Ok(Arc::new(dz)),
        None => {
            let mut out = Vec::new();
            flate2::read::MultiGzDecoder::new(&read_all(&*src)?[..]).read_to_end(&mut out)?;
            Ok(Arc::new(out))
        }
    }
}

struct DictZip {
    src: Source,
    chunk_len: usize,
    /// Start of every compressed chunk, plus the end of the last one.
    offsets: Vec<u64>,
    len: u64,
    cache: Mutex<Vec<(usize, Arc<Vec<u8>>)>>,
}

impl DictZip {
    fn open(src: Source) -> Result<Option<Self>> {
        let size = src.len();
        if size < 20 {
            return bad("gzip file is too short");
        }
        let head = read_vec(&*src, 0, size.min(80_000))?;
        if head[..3] != [0x1f, 0x8b, 8] {
            return bad("no gzip signature");
        }
        let flags = head[3];
        if flags & 4 == 0 {
            return Ok(None);
        }
        let u16_at = |p: usize| -> Result<usize> {
            match head.get(p..p + 2) {
                Some(b) => Ok(u16::from_le_bytes([b[0], b[1]]) as usize),
                None => bad("gzip header is cut"),
            }
        };
        let extra_end = 12 + u16_at(10)?;
        let mut p = 12;
        let mut table = None;
        while p + 4 <= extra_end {
            let len = u16_at(p + 2)?;
            if head.get(p..p + 2) == Some(b"RA") {
                let chunk_len = u16_at(p + 6)?;
                let count = u16_at(p + 8)?;
                let sizes = (0..count)
                    .map(|i| u16_at(p + 10 + i * 2))
                    .collect::<Result<Vec<_>>>()?;
                table = Some((chunk_len, sizes));
            }
            p += 4 + len;
        }
        let Some((chunk_len, sizes)) = table.filter(|t| t.0 > 0) else {
            return Ok(None);
        };
        let mut p = extra_end;
        for bit in [8u8, 16] {
            if flags & bit != 0 {
                match head.get(p..).and_then(|h| h.iter().position(|&b| b == 0)) {
                    Some(n) => p += n + 1,
                    None => return bad("gzip header is cut"),
                }
            }
        }
        if flags & 2 != 0 {
            p += 2;
        }
        let mut offsets = vec![p as u64];
        for s in sizes {
            offsets.push(offsets.last().unwrap() + s as u64);
        }
        let mut tail = [0; 4];
        src.read_at(size - 4, &mut tail)?;
        // The size field wraps at 4 GiB, but dictzip cannot exceed 1.8 GiB.
        let len = u32::from_le_bytes(tail) as u64;
        if len > chunk_len as u64 * (offsets.len() as u64 - 1) {
            return bad("dictzip chunk table does not match the size");
        }
        Ok(Some(DictZip { src, chunk_len, offsets, len, cache: Mutex::default() }))
    }

    fn chunk(&self, n: usize) -> std::io::Result<Arc<Vec<u8>>> {
        let mut cache = self.cache.lock().unwrap();
        if let Some(i) = cache.iter().position(|c| c.0 == n) {
            let hit = cache.remove(i);
            cache.push(hit.clone());
            return Ok(hit.1);
        }
        let (from, to) = (self.offsets[n], self.offsets[n + 1]);
        let mut packed = vec![0; (to - from) as usize];
        self.src.read_at(from, &mut packed)?;
        let mut out = Vec::with_capacity(self.chunk_len);
        Decompress::new(false)
            .decompress_vec(&packed, &mut out, FlushDecompress::Sync)
            .map_err(std::io::Error::other)?;
        let out = Arc::new(out);
        if cache.len() >= 4 {
            cache.remove(0);
        }
        cache.push((n, out.clone()));
        Ok(out)
    }
}

impl ReadAt for DictZip {
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&self, mut pos: u64, mut buf: &mut [u8]) -> std::io::Result<()> {
        if pos.checked_add(buf.len() as u64).is_none_or(|end| end > self.len) {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        while !buf.is_empty() {
            let chunk = self.chunk((pos / self.chunk_len as u64) as usize)?;
            let from = (pos % self.chunk_len as u64) as usize;
            let part = chunk.get(from..).filter(|p| !p.is_empty()).ok_or(std::io::ErrorKind::UnexpectedEof)?;
            let n = part.len().min(buf.len());
            buf[..n].copy_from_slice(&part[..n]);
            pos += n as u64;
            buf = &mut buf[n..];
        }
        Ok(())
    }
}
