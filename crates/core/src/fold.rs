use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// The form words are compared in: no case, accents or punctuation, so that
/// "cafe" finds "Café" and "еще" finds "ещё".
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.nfkd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if (c.is_whitespace() || matches!(c, '-' | '‐'..='―' | '_' | '/'))
            && !out.is_empty()
            && !out.ends_with(' ')
        {
            out.push(' ');
        }
    }
    out.truncate(out.trim_end().len());
    if out.is_empty() {
        // Entries such as "!" or "€" consist of punctuation only.
        return s.trim().to_lowercase();
    }
    out
}

/// Base forms an inflected English word may come from, most likely first.
/// Only for the list of similar words: articles are found by Hunspell dictionaries.
pub fn base_forms(word: &str) -> Vec<String> {
    let w = fold(word);
    let mut out: Vec<String> = Vec::new();
    if !w.is_ascii() || w.contains(' ') {
        return out;
    }
    let mut add = |s: String| {
        if s.len() >= 2 && s != w && !out.contains(&s) {
            out.push(s)
        }
    };
    for (end, subs) in [
        ("ies", &["y", "ie"][..]),
        ("ves", &["f", "fe"]),
        ("es", &["", "e"]),
        ("s", &[""]),
        ("ied", &["y"]),
        ("ed", &["", "e"]),
        ("ying", &["ie", "y"]),
        ("ing", &["", "e"]),
        ("iest", &["y"]),
        ("est", &["", "e"]),
        ("ier", &["y"]),
        ("er", &["", "e"]),
        ("ily", &["y"]),
        ("ly", &[""]),
    ] {
        let Some(stem) = w.strip_suffix(end).filter(|s| s.len() >= 2) else { continue };
        let b = stem.as_bytes();
        // running -> run
        if matches!(end, "ed" | "ing" | "er" | "est") && b[b.len() - 1] == b[b.len() - 2] {
            add(stem[..stem.len() - 1].to_string());
        }
        for sub in subs {
            add(format!("{stem}{sub}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folding() {
        assert_eq!(fold("  Café-au  Lait! "), "cafe au lait");
        assert_eq!(fold("Ещё"), "еще");
        assert_eq!(fold("don't"), "dont");
        assert_eq!(fold("€"), "€");
        assert_eq!(fold("日本語"), "日本語");
    }
    #[test]
    fn english_forms() {
        for (from, to) in [("horses", "horse"), ("running", "run"), ("studies", "study"), ("wolves", "wolf"), ("making", "make"), ("happiest", "happy")] {
            assert!(base_forms(from).contains(&to.to_string()), "{from}");
        }
    }
}
