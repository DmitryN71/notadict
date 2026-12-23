//! StarDict: `.ifo` + `.idx[.gz]` + `.dict[.dz]` + optional `.syn`, files in `res/`.

use super::{base_name, dsl::{escape, heads_html, url_encode}, Abbreviations, Article, Dictionary, Meta, Sink};
use crate::{bad, engine::Vfs, io, Result, Source};
use std::collections::HashMap;

pub struct StarDict {
    idx: Source,
    dict: Source,
    syn: Option<Source>,
    types: String,
    wide: bool,
    meta: Meta,
    abbr: Abbreviations,
}

impl StarDict {
    pub fn open(vfs: &dyn Vfs, path: &str) -> Result<Self> {
        let mut sd = Self::open_file(vfs, path)?;
        if let Ok(a) = Self::open_file(vfs, &format!("{}_abrv.ifo", &path[..path.len() - 4])) {
            sd.abbr = a.as_abbreviations().unwrap_or_default();
        }
        Ok(sd)
    }

    fn as_abbreviations(&self) -> Result<Abbreviations> {
        let data = io::read_all(&*self.idx)?;
        let n = if self.wide { 8 } else { 4 };
        let mut out = Abbreviations::new();
        let mut rest = &data[..];
        while let Some((word, nums)) = record(&mut rest, n + 4) {
            let text = io::read_vec(&*self.dict, be(&nums[..n]), be(&nums[n..]))?;
            out.insert(String::from_utf8_lossy(word).into(), String::from_utf8_lossy(&text).trim_matches(['\0', '\n']).into());
        }
        Ok(out)
    }

    fn open_file(vfs: &dyn Vfs, path: &str) -> Result<Self> {
        let text = String::from_utf8_lossy(&io::read_all(&*vfs.open(path)?)?).into_owned();
        if !text.trim_start_matches('\u{feff}').starts_with("StarDict's dict ifo file") {
            return bad("not a StarDict .ifo file");
        }
        let info: HashMap<&str, &str> =
            text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect();
        let base = &path[..path.len() - 4];
        let any = |names: &[&str]| {
            for ext in names {
                if let Ok(s) = vfs.open(&format!("{base}{ext}")) {
                    return if ext.ends_with('z') { io::open_gz(s) } else { Ok(s) };
                }
            }
            bad(format!("{} is missing next to the .ifo file", names[0]))
        };
        Ok(StarDict {
            idx: any(&[".idx", ".idx.gz", ".idx.dz"])?,
            dict: any(&[".dict", ".dict.dz"])?,
            syn: any(&[".syn", ".syn.dz"]).ok(),
            types: info.get("sametypesequence").unwrap_or(&"").to_string(),
            wide: info.get("idxoffsetbits") == Some(&"64"),
            meta: Meta {
                name: info.get("bookname").filter(|n| !n.is_empty()).unwrap_or(&base_name(path)).to_string(),
                format: "StarDict".into(),
                ..Meta::default()
            },
            abbr: Abbreviations::new(),
        })
    }
}

/// Cuts a zero-terminated string and `n` bytes after it.
fn record<'a>(data: &mut &'a [u8], n: usize) -> Option<(&'a [u8], &'a [u8])> {
    let end = data.iter().position(|&b| b == 0)?;
    let (word, tail) = (&data[..end], &data[end + 1..]);
    let nums = tail.get(..n)?;
    *data = &tail[n..];
    Some((word, nums))
}
fn be(b: &[u8]) -> u64 {
    b.iter().fold(0, |v, &b| v << 8 | b as u64)
}

impl Dictionary for StarDict {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn scan(&self, sink: &mut dyn Sink) -> Result<()> {
        let data = io::read_all(&*self.idx)?;
        let n = if self.wide { 8 } else { 4 };
        let mut locs = Vec::new();
        let mut rest = &data[..];
        while let Some((word, nums)) = record(&mut rest, n + 4) {
            let loc = (be(&nums[..n]), be(&nums[n..]));
            sink.word(&String::from_utf8_lossy(word), loc);
            locs.push(loc);
        }
        if let Some(syn) = &self.syn {
            let data = io::read_all(&**syn)?;
            let mut rest = &data[..];
            while let Some((word, num)) = record(&mut rest, 4) {
                if let Some(&loc) = locs.get(be(num) as usize) {
                    sink.word(&String::from_utf8_lossy(word), loc);
                }
            }
        }
        Ok(())
    }

    fn article(&self, word: &str, (at, len): (u64, u64)) -> Result<Article> {
        let data = io::read_vec(&*self.dict, at, len)?;
        let mut rest = &data[..];
        let mut html = heads_html(&[word]);
        let mut types = self.types.chars();
        while !rest.is_empty() {
            // Without a common type list each field starts with its type.
            let (kind, last) = if self.types.is_empty() {
                let k = rest[0] as char;
                rest = &rest[1..];
                (k, false)
            } else {
                match types.next() {
                    Some(k) => (k, types.as_str().is_empty()),
                    None => break,
                }
            };
            let field;
            if last {
                field = rest;
                rest = &[];
            } else if kind.is_uppercase() {
                let Some(n) = rest.get(..4).map(|b| be(b) as usize).filter(|n| n + 4 <= rest.len()) else { break };
                field = &rest[4..4 + n];
                rest = &rest[4 + n..];
            } else {
                let n = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
                field = &rest[..n];
                rest = &rest[(n + 1).min(rest.len())..];
            }
            let text = String::from_utf8_lossy(field);
            let text = text.trim_end_matches('\0');
            match kind {
                'h' => html.push_str(text),
                'x' => xdxf(&mut html, text, &self.abbr),
                'g' => html.push_str(&format!("<div class=\"pre\">{text}</div>")),
                't' => {
                    html.push_str("<div class=\"t\">[");
                    escape(&mut html, text);
                    html.push_str("]</div>");
                }
                'm' | 'l' | 'y' | 'w' | 'k' => {
                    html.push_str("<div class=\"pre\">");
                    escape(&mut html, text);
                    html.push_str("</div>");
                }
                'r' => {
                    for line in text.lines() {
                        match line.split_once(':') {
                            Some(("img", f)) => html.push_str(&format!("<img src=\"{}\" alt=\"\">", url_encode(f))),
                            Some(("snd", f)) => {
                                html.push_str(&format!("<a class=\"snd\" href=\"sound://{}\"></a>", url_encode(f)))
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(Article::Html(html))
    }
}

/// XDXF is close to HTML; only its own tags need replacing.
fn xdxf(out: &mut String, text: &str, abbr: &Abbreviations) {
    out.push_str("<div class=\"pre\">");
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let Some(end) = rest[at..].find('>') else { break };
        let tag = &rest[at + 1..at + end];
        rest = &rest[at + end + 1..];
        let name = tag.trim_start_matches('/').split([' ', '/']).next().unwrap_or("");
        let close = tag.starts_with('/');
        match (name, close) {
            ("kref", false) | ("iref", false) => {
                let n = rest.find("</").unwrap_or(rest.len());
                out.push_str(&format!("<a href=\"entry://{}\">", url_encode(&rest[..n])));
            }
            ("kref" | "iref", true) => out.push_str("</a>"),
            ("k", false) => out.push_str("<b class=\"k\">"),
            ("k", true) => out.push_str("</b>"),
            ("abr" | "abbr", false) => {
                out.push_str("<span class=\"p\"");
                if let Some(full) = abbr.get(rest.split('<').next().unwrap_or("").trim()) {
                    out.push_str(" title=\"");
                    escape(out, full);
                    out.push('"');
                }
                out.push('>');
            }
            ("tr", false) => out.push_str("<span class=\"t\">"),
            ("ex", false) => out.push_str("<span class=\"ex opt\">"),
            ("co", false) => out.push_str("<span class=\"com\">"),
            ("abr" | "abbr" | "tr" | "ex" | "co", true) => out.push_str("</span>"),
            ("c", false) => {
                let color: String = tag.split('"').nth(1).unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '#').collect();
                out.push_str(&if color.is_empty() { "<font class=\"c\">".into() } else { format!("<font color=\"{color}\">") });
            }
            ("c", true) => out.push_str("</font>"),
            ("rref", false) => {
                let n = rest.find("</rref>").unwrap_or(rest.len());
                let file = rest[..n].trim();
                if file.ends_with("wav") || file.ends_with("mp3") || file.ends_with("ogg") {
                    out.push_str(&format!("<a class=\"snd\" href=\"sound://{}\"></a>", url_encode(file)));
                } else {
                    out.push_str(&format!("<img src=\"{}\" alt=\"\">", url_encode(file)));
                }
                rest = &rest[n..];
            }
            ("rref" | "ar" | "def" | "nu" | "opt" | "su", _) => {}
            _ => out.push_str(&format!("<{tag}>")),
        }
    }
    out.push_str(rest);
    out.push_str("</div>");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::testing::{DirVfs, Words};

    #[test]
    fn index_synonyms_and_fields() {
        let dir = tempfile::tempdir().unwrap();
        let w = |n: &str, d: &[u8]| std::fs::write(dir.path().join(n), d).unwrap();
        w("a.ifo", b"StarDict's dict ifo file\nversion=2.4.2\nbookname=Test\nsametypesequence=tm\n");
        w("a.dict", "kæt\0a <pet>dɔg\0another".as_bytes());
        let mut idx = Vec::new();
        for (word, at, len) in [("cat", 0u32, 12u32), ("dog", 12, 13)] {
            idx.extend(word.as_bytes());
            idx.push(0);
            idx.extend(at.to_be_bytes());
            idx.extend(len.to_be_bytes());
        }
        w("a.idx", &idx);
        w("a.syn", b"hound\0\0\0\0\x01");
        let d = StarDict::open(&DirVfs(dir.path().into()), "a.ifo").unwrap();
        let mut words = Words::default();
        d.scan(&mut words).unwrap();
        assert_eq!(words.0, [("cat".into(), (0, 12)), ("dog".into(), (12, 13)), ("hound".to_string(), (12, 13))]);
        let Article::Html(h) = d.article("cat", (0, 12)).unwrap() else { panic!() };
        assert!(h.ends_with("<div class=\"t\">[kæt]</div><div class=\"pre\">a &lt;pet&gt;</div>"), "{h}");
    }

    #[test]
    fn xdxf_tags() {
        let mut s = String::new();
        xdxf(&mut s, "<k>a</k> <kref>b c</kref><br/><c c=\"red\">d</c>", &Abbreviations::new());
        assert_eq!(s, "<div class=\"pre\"><b class=\"k\">a</b> <a href=\"entry://b%20c\">b c</a><br/><font color=\"red\">d</font></div>");
    }
}
