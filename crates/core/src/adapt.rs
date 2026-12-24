//! Dictionaries are drawn for white paper. For the dark theme this keeps the
//! hues of their colours but moves lightness to where it can be read.
//!
//! Style sheets are rewritten once, instead of every element of every page:
//! that is fast, and sections that open on a tap get right colours as well.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use encoding_rs::{Encoding, UTF_8};
use std::borrow::Cow;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Adapt {
    /// As the dictionary wants.
    No,
    Dark,
    /// Pale text gets darker on a light page.
    Light,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Color {
    h: f32,
    s: f32,
    l: f32,
    a: f32,
    /// Perceived lightness: pure blue is darker than pure yellow.
    y: f32,
}

const NAMES: &str = "aliceblue f0f8ff antiquewhite faebd7 aqua 00ffff aquamarine 7fffd4 azure f0ffff beige f5f5dc bisque ffe4c4 black 000000 \
blanchedalmond ffebcd blue 0000ff blueviolet 8a2be2 brown a52a2a burlywood deb887 cadetblue 5f9ea0 chartreuse 7fff00 chocolate d2691e coral ff7f50 \
cornflowerblue 6495ed cornsilk fff8dc crimson dc143c cyan 00ffff darkblue 00008b darkcyan 008b8b darkgoldenrod b8860b darkgray a9a9a9 darkgreen 006400 \
darkgrey a9a9a9 darkkhaki bdb76b darkmagenta 8b008b darkolivegreen 556b2f darkorange ff8c00 darkorchid 9932cc darkred 8b0000 darksalmon e9967a \
darkseagreen 8fbc8f darkslateblue 483d8b darkslategray 2f4f4f darkslategrey 2f4f4f darkturquoise 00ced1 darkviolet 9400d3 deeppink ff1493 \
deepskyblue 00bfff dimgray 696969 dimgrey 696969 dodgerblue 1e90ff firebrick b22222 floralwhite fffaf0 forestgreen 228b22 fuchsia ff00ff gainsboro dcdcdc \
ghostwhite f8f8ff gold ffd700 goldenrod daa520 gray 808080 green 008000 greenyellow adff2f grey 808080 honeydew f0fff0 hotpink ff69b4 indianred cd5c5c \
indigo 4b0082 ivory fffff0 khaki f0e68c lavender e6e6fa lavenderblush fff0f5 lawngreen 7cfc00 lemonchiffon fffacd lightblue add8e6 lightcoral f08080 \
lightcyan e0ffff lightgoldenrodyellow fafad2 lightgray d3d3d3 lightgreen 90ee90 lightgrey d3d3d3 lightpink ffb6c1 lightsalmon ffa07a lightseagreen 20b2aa \
lightskyblue 87cefa lightslategray 778899 lightslategrey 778899 lightsteelblue b0c4de lightyellow ffffe0 lime 00ff00 limegreen 32cd32 linen faf0e6 \
magenta ff00ff maroon 800000 mediumaquamarine 66cdaa mediumblue 0000cd mediumorchid ba55d3 mediumpurple 9370db mediumseagreen 3cb371 \
mediumslateblue 7b68ee mediumspringgreen 00fa9a mediumturquoise 48d1cc mediumvioletred c71585 midnightblue 191970 mintcream f5fffa mistyrose ffe4e1 \
moccasin ffe4b5 navajowhite ffdead navy 000080 oldlace fdf5e6 olive 808000 olivedrab 6b8e23 orange ffa500 orangered ff4500 orchid da70d6 \
palegoldenrod eee8aa palegreen 98fb98 paleturquoise afeeee palevioletred db7093 papayawhip ffefd5 peachpuff ffdab9 peru cd853f pink ffc0cb plum dda0dd \
powderblue b0e0e6 purple 800080 rebeccapurple 663399 red ff0000 rosybrown bc8f8f royalblue 4169e1 saddlebrown 8b4513 salmon fa8072 sandybrown f4a460 \
seagreen 2e8b57 seashell fff5ee sienna a0522d silver c0c0c0 skyblue 87ceeb slateblue 6a5acd slategray 708090 slategrey 708090 snow fffafa springgreen 00ff7f \
steelblue 4682b4 tan d2b48c teal 008080 thistle d8bfd8 tomato ff6347 turquoise 40e0d0 violet ee82ee wheat f5deb3 white ffffff whitesmoke f5f5f5 \
yellow ffff00 yellowgreen 9acd32";

fn named(name: &str) -> Option<&'static str> {
    if !name.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let mut words = NAMES.split(' ');
    while let (Some(n), Some(hex)) = (words.next(), words.next()) {
        if n.eq_ignore_ascii_case(name) {
            return Some(hex);
        }
    }
    None
}

impl Color {
    fn rgb(r: f32, g: f32, b: f32, a: f32) -> Self {
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let (d, l) = (max - min, (max + min) / 2.0);
        let h = match d {
            0.0 => 0.0,
            _ if max == r => ((g - b) / d).rem_euclid(6.0),
            _ if max == g => (b - r) / d + 2.0,
            _ => (r - g) / d + 4.0,
        };
        let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
        Color { h: h * 60.0, s, l, a, y: 0.299 * r + 0.587 * g + 0.114 * b }
    }

    /// One channel of a colour with this hue: 0 red, 8 green, 4 blue.
    fn channel(h: f32, s: f32, l: f32, n: f32) -> f32 {
        let k = (n + h / 30.0) % 12.0;
        l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    }

    fn hex(s: &str) -> Option<Self> {
        if !s.is_ascii() {
            return None;
        }
        let wide = match s.len() {
            3 | 4 => 1,
            6 | 8 => 2,
            _ => return None,
        };
        let mut v = [0.0, 0.0, 0.0, 1.0];
        for (i, part) in v.iter_mut().enumerate().take(s.len() / wide) {
            let n = u8::from_str_radix(&s[i * wide..(i + 1) * wide], 16).ok()? as f32;
            *part = if wide == 1 { n / 15.0 } else { n / 255.0 };
        }
        Some(Color::rgb(v[0], v[1], v[2], v[3]))
    }

    /// `#abc`, `navy`, `rgb(...)` or `hsl(...)`.
    fn parse(s: &str) -> Option<Self> {
        if let Some(hex) = s.strip_prefix('#') {
            return Color::hex(hex);
        }
        let Some((name, args)) = s.split_once('(') else { return Color::hex(named(s)?) };
        let mut v = [0.0f32, 0.0, 0.0, 1.0];
        let mut count = 0;
        let parts = args.trim_end_matches(')').split([',', '/', ' ']).map(str::trim).filter(|p| !p.is_empty());
        for (slot, p) in v.iter_mut().zip(parts) {
            let percent = p.ends_with('%');
            let n: f32 = p.trim_end_matches(['%', 'd', 'e', 'g']).parse().ok()?;
            *slot = if percent { n / 100.0 } else if count < 3 && name.to_ascii_lowercase().starts_with("rgb") { n / 255.0 } else { n };
            count += 1;
        }
        if count < 3 {
            return None;
        }
        match name.to_ascii_lowercase().as_str() {
            "rgb" | "rgba" => Some(Color::rgb(v[0], v[1], v[2], v[3])),
            "hsl" | "hsla" => {
                let (h, at) = (v[0].rem_euclid(360.0), |n| Color::channel(v[0].rem_euclid(360.0), v[1], v[2], n));
                Some(Color { h, ..Color::rgb(at(0.0), at(8.0), at(4.0), v[3]) })
            }
            _ => None,
        }
    }

    fn css(self, s: f32, l: f32) -> String {
        let at = |n| (Color::channel(self.h, s, l, n) * 255.0).round() as u8;
        let (r, g, b) = (at(0.0), at(8.0), at(4.0));
        if self.a < 1.0 { format!("rgba({r},{g},{b},{:.2})", self.a) } else { format!("#{r:02x}{g:02x}{b:02x}") }
    }

    /// Raises lightness until the colour is bright to the eye, not just by
    /// number: blue needs far more than yellow.
    fn readable(self) -> String {
        let (s, l) = self.bright();
        self.css(s, l)
    }

    /// Saturation and lightness of the readable colour.
    fn bright(self) -> (f32, f32) {
        let s = self.s.min(0.75);
        let mut l = 0.6 + (1.0 - s) * 0.27;
        let seen = |l| 0.299 * Color::channel(self.h, s, l, 0.0) + 0.587 * Color::channel(self.h, s, l, 8.0) + 0.114 * Color::channel(self.h, s, l, 4.0);
        while l < 0.88 && seen(l) < 0.68 {
            l += 0.02;
        }
        (s, l)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Text,
    Back,
    Edge,
}

fn role(property: &str) -> Option<Role> {
    let p = property.trim().trim_start_matches("-webkit-").trim_start_matches(['*', '_']).to_ascii_lowercase();
    match p.as_str() {
        "color" | "text-fill-color" | "text-decoration-color" | "text-decoration" | "text-emphasis-color" => Some(Role::Text),
        // A pale shadow on a dark page would glow.
        "background" | "background-color" | "background-image" | "box-shadow" | "text-shadow" => Some(Role::Back),
        _ if p.starts_with("border") || p.starts_with("outline") || p.starts_with("column-rule") => Some(Role::Edge),
        _ => None,
    }
}

fn change(c: Color, role: Role, to: Adapt) -> Option<String> {
    match (to, role) {
        (Adapt::Dark, Role::Text) if c.y < 0.6 && c.a > 0.0 => Some(c.readable()),
        (Adapt::Dark, Role::Back) if c.a > 0.05 && c.y > 0.4 => Some(if c.l > 0.97 { "transparent".into() } else { c.css(c.s.min(0.4), 0.2) }),
        // White lines on white paper were not meant to be seen.
        (Adapt::Dark, Role::Edge) if c.l > 0.97 => Some("transparent".into()),
        (Adapt::Dark, Role::Edge) if c.a > 0.05 => Some(c.css(c.s.min(0.5), 0.35)),
        (Adapt::Light, Role::Text) if c.y > 0.5 => {
            let l = if c.s < 0.1 { 0.4 } else if c.h > 40.0 && c.h < 200.0 { 0.27 } else { 0.38 };
            Some(c.css((c.s * 1.1).min(1.0), l))
        }
        _ => None,
    }
}

/// The end of a piece of a style sheet in which brackets, strings and comments
/// are whole, up to one of `stops` or to the end.
pub(crate) fn piece(s: &str, stops: &[u8]) -> usize {
    let b = s.as_bytes();
    let (mut i, mut depth) = (0, 0);
    while i < b.len() {
        match b[i] {
            c if depth == 0 && stops.contains(&c) => return i,
            b'\\' => i += 1,
            q @ (b'"' | b'\'') => {
                i += 1;
                // A forgotten quote ends with its line, as in browsers.
                while i < b.len() && b[i] != q && b[i] != b'\n' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => i = s[i..].find("*/").map_or(b.len(), |n| i + n + 1),
            // An address may hold anything, quotes too.
            b'(' if s[..i].to_ascii_lowercase_ends("url") && !matches!(s[i + 1..].trim_start().as_bytes().first(), Some(b'"' | b'\'')) => {
                i = s[i..].find(')').map_or(b.len(), |n| i + n);
            }
            b'(' => depth += 1,
            b')' if depth > 0 => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    b.len()
}

trait EndsWith {
    fn to_ascii_lowercase_ends(&self, end: &str) -> bool;
}
impl EndsWith for str {
    fn to_ascii_lowercase_ends(&self, end: &str) -> bool {
        self.len() >= end.len() && self.as_bytes()[self.len() - end.len()..].eq_ignore_ascii_case(end.as_bytes())
    }
}

/// Variables hold colours without saying what they are for. So each gets copies
/// for text, backgrounds and lines, and a property takes the copy it needs.
fn copy(role: Role, to: Adapt) -> Option<&'static str> {
    match (to, role) {
        (Adapt::Dark | Adapt::Light, Role::Text) => Some("--text"),
        (Adapt::Dark, Role::Back) => Some("--back"),
        (Adapt::Dark, Role::Edge) => Some("--edge"),
        _ => None,
    }
}
/// Longer variables are pictures, not colours.
const LONGEST: usize = 300;

/// The colours of one value.
fn value(v: &str, role: Role, to: Adapt) -> Cow<'_, str> {
    let b = v.as_bytes();
    let mut out = String::new();
    let (mut from, mut i) = (0, 0);
    while i < b.len() {
        if !(b[i] == b'#' || b[i].is_ascii_alphabetic()) {
            // Not into the middle of a word.
            i += if b[i] == b'-' || b[i].is_ascii_digit() {
                b[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'-' || **c == b'.').count().max(1)
            } else { 1 };
            continue;
        }
        let mut end = i + 1 + b[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'-').count();
        let name = v[i..end].to_ascii_lowercase();
        if b.get(end) == Some(&b'(') {
            match name.as_str() {
                "rgb" | "rgba" | "hsl" | "hsla" => end = v[end..].find(')').map_or(b.len(), |n| end + n + 1),
                "var" => {
                    let inside = &v[end + 1..];
                    let inside = &inside[..piece(inside, b")")];
                    let next = (end + 1 + inside.len() + 1).min(b.len());
                    if let Some(copy) = copy(role, to) {
                        let (name, other) = inside.split_once(',').map_or((inside, None), |(n, o)| (n, Some(o)));
                        let name = name.trim();
                        let other = other.map_or(String::new(), |o| format!(",{}", value(o, role, to)));
                        out.push_str(&v[from..i]);
                        out.push_str(&format!("var({name}{copy},var({name}{other}))"));
                        from = next;
                    }
                    i = next;
                    continue;
                }
                "url" => {
                    i = end + 1 + piece(&v[end + 1..], b")");
                    continue;
                }
                _ => {
                    i = end + 1;
                    continue;
                }
            }
        }
        if let Some(new) = Color::parse(v[i..end].trim()).and_then(|c| change(c, role, to)) {
            out.push_str(&v[from..i]);
            out.push_str(&new);
            from = end;
        }
        i = end;
    }
    if from == 0 {
        return v.into();
    }
    out.push_str(&v[from..]);
    out.into()
}

fn declaration(out: &mut String, d: &str, to: Adapt) {
    if let Some((name, v)) = d.split_once(':') {
        // A comment may stand before the name.
        let bare = name.rsplit("*/").next().unwrap_or(name).trim();
        if bare.starts_with("--") {
            out.push_str(d);
            if v.len() <= LONGEST {
                for role in [Role::Text, Role::Back, Role::Edge] {
                    if let Some(copy) = copy(role, to) {
                        out.push_str(&format!(";{bare}{copy}:{}", value(v, role, to)));
                    }
                }
            }
            return;
        }
        if let Some(role) = role(bare) {
            out.push_str(name);
            out.push(':');
            out.push_str(&value(v, role, to));
            return;
        }
    }
    out.push_str(d);
}

/// What stands in a `style` attribute.
pub fn style(s: &str, to: Adapt) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let mut rest = s;
    loop {
        let n = piece(rest, b";");
        declaration(&mut out, &rest[..n], to);
        if n == rest.len() {
            return out;
        }
        out.push(';');
        rest = &rest[n + 1..];
    }
}

/// A whole style sheet.
pub fn css(s: &str, to: Adapt) -> Cow<'_, str> {
    if to == Adapt::No {
        return s.into();
    }
    let mut out = String::with_capacity(s.len() + s.len() / 16);
    let mut rest = s;
    while !rest.is_empty() {
        let n = piece(rest, b";{}");
        match rest.as_bytes().get(n) {
            // A selector, or the head of a block of rules.
            Some(b'{') => out.push_str(&rest[..n]),
            _ => declaration(&mut out, &rest[..n], to),
        }
        if let Some(&c) = rest.as_bytes().get(n) {
            out.push(c as char);
            rest = &rest[n + 1..];
        } else {
            break;
        }
    }
    out.into()
}

/// The text of a style sheet file, which may be in an old encoding.
pub fn decode(data: &[u8]) -> Cow<'_, str> {
    let named = data.strip_prefix(b"@charset \"").and_then(|d| Encoding::for_label(d.split(|&b| b == b'"').next()?));
    // A sheet whose first line can be read is not in UTF-16. A mark at the start wins over all.
    named.unwrap_or(UTF_8).output_encoding().decode(data).0
}

/// Rules for a light or a dark system follow the theme of the app instead.
pub fn scheme(s: &str, dark: bool) -> Cow<'_, str> {
    const KEY: &str = "prefers-color-scheme";
    let lower = s.to_ascii_lowercase();
    let mut out = String::new();
    let (mut from, mut at) = (0, 0);
    while let Some(n) = lower[at..].find(KEY) {
        let start = at + n;
        at = start + KEY.len();
        let open = s[..start].trim_end().len();
        let Some(close) = s[at..].find(')') else { break };
        let wanted = lower[at..at + close].trim_start().strip_prefix(':').map(str::trim);
        let fits = match wanted {
            Some("dark") => dark,
            Some("light") => !dark,
            _ => continue,
        };
        if !s[..open].ends_with('(') {
            continue;
        }
        // Always true, or never.
        out.push_str(&s[from..open]);
        out.push_str(if fits { "min-width:0" } else { "min-width:999999px" });
        at += close;
        from = at;
    }
    if from == 0 {
        return s.into();
    }
    out.push_str(&s[from..]);
    out.into()
}

/// The value of an attribute such as `color` of `font`.
pub fn attribute(name: &str, v: &str, to: Adapt) -> Option<String> {
    let role = match name {
        "color" | "text" => Role::Text,
        "bgcolor" => Role::Back,
        "bordercolor" => Role::Edge,
        _ => return None,
    };
    // Old pages write a number without the sign.
    let c = Color::parse(v.trim()).or_else(|| Color::hex(v.trim()))?;
    change(c, role, to)
}

/// A drawing in dark ink only, such as a navy loudspeaker. One that has a
/// light part too brings its own contrast and stays as it is. A drawing that is
/// a part of the page, not a file, takes `currentColor` from the text around.
pub fn svg(s: &str, file: bool) -> Cow<'_, str> {
    let mut out = String::with_capacity(s.len());
    let mut from = 0;
    let mut at = 0;
    let mut inked = false;
    // Whichever comes first: the keys may stand in any order.
    while let Some((n, key)) = ["fill", "stroke", "stop-color"].iter().filter_map(|k| Some((s[at..].find(k)? + at, *k))).min() {
        at = n + key.len();
        let tail = &s[at..];
        let sign = tail.trim_start();
        if !sign.starts_with([':', '=']) || s[..n].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-') {
            continue;
        }
        let begin = at + (tail.len() - sign[1..].trim_start().trim_start_matches(['"', '\'']).len());
        let len = match s[begin..].find([';', '"', '\'', '}', '>', ')', '\n']) {
            Some(n) => n + s[begin + n..].starts_with(')') as usize,
            None => break,
        };
        at = begin;
        let Some(c) = Color::parse(s[begin..begin + len].trim()) else { continue };
        if c.y > 0.55 && c.a > 0.0 {
            return s.into();
        }
        inked = true;
        out.push_str(&s[from..begin]);
        out.push_str(&c.readable());
        from = begin + len;
        at = from;
    }
    out.push_str(&s[from..]);
    if !inked {
        // Without any colour it is black.
        let Some(at) = s.find("<svg") else { return s.into() };
        let head = &s[at..at + s[at..].find('>').unwrap_or(s.len() - at)];
        let has = |name: &str| head.split_ascii_whitespace().any(|a| a.strip_prefix(name).is_some_and(|v| v.starts_with('=')));
        let mut more = String::new();
        if !has("fill") {
            more.push_str(" fill=\"#dedede\"");
        }
        if file && !has("color") && s.to_ascii_lowercase().contains("currentcolor") {
            more.push_str(" color=\"#dedede\"");
        }
        return format!("{}{more}{}", &s[..at + 4], &s[at + 4..]).into();
    }
    out.into()
}

/// A pixel of a drawing in dark ink for the dark theme. Paler ones, where the
/// ink meets the paper, get darker instead.
pub fn lit([r, g, b]: [u8; 3]) -> [u8; 3] {
    let c = Color::rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0);
    let (s, l) = c.bright();
    let paper = c.y * c.y;
    let l = l * (1.0 - paper) + 0.12 * paper;
    [0.0, 8.0, 4.0].map(|n| (Color::channel(c.h, s, l, n) * 255.0).round() as u8)
}

/// The same for pictures inside `data:` addresses. None for those that stay.
pub fn data_picture(url: &str) -> Option<String> {
    if let Some(data) = ["png", "gif"].iter().find_map(|k| url.strip_prefix("data:image/")?.strip_prefix(k)?.strip_prefix(";base64,")) {
        let data = STANDARD.decode(data.trim()).ok()?;
        return match crate::ink::light(&data) {
            Cow::Owned(new) => Some(format!("data:image/png;base64,{}", STANDARD.encode(new))),
            Cow::Borrowed(_) => None,
        };
    }
    let rest = url.strip_prefix("data:image/svg+xml")?;
    let (kind, data) = rest.split_once(',')?;
    let text = if kind.ends_with(";base64") {
        String::from_utf8(STANDARD.decode(data.trim()).ok()?).ok()?
    } else {
        crate::render::url_decode(data)
    };
    Some(format!("data:image/svg+xml;base64,{}", STANDARD.encode(&*svg(&text, true))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_sheets() {
        let dark = |s: &str| css(s, Adapt::Dark).into_owned();
        assert_eq!(dark("a:hover{color:#fff}"), "a:hover{color:#fff}");
        assert_eq!(dark("b{background:#fff url(a;b.png) no-repeat;x:y}"), "b{background:transparent url(a;b.png) no-repeat;x:y}");
        // The page of an open section and dark text on it.
        let open = dark("@media screen{.is-active .body{color:navy;background-color:#FDF3F0}}");
        assert!(open.contains("background-color:#47281f") && !open.contains("navy"), "{open}");
        assert_eq!(dark("a{border:1px solid black}/*x:red;*/"), "a{border:1px solid #595959}/*x:red;*/");
        assert_eq!(
            dark(":root{--ink: #000}i{color:var(--ink)}"),
            ":root{--ink: #000;--ink--text: #dedede;--ink--back: #000;--ink--edge: #595959}i{color:var(--ink--text,var(--ink))}"
        );
        assert_eq!(dark("i{color:var( --a , var(--b,#000)) !important}"), "i{color:var(--a--text,var(--a, var(--b--text,var(--b,#dedede)))) !important}");
        assert_eq!(dark("i{width:var(--w)}"), "i{width:var(--w)}");
        assert_eq!(css("a{border-color:var(--e)}", Adapt::Light), "a{border-color:var(--e)}");
        assert_eq!(dark("a{text-shadow:0 1px 0 #fff;border:1px solid white;box-shadow:0 0 5px #000}"), "a{text-shadow:0 1px 0 transparent;border:1px solid transparent;box-shadow:0 0 5px #000}");
        // The rest of the sheet survives a forgotten quote.
        assert_eq!(dark("a{content:\"x;}\nb{color:#000}\n"), "a{content:\"x;}\nb{color:#dedede}\n");
        assert_eq!(dark("i{color:red!important;font:12px red}"), format!("i{{color:{}!important;font:12px red}}", Color::parse("red").unwrap().readable()));
        assert_eq!(dark("p{content:\"color:red;}\"}"), "p{content:\"color:red;}\"}");
        assert_eq!(dark("a{color:rgba(0, 0, 0, 0.5)"), "a{color:rgba(222,222,222,0.50)");
        assert_eq!(dark("жизнь{color:#000}ё"), "жизнь{color:#dedede}ё");
        assert_eq!(css("a{color:#ff0}", Adapt::Light), "a{color:#8a8a00}");
        assert_eq!(style("COLOR: white; Background: White", Adapt::Dark), "COLOR: white; Background: transparent");
        assert_eq!(attribute("color", "000080", Adapt::Dark), attribute("color", "navy", Adapt::Dark));
        for s in ["", "}", "{", "a{b:url(", "a{color:#", "a{color:var(", "a{color:var(--x", "a{color:var(--x,", "--", "--:", "/*", "\"", "a{color:rgb(1"] {
            dark(s);
        }
    }

    #[test]
    fn pictures() {
        let bright = Color::parse("#283583").unwrap().readable();
        assert_eq!(svg("<svg><path fill=\"#283583\" d=\"\"/></svg>", true), format!("<svg><path fill=\"{bright}\" d=\"\"/></svg>"));
        assert_eq!(svg("<svg><path fill-rule=\"evenodd\"/></svg>", true), "<svg fill=\"#dedede\"><path fill-rule=\"evenodd\"/></svg>");
        let disc = "<svg><circle fill=\"navy\"/><path style=\"fill:#fff;stroke:none\"/></svg>";
        assert_eq!(svg(disc, true), disc);
        let line = "<svg fill=\"none\" stroke=\"currentColor\"><path/></svg>";
        assert_eq!(svg(line, false), line);
        assert_eq!(svg(line, true), "<svg color=\"#dedede\" fill=\"none\" stroke=\"currentColor\"><path/></svg>");
        assert_eq!(data_picture("data:image/svg+xml,%3Csvg%3E%3C/svg%3E").unwrap(), format!("data:image/svg+xml;base64,{}", STANDARD.encode("<svg fill=\"#dedede\"></svg>")));
    }
    #[test]
    fn themes_and_encodings() {
        let sheet = "@media screen and (Prefers-Color-Scheme : dark){a{b:c}}@media (prefers-color-scheme:light){}";
        assert_eq!(scheme(sheet, true), "@media screen and (min-width:0){a{b:c}}@media (min-width:999999px){}");
        assert_eq!(scheme(sheet, false), "@media screen and (min-width:999999px){a{b:c}}@media (min-width:0){}");
        for s in ["a{}", "(prefers-color-scheme)", "prefers-color-scheme:dark", "(prefers-color-scheme:"] {
            assert_eq!(scheme(s, true), s);
        }
        assert_eq!(decode(b"\xef\xbb\xbfa{}"), "a{}");
        assert_eq!(decode(b"\xff\xfea\0{\0}\0"), "a{}");
        assert_eq!(decode(b"@charset \"gbk\";/*\xd6\xd0*/"), "@charset \"gbk\";/*\u{4e2d}*/");
        assert_eq!(decode("ё{}".as_bytes()), "ё{}");
    }
}
