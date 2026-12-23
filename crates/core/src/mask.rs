//! Search by a pattern: `*` any letters, `?` one letter, `[abc]`, `[a-c]`,
//! `[!abc]` one of these or none of these, `\*` the sign itself.

use crate::fold::fold;

enum Part {
    Text(char),
    One,
    Any,
    Set(bool, Vec<(char, char)>),
}

pub struct Mask {
    /// What every match begins with.
    pub start: String,
    parts: Vec<Part>,
}

impl Mask {
    /// None when the text has no special signs.
    pub fn new(text: &str) -> Option<Mask> {
        let one = |c: char| fold(&c.to_string()).chars().next();
        let mut parts = Vec::new();
        let mut special = false;
        let mut it = text.trim().chars().peekable();
        while let Some(c) = it.next() {
            match c {
                '\\' => parts.extend(it.next().and_then(one).map(Part::Text)),
                '*' => parts.push(Part::Any),
                '?' => parts.push(Part::One),
                '[' if it.clone().any(|c| c == ']') => {
                    let not = it.next_if(|c| matches!(c, '!' | '^')).is_some();
                    let inside: Vec<char> = it.by_ref().take_while(|c| *c != ']').filter_map(|c| if c == '-' { Some(c) } else { one(c) }).collect();
                    let mut set = Vec::new();
                    let mut rest = &inside[..];
                    while let [a, tail @ ..] = rest {
                        rest = match tail {
                            ['-', b, tail @ ..] => {
                                set.push((*a, *b));
                                tail
                            }
                            _ => {
                                set.push((*a, *a));
                                tail
                            }
                        };
                    }
                    parts.push(Part::Set(not, set));
                }
                c if c.is_whitespace() || c == '-' => {
                    if !matches!(parts.last(), None | Some(Part::Text(' '))) {
                        parts.push(Part::Text(' '))
                    }
                }
                // Keys have no punctuation.
                c => parts.extend(one(c).filter(|c| c.is_alphanumeric()).map(Part::Text)),
            }
            special |= !matches!(parts.last(), None | Some(Part::Text(_)));
        }
        let start = parts.iter().map_while(|p| if let Part::Text(c) = p { Some(*c) } else { None }).collect();
        special.then_some(Mask { start, parts })
    }

    pub fn fits(&self, key: &str) -> bool {
        let key: Vec<char> = key.chars().collect();
        let (mut p, mut k) = (0, 0);
        // Where to go on from when the last `*` has to take one letter more.
        let mut back = None;
        loop {
            let ok = match (self.parts.get(p), key.get(k)) {
                (None, None) => return true,
                (Some(Part::Any), _) => {
                    back = Some((p + 1, k));
                    p += 1;
                    continue;
                }
                (Some(Part::Text(a)), Some(b)) => a == b,
                (Some(Part::One), Some(_)) => true,
                (Some(Part::Set(not, set)), Some(b)) => set.iter().any(|(x, y)| (x..=y).contains(&b)) != *not,
                _ => false,
            };
            if ok {
                p += 1;
                k += 1;
                continue;
            }
            match &mut back {
                Some((after, from)) if *from < key.len() => {
                    *from += 1;
                    (p, k) = (*after, *from);
                }
                _ => return false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks() {
        let fits = |m: &str, k: &str| Mask::new(m).unwrap().fits(k);
        assert!(Mask::new("plain, text").is_none());
        assert!(Mask::new("what\\?").is_none());
        assert!(fits("*ing", "running") && !fits("*ing", "rings"));
        assert!(fits("b?t", "bat") && !fits("b?t", "boat"));
        assert!(fits("b[ae]t", "bet") && !fits("b[!ae]t", "bet") && fits("[а-в]*", "вода"));
        assert!(fits("C*fé*s", "cafe cafes"));
        assert!(fits("hot *", "hot dog") && !fits("hot *", "hotel"));
        assert!(fits("a*b*c", "aXbXbXc"));
        assert_eq!(Mask::new("Ход*").unwrap().start, "ход");
        assert!(Mask::new("[abc").is_none());
    }
}
