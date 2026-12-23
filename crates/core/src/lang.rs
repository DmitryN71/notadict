//! Languages of dictionaries: every format spells them its own way.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Script {
    Latin,
    Cyrillic,
    Greek,
    Arabic,
    Hebrew,
    Armenian,
    Georgian,
    Indic,
    Thai,
    Japanese,
    Han,
    Hangul,
}
use Script::*;

/// Code, writing system, how names of the language begin (English name first),
/// other codes.
const LANGUAGES: &[(&str, Script, &[&str], &[&str])] = &[
    ("en", Latin, &["english", "англ"], &["eng"]),
    ("ru", Cyrillic, &["russian", "русск", "рус"], &["rus"]),
    ("uk", Cyrillic, &["ukrain", "украин", "україн"], &["ukr", "ua"]),
    ("be", Cyrillic, &["belarus", "byelorus", "белорус", "белару"], &["bel", "by"]),
    ("de", Latin, &["german", "deutsch", "немец"], &["deu", "ger", "ge"]),
    ("fr", Latin, &["french", "franç", "франц"], &["fra", "fre"]),
    ("es", Latin, &["spanish", "españ", "испан"], &["spa", "sp"]),
    ("it", Latin, &["italian", "итал"], &["ita"]),
    ("pt", Latin, &["portug", "порту"], &["por"]),
    ("pl", Latin, &["polish", "polski", "польск"], &["pol"]),
    ("cs", Latin, &["czech", "чешск"], &["ces", "cze", "cz"]),
    ("sk", Latin, &["slovak", "словац"], &["slk", "slo"]),
    ("sl", Latin, &["sloven", "словен"], &["slv"]),
    ("nl", Latin, &["dutch", "nederl", "нидерл", "голланд"], &["nld", "dut", "du"]),
    ("sv", Latin, &["swed", "швед"], &["swe", "sw"]),
    ("no", Latin, &["norweg", "норвеж"], &["nor", "nob", "nno", "nb", "nn"]),
    ("da", Latin, &["danish", "датск"], &["dan"]),
    ("fi", Latin, &["finnish", "финск"], &["fin"]),
    ("et", Latin, &["eston", "эстон"], &["est"]),
    ("lv", Latin, &["latvian", "латыш"], &["lav"]),
    ("lt", Latin, &["lithuan", "литов"], &["lit"]),
    ("hu", Latin, &["hungar", "венгер"], &["hun"]),
    ("ro", Latin, &["roman", "румын"], &["ron", "rum"]),
    ("bg", Cyrillic, &["bulgar", "болгар", "бълг"], &["bul"]),
    ("sr", Cyrillic, &["serb", "сербск", "српск"], &["srp"]),
    ("hr", Latin, &["croat", "хорват"], &["hrv"]),
    ("mk", Cyrillic, &["macedon", "македон"], &["mkd"]),
    ("sq", Latin, &["alban", "албан"], &["sqi", "alb"]),
    ("tr", Latin, &["turkish", "турец"], &["tur"]),
    ("az", Latin, &["azer", "азерб"], &["aze"]),
    ("kk", Cyrillic, &["kazakh", "казах", "қазақ"], &["kaz"]),
    ("ky", Cyrillic, &["kyrgyz", "киргиз", "кыргыз"], &["kir"]),
    ("uz", Latin, &["uzbek", "узбек"], &["uzb"]),
    ("tg", Cyrillic, &["tajik", "таджик"], &["tgk"]),
    ("tt", Cyrillic, &["tatar", "татар"], &["tat"]),
    ("ba", Cyrillic, &["bashkir", "башкир"], &["bak"]),
    ("mn", Cyrillic, &["mongol", "монгол"], &["mon"]),
    ("el", Greek, &["greek", "гречес", "ελλην"], &["ell", "gre", "gr"]),
    ("la", Latin, &["latin", "латин"], &["lat"]),
    ("eo", Latin, &["esperanto", "эсперанто"], &["epo"]),
    ("ga", Latin, &["irish", "ирланд"], &["gle"]),
    ("cy", Latin, &["welsh", "валлий"], &["cym", "wel"]),
    ("eu", Latin, &["basque", "баскс"], &["eus", "baq"]),
    ("ca", Latin, &["catalan", "катал"], &["cat"]),
    ("is", Latin, &["iceland", "исланд"], &["isl", "ice"]),
    ("af", Latin, &["afrikaans", "африкаанс"], &["afr"]),
    ("sw", Latin, &["swahili", "суахили"], &["swa"]),
    ("id", Latin, &["indones", "индонез"], &["ind"]),
    ("ms", Latin, &["malay", "малайск"], &["msa", "may"]),
    ("vi", Latin, &["vietnam", "вьетн"], &["vie"]),
    ("tl", Latin, &["tagalog", "filipino", "тагал"], &["tgl"]),
    ("he", Hebrew, &["hebrew", "иврит"], &["heb", "iw"]),
    ("yi", Hebrew, &["yiddish", "идиш"], &["yid"]),
    ("ar", Arabic, &["arabic", "араб"], &["ara"]),
    ("fa", Arabic, &["persian", "farsi", "персид"], &["fas", "per"]),
    ("ur", Arabic, &["urdu", "урду"], &["urd"]),
    ("hy", Armenian, &["armenian", "армян"], &["hye", "arm"]),
    ("ka", Georgian, &["georgian", "грузин"], &["kat", "geo"]),
    ("hi", Indic, &["hindi", "хинди"], &["hin"]),
    ("sa", Indic, &["sanskrit", "санскр"], &["san"]),
    ("bn", Indic, &["bengali", "бенгал"], &["ben"]),
    ("ta", Indic, &["tamil", "тамил"], &["tam"]),
    ("th", Thai, &["thai", "тайск"], &["tha"]),
    ("ja", Japanese, &["japan", "япон", "日本"], &["jpn", "jp"]),
    ("zh", Han, &["chinese", "китай", "中文", "汉"], &["zho", "chi", "cn"]),
    ("ko", Hangul, &["korean", "корей", "한국"], &["kor", "kr"]),
];

pub fn codes() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|l| l.0)
}

/// `EnglishUnitedStates`, `eng`, `Англо` → `en`; empty when unknown.
pub fn code(name: &str) -> &'static str {
    let n = name.trim().to_lowercase();
    if n.is_empty() {
        return "";
    }
    LANGUAGES
        .iter()
        .find(|l| l.0 == n || l.3.contains(&n.as_str()) || l.2.iter().any(|p| n.starts_with(p)))
        .map_or("", |l| l.0)
}

/// Finds a pair such as "En-Ru", "eng_rus", "English-Russian" or
/// "Англо-русский" in the name of a dictionary.
pub fn guess(name: &str) -> Option<(&'static str, &'static str)> {
    // Words with what separates each from the previous one.
    let mut words: Vec<(String, String)> = Vec::new();
    let mut gap = String::new();
    let mut inside = false;
    let mut before = ' ';
    for c in name.chars() {
        if c.is_alphabetic() {
            // UniversalEnRu
            let hump = c.is_uppercase() && before.is_lowercase();
            if !inside || hump {
                words.push((std::mem::take(&mut gap), String::new()));
            }
            words.last_mut().unwrap().1.push(c);
            inside = true;
        } else {
            inside = false;
            gap.push(c);
        }
        before = c;
    }
    for w in words.windows(2) {
        let (a, b, gap) = (&w[0].1, &w[1].1, w[1].0.trim());
        let short = a.chars().count() <= 3 || b.chars().count() <= 3;
        // Two letters are often just a word, so codes need a proper separator.
        if short && !matches!(gap, "-" | "_" | "–" | "—" | ">" | "->" | "→" | "/") && !(gap.is_empty() && w[1].0.is_empty()) {
            continue;
        }
        let (a, b) = (code(a), code(b));
        if !a.is_empty() && !b.is_empty() {
            return Some((a, b));
        }
    }
    None
}

pub fn script(code: &str) -> Option<Script> {
    LANGUAGES.iter().find(|l| l.0 == code).map(|l| l.1)
}

/// The writing system most letters of a text belong to.
pub fn script_of(text: &str) -> Option<Script> {
    let mut seen: Vec<(Script, usize)> = Vec::new();
    for c in text.chars() {
        let s = match c as u32 {
            0x41..=0x5a | 0x61..=0x7a | 0xc0..=0x24f | 0x1e00..=0x1eff => Latin,
            0x370..=0x3ff | 0x1f00..=0x1fff => Greek,
            0x400..=0x52f => Cyrillic,
            0x530..=0x58f => Armenian,
            0x590..=0x5ff => Hebrew,
            0x600..=0x6ff | 0x750..=0x77f => Arabic,
            0x900..=0xdff => Indic,
            0xe00..=0xe7f => Thai,
            0x10a0..=0x10ff => Georgian,
            0x3040..=0x30ff => Japanese,
            0x3400..=0x9fff => Han,
            0x1100..=0x11ff | 0xac00..=0xd7af => Hangul,
            _ => continue,
        };
        match seen.iter_mut().find(|x| x.0 == s) {
            Some(x) => x.1 += 1,
            None => seen.push((s, 1)),
        }
    }
    seen.into_iter().max_by_key(|x| x.1).map(|x| x.0)
}

/// Whether a word could belong to the language.
pub fn fits(word: &str, code: &str) -> bool {
    match (script_of(word), script(code)) {
        (Some(w), Some(l)) => w == l || (w == Han && l == Japanese),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for (n, c) in [("EnglishUnitedStates", "en"), ("Russian", "ru"), ("GermanNewSpelling", "de"), ("ukr", "uk"), ("Klingon", ""), ("Latvian", "lv"), ("Latin", "la")] {
            assert_eq!(code(n), c, "{n}");
        }
    }
    #[test]
    fn pairs() {
        for (n, p) in [
            ("Oxford Advanced (En-En)", Some(("en", "en"))),
            ("FreeDict_En-Ru", Some(("en", "ru"))),
            ("UniversalEnRu", Some(("en", "ru"))),
            ("English - Italian dictionary", Some(("en", "it"))),
            ("Новый большой англо-русский словарь", Some(("en", "ru"))),
            ("eng_rus", Some(("en", "ru"))),
            ("To be or no to be", None),
            ("Longman 6", None),
            ("Collins COBUILD", None),
        ] {
            assert_eq!(guess(n), p, "{n}");
        }
    }
    #[test]
    fn scripts() {
        assert!(fits("dog", "en") && !fits("собака", "en") && fits("собака", "ru") && fits("漢字", "ja") && fits("123", "en"));
    }
}
