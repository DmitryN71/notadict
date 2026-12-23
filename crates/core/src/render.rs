//! Turns article HTML into a self-contained page for a sandboxed frame.
//!
//! Every dictionary gets its own frame, so styles and scripts of one cannot
//! touch another or the app. Resources are embedded as `data:` URLs, and the
//! page policy forbids any network access.

use crate::formats::dsl::escape;
use base64::Engine as _;
use serde::Deserialize;

pub type Resolver<'a> = dyn Fn(&str) -> Option<Vec<u8>> + 'a;

const FRAME_JS: &str = include_str!("../assets/frame.js");
const FRAME_CSS: &str = include_str!("../assets/frame.css");
const POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; \
                      img-src data:; font-src data:; media-src data:";
/// Enough for any sane article; keeps a broken one from eating all memory.
const EMBED_LIMIT: usize = 24 << 20;

/// How the reader wants articles to look.
#[derive(Deserialize)]
#[serde(default)]
pub struct Look {
    pub dark: bool,
    /// Font size in percent.
    pub scale: u32,
    /// No margins, tighter lines.
    pub condensed: bool,
    /// Show optional parts (usually examples) without asking.
    pub extra: bool,
    /// Mark stressed vowels with colour instead of an accent.
    pub stress: bool,
    /// Whose text colours to use: 0 the dictionary's, 1 adapted in the dark
    /// theme, 2 always adapted.
    pub colors: u8,
    /// Tapping a word looks it up.
    pub tap: bool,
    /// Holding a word opens it in a new tab.
    pub hold: bool,
    /// The user's own style sheet, last in the page.
    pub css: String,
}
impl Default for Look {
    fn default() -> Self {
        Look { dark: false, scale: 100, condensed: false, extra: true, stress: false, colors: 1, tap: false, hold: false, css: String::new() }
    }
}

pub fn page(format: &str, articles: &[String], look: &Look, resolve: &Resolver) -> String {
    let mut inliner = Inliner { resolve, left: EMBED_LIMIT };
    let mut body = String::new();
    for a in articles {
        body.push_str("<article class=\"mdict\">");
        body.push_str(&inliner.html(a));
        body.push_str("</article>");
    }
    let theme = if look.dark { "dark" } else { "light" };
    let format = format.to_lowercase();
    let mut attrs = format!("data-theme=\"{theme}\" data-format=\"{format}\" data-colors=\"{}\"", look.colors);
    for (on, name) in [(look.condensed, "condensed"), (look.extra, "extra"), (look.stress, "stress"), (look.tap, "tap"), (look.hold, "hold")] {
        if on {
            attrs.push_str(&format!(" data-{name}"));
        }
    }
    let user = match look.css.trim() {
        "" => String::new(),
        css => format!("<style>{}</style>", css.replace("</", "<\\/")),
    };
    let zoom = look.scale.clamp(25, 500);
    format!(
        "<!doctype html><html {attrs}><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{POLICY}\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <style>{FRAME_CSS}</style><script>{FRAME_JS}</script></head><body style=\"zoom:{zoom}%\">{body}{user}</body></html>"
    )
}

pub fn mime(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "css" => "text/css",
        "js" => "text/javascript",
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "tif" | "tiff" => "image/tiff",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" | "spx" | "opus" => "audio/ogg",
        "m4a" | "aac" => "audio/mp4",
        "mp4" => "video/mp4",
        _ => "application/octet-stream",
    }
}

/// The resource name behind a link, or None for links that lead elsewhere.
pub fn local_name(url: &str) -> Option<String> {
    let url = url.trim();
    let path = match url.split_once(':') {
        Some((scheme, rest)) if scheme.len() > 1 && scheme.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+') => {
            match scheme.to_ascii_lowercase().as_str() {
                "file" | "sound" => rest.trim_start_matches('/'),
                _ => return None,
            }
        }
        _ => url,
    };
    if path.starts_with("//") || path.starts_with('#') || path.is_empty() {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap();
    Some(url_decode(path))
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (b[i], b.get(i + 1).copied().and_then(hex), b.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, ..) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

struct Inliner<'a> {
    resolve: &'a Resolver<'a>,
    left: usize,
}

struct Tag<'a> {
    name: String,
    /// Name as written, and the raw value without quotes.
    attrs: Vec<(&'a str, Option<&'a str>)>,
    /// Bytes from `<` to `>` inclusive.
    len: usize,
}

fn parse_tag(s: &str) -> Option<Tag<'_>> {
    let b = s.as_bytes();
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'-' | b':' | b'/') && i > 1 || b[i] == b'/' && i == 1) {
        if b[i] == b'/' && i > 1 {
            break;
        }
        i += 1;
    }
    let name = s[1..i].to_ascii_lowercase();
    if name.is_empty() || name == "/" {
        return None;
    }
    let mut attrs = Vec::new();
    loop {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        if b[i] == b'>' {
            return Some(Tag { name, attrs, len: i + 1 });
        }
        let start = i;
        i += 1;
        while i < b.len() && !b[i].is_ascii_whitespace() && !matches!(b[i], b'=' | b'>' | b'/') {
            i += 1;
        }
        let key = &s[start..i];
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() || b[i] != b'=' {
            attrs.push((key, None));
            continue;
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let quote = b.get(i).copied().filter(|q| matches!(q, b'"' | b'\''));
        let start = i + quote.is_some() as usize;
        i = start;
        while i < b.len() && quote.map_or(!b[i].is_ascii_whitespace() && b[i] != b'>', |q| b[i] != q) {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        attrs.push((key, Some(&s[start..i])));
        i += quote.is_some() as usize;
    }
}

fn find_ci(s: &str, needle: &str) -> Option<usize> {
    s.as_bytes().windows(needle.len()).position(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

impl Inliner<'_> {
    fn load(&mut self, name: &str) -> Option<Vec<u8>> {
        let data = (self.resolve)(name)?;
        self.left = self.left.checked_sub(data.len())?;
        Some(data)
    }

    fn data_url(&mut self, name: &str) -> Option<String> {
        let data = self.load(name)?;
        Some(format!("data:{};base64,{}", mime(name), base64::engine::general_purpose::STANDARD.encode(data)))
    }

    fn html(&mut self, s: &str) -> String {
        let mut out = String::with_capacity(s.len() * 2);
        let mut rest = s;
        while let Some(at) = rest.find('<') {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            if rest.starts_with("<!--") {
                let end = rest.find("-->").map_or(rest.len(), |n| n + 3);
                rest = &rest[end..];
                continue;
            }
            let Some(tag) = parse_tag(rest) else {
                out.push('<');
                rest = &rest[1..];
                continue;
            };
            let source = &rest[..tag.len];
            rest = &rest[tag.len..];
            let attr = |k: &str| tag.attrs.iter().find(|a| a.0.eq_ignore_ascii_case(k)).and_then(|a| a.1);
            match tag.name.as_str() {
                "link" => {
                    if let Some(name) = attr("href").and_then(local_name) {
                        if let Some(css) = self.load(&name) {
                            let css = self.css(&String::from_utf8_lossy(&css), &name);
                            out.push_str(&format!("<style>{}</style>", css.replace("</", "<\\/")));
                        }
                    }
                }
                "script" | "style" => {
                    let close = format!("</{}", tag.name);
                    let end = find_ci(rest, &close).unwrap_or(rest.len());
                    let inner = &rest[..end];
                    rest = rest[end..].split_once('>').map_or("", |r| r.1);
                    if tag.name == "style" {
                        out.push_str(&format!("<style>{}</style>", self.css(inner, "")));
                    } else if let Some(src) = attr("src") {
                        if let Some(js) = local_name(src).and_then(|n| self.load(&n)) {
                            let js = String::from_utf8_lossy(&js).replace("</script", "<\\/script");
                            out.push_str(&format!("<script>{js}</script>"));
                        }
                    } else {
                        out.push_str(source);
                        out.push_str(inner);
                        out.push_str("</script>");
                    }
                }
                // The policy blocks these anyway; without them there is less to go wrong.
                "base" | "meta" | "iframe" | "/iframe" => {}
                _ => self.tag(&mut out, &tag, source),
            }
        }
        out.push_str(rest);
        out
    }

    fn tag(&mut self, out: &mut String, tag: &Tag, source: &str) {
        let needs_work = tag.attrs.iter().any(|(k, v)| {
            v.is_some() && ["src", "srcset", "poster", "background"].iter().any(|n| k.eq_ignore_ascii_case(n))
                || k.eq_ignore_ascii_case("style") && v.is_some_and(|v| v.contains("url("))
        });
        if !needs_work {
            out.push_str(source);
            return;
        }
        out.push('<');
        out.push_str(&tag.name);
        for (key, value) in &tag.attrs {
            let lower = key.to_ascii_lowercase();
            let Some(value) = value else {
                out.push_str(&format!(" {key}"));
                continue;
            };
            let new = match lower.as_str() {
                "src" | "poster" | "background" => match local_name(value) {
                    Some(name) => self.data_url(&name).unwrap_or_else(|| {
                        let mut n = String::from("missing:");
                        escape(&mut n, &name);
                        n
                    }),
                    None => value.to_string(),
                },
                "srcset" => continue,
                "style" => self.css(value, "").replace('"', "'"),
                _ => value.replace('"', "&quot;"),
            };
            out.push_str(&format!(" {key}=\"{new}\""));
        }
        out.push('>');
    }

    /// Embeds `url(...)` and local `@import`s of a style sheet.
    fn css(&mut self, css: &str, file: &str) -> String {
        let dir = file.rsplit_once('/').map_or("", |f| f.0);
        let mut out = String::with_capacity(css.len());
        let mut rest = css;
        while let Some(at) = rest.find("url(") {
            out.push_str(&rest[..at]);
            let tail = &rest[at + 4..];
            let Some(end) = tail.find(')') else {
                rest = &rest[at..];
                break;
            };
            let url = tail[..end].trim().trim_matches(['"', '\'']);
            let found = local_name(url).and_then(|n| {
                let near = join(dir, &n);
                self.data_url(&near).or_else(|| if near != n { self.data_url(&n) } else { None })
            });
            match found {
                Some(data) => out.push_str(&format!("url({data})")),
                None => out.push_str(&rest[at..at + 4 + end + 1]),
            }
            rest = &tail[end + 1..];
        }
        out.push_str(rest);
        out
    }
}

fn join(dir: &str, name: &str) -> String {
    let mut parts: Vec<&str> = if name.starts_with('/') { vec![] } else { dir.split('/').filter(|p| !p.is_empty()).collect() };
    for p in name.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inline(html: &str) -> String {
        let files = |n: &str| match n.trim_start_matches('/') {
            "a.png" | "i/b c.png" => Some(b"PNG".to_vec()),
            "css/s.css" => Some(b"p{background:url(../a.png)} q{src:url('http://x/y')}".to_vec()),
            "j.js" => Some(b"let a='</script>'".to_vec()),
            _ => None,
        };
        Inliner { resolve: &files, left: EMBED_LIMIT }.html(html)
    }

    #[test]
    fn embeds_resources() {
        assert_eq!(inline("<img class=x src=a.png>"), "<img class=\"x\" src=\"data:image/png;base64,UE5H\">");
        assert_eq!(inline("<IMG SRC='/i/b%20c.png' />"), "<img SRC=\"data:image/png;base64,UE5H\">");
        assert_eq!(
            inline("<link rel=stylesheet href=\"css/s.css\">"),
            "<style>p{background:url(data:image/png;base64,UE5H)} q{src:url('http://x/y')}</style>"
        );
        assert_eq!(inline("<script src=\"j.js\"></script>x"), "<script>let a='<\\/script>'</script>x");
        assert_eq!(inline("<img src=\"no.png\">"), "<img src=\"missing:no.png\">");
    }

    #[test]
    fn leaves_the_rest_alone() {
        for s in [
            "a < b and <b>bold</b>", "<a href=\"entry://x#y\">x</a>", "<script>if (a<b) '<img src=q>'</script>",
            "<img src=\"data:image/png;base64,AA\">", "2 <", "<p title=\"a>b\">x</p>", "жизнь <i>ё</i>",
        ] {
            assert_eq!(inline(s), s);
        }
    }

    #[test]
    fn names() {
        assert_eq!(local_name("file://a%20b.jpg?x").as_deref(), Some("a b.jpg"));
        assert_eq!(local_name("sound://us/a.mp3").as_deref(), Some("us/a.mp3"));
        assert_eq!(local_name("https://x/y.css"), None);
        assert_eq!(local_name("//x/y.css"), None);
        assert_eq!(join("css/a", "../f.ttf"), "css/f.ttf");
    }
}
