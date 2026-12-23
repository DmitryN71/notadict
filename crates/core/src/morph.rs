//! Base forms of words from Hunspell dictionaries (`.aff` with `.dic`).
//!
//! Only what is needed to go from "кошками" back to "кошка": affix rules are
//! undone and the result is checked against the word list.

use crate::{engine::Vfs, io, Result};
use encoding_rs::Encoding;

struct Rule {
    flag: u32,
    /// Allowed together with an affix on the other side.
    cross: bool,
    strip: Box<str>,
    add: Box<str>,
    condition: Vec<(bool, Vec<char>)>,
}

pub struct Morph {
    suffixes: Vec<Rule>,
    prefixes: Vec<Rule>,
    /// All words in one string, sorted, with positions and flags beside it.
    text: String,
    words: Vec<(u32, u32, u32)>,
    flags: Vec<Vec<u32>>,
}

#[derive(Clone, Copy)]
enum Flags {
    Chars,
    Pairs,
    Numbers,
}

fn parse_flags(s: &str, kind: Flags) -> Vec<u32> {
    match kind {
        Flags::Chars => s.chars().map(|c| c as u32).collect(),
        Flags::Pairs => s.chars().collect::<Vec<_>>().chunks(2).map(|c| (c[0] as u32) << 16 | c.get(1).map_or(0, |c| *c as u32)).collect(),
        Flags::Numbers => s.split(',').filter_map(|n| n.trim().parse().ok()).collect(),
    }
}

/// `[^aeiou]y` and the like, one item per character.
fn parse_condition(s: &str) -> Vec<(bool, Vec<char>)> {
    let mut out = Vec::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '.' => (true, vec![]),
            '[' => {
                let mut set: Vec<char> = chars.by_ref().take_while(|c| *c != ']').collect();
                let not = set.first() == Some(&'^');
                if not {
                    set.remove(0);
                }
                (not, set)
            }
            c => (false, vec![c]),
        });
    }
    out
}

impl Rule {
    fn allows(&self, stem: &str, at_end: bool) -> bool {
        let n = self.condition.len();
        let ok = |(c, (not, set)): (char, &(bool, Vec<char>))| set.contains(&c) != *not;
        if at_end {
            stem.chars().rev().take(n).count() == n && stem.chars().rev().zip(self.condition.iter().rev()).all(ok)
        } else {
            stem.chars().take(n).count() == n && stem.chars().zip(&self.condition).all(ok)
        }
    }
    /// The word before a suffix was added.
    fn undo_suffix(&self, word: &str) -> Option<String> {
        let stem = word.strip_suffix(&*self.add)?.to_string() + &self.strip;
        (!stem.is_empty() && self.allows(&stem, true)).then_some(stem)
    }
    fn undo_prefix(&self, word: &str) -> Option<String> {
        let stem = self.strip.to_string() + word.strip_prefix(&*self.add)?;
        (!stem.is_empty() && self.allows(&stem, false)).then_some(stem)
    }
}

impl Morph {
    pub fn open(vfs: &dyn Vfs, aff: &str) -> Result<Self> {
        let raw = io::read_all(&*vfs.open(aff)?)?;
        let set = String::from_utf8_lossy(&raw)
            .lines()
            .find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix("SET ").map(|s| s.trim().to_string()))
            .unwrap_or("ISO8859-1".into());
        let label = set.replace("ISO8859-", "ISO-8859-").replace("microsoft-cp", "windows-").replace("cp125", "windows-125");
        let enc = Encoding::for_label(label.as_bytes()).unwrap_or(encoding_rs::UTF_8);
        let text = enc.decode(&raw).0;

        let mut kind = Flags::Chars;
        let mut aliases: Option<Vec<Vec<u32>>> = None;
        let (mut suffixes, mut prefixes) = (Vec::new(), Vec::new());
        let mut cross = false;
        for line in text.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            match f[..] {
                ["FLAG", "long", ..] => kind = Flags::Pairs,
                ["FLAG", "num", ..] => kind = Flags::Numbers,
                // The first AF line holds the count, and flags may look like one.
                ["AF", flags, ..] => match &mut aliases {
                    None => aliases = Some(vec![vec![]]),
                    Some(a) => a.push(parse_flags(flags, kind)),
                },
                ["SFX" | "PFX", _, c @ ("Y" | "N"), n, ..] if n.parse::<u32>().is_ok() && f.len() == 4 => cross = c == "Y",
                [side @ ("SFX" | "PFX"), flag, strip, add, ref rest @ ..] => {
                    let zero = |s: &str| if s == "0" { "" } else { s }.into();
                    let rule = Rule {
                        flag: parse_flags(flag, kind).first().copied().unwrap_or(0),
                        cross,
                        strip: zero(strip),
                        add: zero(add.split('/').next().unwrap_or("")),
                        condition: rest.first().map_or(vec![], |c| if *c == "." { vec![] } else { parse_condition(c) }),
                    };
                    if side == "SFX" { suffixes.push(rule) } else { prefixes.push(rule) }
                }
                _ => {}
            }
        }

        let raw = io::read_all(&*vfs.open(&(aff[..aff.len() - 4].to_string() + ".dic"))?)?;
        let list = enc.decode(&raw).0;
        let mut rows: Vec<(&str, u32)> = Vec::new();
        let mut flags: Vec<Vec<u32>> = vec![vec![]];
        let mut known = std::collections::HashMap::from([("", 0u32)]);
        for line in list.lines().skip(1) {
            let entry = line.split(['\t', ' ']).next().unwrap_or("");
            let (word, f) = entry.split_once('/').unwrap_or((entry, ""));
            if word.is_empty() {
                continue;
            }
            let id = *known.entry(f).or_insert_with(|| {
                flags.push(match (&aliases, f.parse::<usize>()) {
                    (Some(a), Ok(n)) => a.get(n).cloned().unwrap_or_default(),
                    _ => parse_flags(f, kind),
                });
                flags.len() as u32 - 1
            });
            rows.push((word, id));
        }
        rows.sort();
        let mut text = String::new();
        let words = rows
            .iter()
            .map(|(w, f)| {
                let at = text.len() as u32;
                text.push_str(w);
                (at, w.len() as u32, *f)
            })
            .collect();
        Ok(Morph { suffixes, prefixes, text, words, flags })
    }

    fn word(&self, i: usize) -> &str {
        let (at, len, _) = self.words[i];
        &self.text[at as usize..(at + len) as usize]
    }
    /// Whether the word is in the list with all these flags.
    fn has(&self, word: &str, want: &[u32]) -> bool {
        let from = self.words.partition_point(|w| &self.text[w.0 as usize..(w.0 + w.1) as usize] < word);
        (from..self.words.len())
            .take_while(|&i| self.word(i) == word)
            .any(|i| want.iter().all(|f| self.flags[self.words[i].2 as usize].contains(f)))
    }

    /// Words this one may be a form of, without the word itself.
    pub fn stems(&self, word: &str) -> Vec<String> {
        let lower = word.to_lowercase();
        let mut title = lower.chars();
        let title = title.next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + title.as_str());
        let mut out: Vec<String> = Vec::new();
        for w in [&lower, &title] {
            let mut add = |stem: String, flags: &[u32]| {
                if stem != *w && !out.contains(&stem) && self.has(&stem, flags) {
                    out.push(stem);
                }
            };
            for s in &self.suffixes {
                if let Some(stem) = s.undo_suffix(w) {
                    if s.cross {
                        for p in self.prefixes.iter().filter(|p| p.cross && !p.add.is_empty()) {
                            if let Some(both) = p.undo_prefix(&stem) {
                                add(both, &[s.flag, p.flag]);
                            }
                        }
                    }
                    add(stem, &[s.flag]);
                }
            }
            for p in &self.prefixes {
                if let Some(stem) = p.undo_prefix(w) {
                    add(stem, &[p.flag]);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::testing::DirVfs;

    #[test]
    fn undoes_affixes() {
        let dir = tempfile::tempdir().unwrap();
        let aff = "SET KOI8-R\nSFX K Y 3\nSFX K а ами а\nSFX K а и [гкх]а\nSFX K а ы [^гкх]а\nPFX P Y 1\nPFX P 0 пре .\nSFX N N 1\nSFX N ь и ь\n";
        let dic = "4\nкошка/KP\nлампа/K\nМосква/K\nлошадь/N\n";
        let koi = |s: &str| encoding_rs::KOI8_R.encode(s).0.into_owned();
        std::fs::write(dir.path().join("ru.aff"), koi(aff)).unwrap();
        std::fs::write(dir.path().join("ru.dic"), koi(dic)).unwrap();
        let m = Morph::open(&DirVfs(dir.path().into()), "ru.aff").unwrap();
        for (form, stem) in [("кошками", "кошка"), ("Кошки", "кошка"), ("лампы", "лампа"), ("москвами", "Москва"), ("прекошки", "кошка"), ("лошади", "лошадь")] {
            assert_eq!(m.stems(form), [stem], "{form}");
        }
        assert!(m.stems("кошкы").is_empty());
        assert!(m.stems("прелампы").is_empty());
        assert!(m.stems("").is_empty());
    }

    #[test]
    fn numbered_flags_and_aliases() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.aff"), "SET UTF-8\nFLAG num\nAF 1\nAF 101,7\nSFX 101 Y 1\nSFX 101 0 s/5 .\n").unwrap();
        std::fs::write(dir.path().join("a.dic"), "1\ncat/1\npo:noun\n").unwrap();
        let m = Morph::open(&DirVfs(dir.path().into()), "a.aff").unwrap();
        assert_eq!(m.stems("cats"), ["cat"]);
    }
}
