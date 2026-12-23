//! Sound archives of ABBYY Lingvo: a list of names and one long Ogg/Vorbis
//! recording. Layout as in lsd2dsl (see THIRD_PARTY.md).

use super::{base_name, dsl::{heads_html, url_encode}, Article, Dictionary, Meta, Sink};
use crate::{bad, engine::Vfs, io::ReadAt, sound, Result, Source};
use std::sync::OnceLock;

pub struct Lsa {
    src: Source,
    meta: Meta,
    table: OnceLock<Table>,
}

struct Table {
    /// First sample, number of samples, name.
    entries: Vec<(u64, u64, String)>,
    ogg_at: u64,
}

struct Bytes<'a> {
    src: &'a dyn ReadAt,
    pos: u64,
    buf: Vec<u8>,
    at: usize,
}
impl Bytes<'_> {
    fn byte(&mut self) -> Result<u8> {
        if self.at == self.buf.len() {
            self.pos += self.at as u64;
            self.at = 0;
            self.buf = vec![0; self.src.len().saturating_sub(self.pos).min(64 * 1024) as usize];
            self.src.read_at(self.pos, &mut self.buf)?;
            if self.buf.is_empty() {
                return bad("the list of sounds is cut");
            }
        }
        self.at += 1;
        Ok(self.buf[self.at - 1])
    }
    fn u32(&mut self) -> Result<u32> {
        let mut b = [0; 4];
        for x in &mut b {
            *x = self.byte()?;
        }
        Ok(u32::from_le_bytes(b))
    }
    /// UTF-16 that ends with a byte FF in either half of a character.
    fn text(&mut self) -> Result<String> {
        let mut out = Vec::new();
        loop {
            let low = self.byte()?;
            if low == 0xff {
                break;
            }
            let high = self.byte()?;
            if high == 0xff {
                break;
            }
            out.push(u16::from_le_bytes([low, high]));
        }
        Ok(String::from_utf16_lossy(&out))
    }
}

impl Lsa {
    pub fn open(vfs: &dyn Vfs, path: &str) -> Result<Self> {
        let src = vfs.open(path)?;
        if (Bytes { src: &*src, pos: 0, buf: vec![], at: 0 }).text()? != "L9SA" {
            return bad("not an LSA file");
        }
        let meta = Meta { name: base_name(path).into(), format: "LSA".into(), ..Meta::default() };
        Ok(Lsa { src, meta, table: OnceLock::new() })
    }

    fn table(&self) -> Result<&Table> {
        if let Some(t) = self.table.get() {
            return Ok(t);
        }
        let mut b = Bytes { src: &*self.src, pos: 0, buf: vec![], at: 0 };
        b.text()?;
        let count = b.u32()?;
        let mut entries: Vec<(u64, u64, String)> = Vec::new();
        for i in 0..count {
            let name = b.text()?.trim().to_string();
            let mut start = 0;
            if i > 0 {
                start = b.u32()? as u64;
                match b.byte()? {
                    // The title of a group.
                    0 => continue,
                    0xff => {}
                    _ => return bad("the list of sounds"),
                }
            }
            entries.push((start, b.u32()? as u64, name));
        }
        entries.sort_by_key(|e| e.0);
        let ogg_at = b.pos + b.at as u64;
        Ok(self.table.get_or_init(|| Table { entries, ogg_at }))
    }
}

impl Dictionary for Lsa {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn scan(&self, sink: &mut dyn Sink) -> Result<()> {
        for (start, count, name) in &self.table()?.entries {
            sink.word(name.rsplit_once('.').map_or(name, |n| n.0), (*start, *count));
            sink.resource(&super::resource_key(name), (*start, *count));
        }
        Ok(())
    }

    fn article(&self, word: &str, loc: (u64, u64)) -> Result<Article> {
        let entries = &self.table()?.entries;
        let at = entries.partition_point(|e| e.0 < loc.0);
        let Some(e) = entries[at..].iter().find(|e| (e.0, e.1) == loc) else { return bad("no such sound") };
        Ok(Article::Html(format!("{}<a class=\"snd\" href=\"sound://{}\"></a>", heads_html(&[word]), url_encode(&e.2))))
    }

    fn resource_at(&self, (from, count): (u64, u64)) -> Result<Vec<u8>> {
        sound::vorbis_cut(&*self.src, self.table()?.ogg_at, from, count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::testing::{DirVfs, Words};

    /// Three tones, 400, 800 and 1200 Hz, two seconds each, made by oggenc.
    #[test]
    fn cuts_sounds() {
        let dir = tempfile::tempdir().unwrap();
        let mut file = Vec::new();
        let text = |file: &mut Vec<u8>, s: &str| {
            s.encode_utf16().for_each(|c| file.extend(c.to_le_bytes()));
            file.push(0xff);
        };
        text(&mut file, "L9SA");
        file.extend(4u32.to_le_bytes());
        text(&mut file, "one.wav");
        file.extend(32000u32.to_le_bytes());
        text(&mut file, "group");
        file.extend([0, 0, 0, 0, 0]);
        for (name, n) in [("two.wav ", 1u32), ("three.wav", 2)] {
            text(&mut file, name);
            file.extend((n * 32000).to_le_bytes());
            file.push(0xff);
            file.extend(16000u32.to_le_bytes());
        }
        file.extend(std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sound/tones.ogg")).unwrap());
        std::fs::write(dir.path().join("a.lsa"), file).unwrap();

        let d = Lsa::open(&DirVfs(dir.path().into()), "a.lsa").unwrap();
        let mut words = Words::default();
        d.scan(&mut words).unwrap();
        assert_eq!(words.0.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ["one", "two", "three"]);
        let Article::Html(h) = d.article("two", words.0[1].1).unwrap() else { panic!() };
        assert!(h.ends_with("href=\"sound://two.wav\"></a>"), "{h}");
        for (i, hz) in [400, 800, 1200].into_iter().enumerate() {
            let (from, count) = words.0[i].1;
            let wav = d.resource_at((from, count)).unwrap();
            assert_eq!(wav.len() as u64, 44 + count * 2);
            let s: Vec<i16> = wav[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            // Away from the ends, where neighbours leak in.
            let part = &s[1000..9000];
            let crossings = part.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count();
            assert!((crossings as i32 - hz).abs() <= 4, "{hz} Hz: {crossings}");
        }
    }
}
