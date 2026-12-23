use crate::{
    bad,
    fold::{base_forms, fold},
    formats::{self, resource_key, Article, Dictionary, Meta, Sink},
    index::{Entry, Index, IndexBuilder},
    io, lang,
    morph::Morph,
    render, sound, Error, Result, Source,
};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, Mutex, OnceLock, RwLock},
};

/// The files the user gave us. Paths use `/` and are relative.
pub trait Vfs: Send + Sync {
    /// With `quick` a remembered list will do, when looking again takes long.
    fn list(&self, quick: bool) -> Vec<(String, u64)>;
    fn open(&self, path: &str) -> Result<Source>;
}

/// Our own files: indexes and settings.
pub trait Store: Send + Sync {
    fn get(&self, name: &str) -> Option<Source>;
    fn put(&self, name: &str, data: &[u8]) -> Result<()>;
    fn remove(&self, name: &str);
}

/// Lets formats find companions whatever the letter case of their names.
struct Files {
    vfs: Arc<dyn Vfs>,
    real: HashMap<String, (String, u64)>,
}
impl Vfs for Files {
    fn list(&self, _: bool) -> Vec<(String, u64)> {
        self.real.values().cloned().collect()
    }
    fn open(&self, path: &str) -> Result<Source> {
        match self.real.get(&path.to_lowercase()) {
            Some(f) => self.vfs.open(&f.0),
            None => Err(Error::Io(std::io::ErrorKind::NotFound.into())),
        }
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum State {
    /// Needs indexing.
    New,
    Ready,
    Error,
}

#[derive(Serialize, Clone)]
struct Info {
    id: String,
    path: String,
    size: u64,
    #[serde(flatten)]
    meta: Meta,
    words: u32,
    /// What the dictionary itself says, when the user chose other languages.
    own: Option<(String, String)>,
    enabled: bool,
    state: State,
    error: String,
}

#[derive(Clone)]
struct Slot {
    info: Info,
    live: Option<Arc<Live>>,
}

struct Live {
    dict: Box<dyn Dictionary>,
    words: Index,
    /// Phrases by their second, third and further words.
    inner: Option<Index>,
    resources: Option<Index>,
    /// Folders to look for loose files in, most specific first.
    dirs: Vec<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Settings {
    order: Vec<String>,
    off: HashSet<String>,
    /// Languages chosen by the user instead of the ones found.
    #[serde(default)]
    langs: HashMap<String, (String, String)>,
}

/// Hunspell dictionaries among the user's files, opened when first needed.
#[derive(Default)]
struct Morphs(Vec<(String, OnceLock<Option<Morph>>)>);

pub struct Engine {
    vfs: Arc<dyn Vfs>,
    store: Arc<dyn Store>,
    files: RwLock<Arc<Files>>,
    slots: RwLock<Vec<Slot>>,
    settings: Mutex<Settings>,
    morphs: RwLock<Arc<Morphs>>,
    /// Several windows may want the same index.
    indexing: Mutex<()>,
}

/// Words inside a phrase that can lead to it.
const DEEPEST: usize = 9;

struct Builders {
    words: IndexBuilder,
    inner: IndexBuilder,
    resources: IndexBuilder,
    has_resources: bool,
}
impl Sink for Builders {
    fn word(&mut self, word: &str, loc: (u64, u64)) {
        let key = fold(word);
        self.words.add_as(&key, word, loc);
        let mut rest = key.as_str();
        for n in 1..=DEEPEST as u64 {
            let Some((_, tail)) = rest.split_once(' ') else { break };
            self.inner.add_as(tail, word, (n, 0));
            rest = tail;
        }
    }
    fn resource(&mut self, path: &str, loc: (u64, u64)) {
        self.has_resources = true;
        self.resources.add_as(path, path, loc)
    }
}

/// FNV-1a. Ids must stay the same between runs and platforms.
fn hash(s: &str) -> String {
    let h = s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}

impl Engine {
    pub fn new(vfs: Arc<dyn Vfs>, store: Arc<dyn Store>) -> Self {
        let settings = store
            .get("settings.json")
            .and_then(|s| io::read_all(&*s).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let files = Files { vfs: vfs.clone(), real: HashMap::new() };
        Engine { vfs, store, files: RwLock::new(Arc::new(files)), slots: RwLock::default(), settings: Mutex::new(settings), morphs: RwLock::default(), indexing: Mutex::default() }
    }

    /// One entry point for every host. Errors come back as text for the user.
    pub fn call(&self, method: &str, args: &Value) -> std::result::Result<Value, String> {
        let s = |k: &str| args[k].as_str().unwrap_or("");
        let r = match method {
            "refresh" => self.refresh(args["quick"].as_bool().unwrap_or(false)),
            "dicts" => Ok(self.dicts()),
            "index" => self.index(s("id"), args["again"].as_bool().unwrap_or(false)),
            "arrange" => self.arrange(args),
            "codes" => Ok(json!(lang::codes().collect::<Vec<_>>())),
            "morphology" => Ok(json!(self.morphs.read().unwrap().0.iter().map(|m| &m.0).collect::<Vec<_>>())),
            // Loads what the first search would otherwise wait for.
            "warm" => {
                self.stems("");
                Ok(Value::Null)
            }
            "forget" => {
                let slots = self.slots.read().unwrap();
                if let Some(slot) = slots.iter().find(|x| x.info.id == s("id")) {
                    ["words", "inner", "files"].iter().for_each(|k| self.store.remove(&Self::cache_name(&slot.info, k)));
                }
                Ok(Value::Null)
            }
            "files" => self.belongings(s("id")),
            "languages" => self.languages(s("id"), args),
            "suggest" => self.suggest(
                s("query"),
                args["limit"].as_u64().unwrap_or(50) as usize,
                args["deep"].as_u64().unwrap_or(1),
                &Pair::of(args),
            ),
            "lookup" => self.lookup(s("word"), &Pair::of(args)),
            "article" => self.article(s("id"), s("word"), serde_json::from_value(args["look"].clone()).unwrap_or_default()),
            "media" => self.media(s("id"), s("name")),
            "icon" => self.icon(s("id")),
            _ => bad(format!("unknown method {method}")),
        };
        r.map_err(|e| e.to_string())
    }

    fn dicts(&self) -> Value {
        json!(self.slots.read().unwrap().iter().map(|s| &s.info).collect::<Vec<_>>())
    }

    /// Looks at the files again and opens every dictionary that has an index.
    fn refresh(&self, quick: bool) -> Result<Value> {
        let list = self.vfs.list(quick);
        let mut paths: Vec<_> = list.iter().filter(|f| formats::is_main_file(&f.0)).cloned().collect();
        paths.sort();
        let names: HashSet<String> = list.iter().map(|f| f.0.to_lowercase()).collect();
        // Many programs have files called `.index`.
        paths.retain(|f| match f.0.to_lowercase().strip_suffix(".index") {
            Some(base) => [".dict", ".dict.dz"].iter().any(|e| names.contains(&format!("{base}{e}"))),
            None => true,
        });
        let mut affs: Vec<_> = list.iter().filter(|f| f.0.to_lowercase().ends_with(".aff")).map(|f| (f.0.clone(), OnceLock::new())).collect();
        affs.sort_by(|a, b| a.0.cmp(&b.0));
        *self.morphs.write().unwrap() = Arc::new(Morphs(affs));
        let real = list.into_iter().map(|f| (f.0.to_lowercase(), f)).collect();
        let files = Arc::new(Files { vfs: self.vfs.clone(), real });
        *self.files.write().unwrap() = files.clone();

        let mut old: HashMap<String, Slot> =
            // Copies: other windows go on searching meanwhile.
            self.slots.read().unwrap().iter().map(|s| (s.info.id.clone(), s.clone())).collect();
        let mut slots: Vec<Slot> = Vec::new();
        for (path, size) in paths {
            let id = hash(&path);
            if let Some(slot) = old.remove(&id).filter(|s| s.info.size == size && s.live.is_some()) {
                slots.push(slot);
                continue;
            }
            let mut info = Info {
                id,
                size,
                meta: Meta::default(),
                words: 0,
                own: None,
                enabled: true,
                state: State::New,
                error: String::new(),
                path,
            };
            let live = match self.open_indexed(&files, &mut info) {
                Ok(live) => live,
                Err(e) => {
                    info.state = State::Error;
                    info.error = e.to_string();
                    None
                }
            };
            slots.push(Slot { info, live });
        }
        *self.slots.write().unwrap() = slots;
        self.apply_settings();
        Ok(self.dicts())
    }

    fn cache_name(info: &Info, kind: &str) -> String {
        format!("{}-{:x}.{kind}", info.id, info.size)
    }

    fn open_indexed(&self, files: &Files, info: &mut Info) -> Result<Option<Arc<Live>>> {
        let dict = match formats::open(files, &info.path) {
            Ok(d) => d,
            Err(e) => {
                info.meta.name = info.path.rsplit('/').next().unwrap_or("").to_string();
                return Err(e);
            }
        };
        info.meta = dict.meta().clone();
        let code = |s: &str| lang::code(s).to_string();
        (info.meta.from, info.meta.to) = (code(&info.meta.from), code(&info.meta.to));
        if info.meta.from.is_empty() || info.meta.to.is_empty() {
            let file = info.path.rsplit('/').next().unwrap_or("");
            if let Some((from, to)) = lang::guess(&info.meta.name).or_else(|| lang::guess(file.split('.').next().unwrap_or(file))) {
                (info.meta.from, info.meta.to) = (from.into(), to.into());
            }
        }
        let Some(words) = self.store.get(&Self::cache_name(info, "words")).and_then(|s| Index::open(s).ok()) else {
            return Ok(None);
        };
        let more = |kind| self.store.get(&Self::cache_name(info, kind)).and_then(|s| Index::open(s).ok());
        let (inner, resources) = (more("inner"), more("files"));
        info.words = words.count;
        info.state = State::Ready;
        info.error.clear();
        let dir = info.path.rsplit_once('/').map_or(String::new(), |d| format!("{}/", d.0));
        let stem = info.path.strip_suffix(".dz").unwrap_or(&info.path);
        let dirs = vec![format!("{stem}.files/"), format!("{dir}res/"), dir];
        Ok(Some(Arc::new(Live { dict, words, inner, resources, dirs })))
    }

    /// Builds the index of one dictionary. Long: up to a minute on a phone.
    fn index(&self, id: &str, again: bool) -> Result<Value> {
        let _one = self.indexing.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut info) = self.slots.read().unwrap().iter().find(|s| s.info.id == id).map(|s| s.info.clone()) else {
            return bad("no such dictionary");
        };
        if info.state == State::Ready && !again {
            return Ok(json!(info));
        }
        let files = self.files.read().unwrap().clone();
        let mut run = || -> Result<Option<Arc<Live>>> {
            let dict = formats::open(&*files, &info.path)?;
            let mut b = Builders { words: Default::default(), inner: Default::default(), resources: Default::default(), has_resources: false };
            dict.scan(&mut b)?;
            if b.has_resources {
                self.store.put(&Self::cache_name(&info, "files"), &b.resources.build())?;
            }
            self.store.put(&Self::cache_name(&info, "inner"), &b.inner.build())?;
            // Written last: its presence means the index is complete.
            self.store.put(&Self::cache_name(&info, "words"), &b.words.build())?;
            self.open_indexed(&files, &mut info)
        };
        let live = match run() {
            Ok(Some(l)) => Some(l),
            other => {
                info.state = State::Error;
                info.error = other.err().map_or("the index was not saved".into(), |e| e.to_string());
                None
            }
        };
        let mut slots = self.slots.write().unwrap();
        if let Some(slot) = slots.iter_mut().find(|s| s.info.id == id) {
            info.enabled = slot.info.enabled;
            if let Some(chosen) = self.settings.lock().unwrap().langs.get(id) {
                info.own = Some((info.meta.from.clone(), info.meta.to.clone()));
                (info.meta.from, info.meta.to) = chosen.clone();
            }
            *slot = Slot { info: info.clone(), live };
        }
        Ok(json!(info))
    }

    /// Every file of a dictionary, the main one first.
    fn belongings(&self, id: &str) -> Result<Value> {
        let slots = self.slots.read().unwrap();
        let Some(slot) = slots.iter().find(|s| s.info.id == id) else { return bad("no such dictionary") };
        let main = &slot.info.path;
        let stem = formats::stem(main).to_lowercase();
        let mut out = vec![main.clone()];
        let mut rest: Vec<_> = self.files.read().unwrap().real.values().map(|f| f.0.clone()).collect();
        rest.retain(|p| p != main && p.to_lowercase().strip_prefix(&stem).is_some_and(|tail| formats::is_companion(main, tail)));
        rest.sort();
        out.extend(rest);
        Ok(json!(out))
    }

    /// Sets languages of a dictionary; without them goes back to its own.
    fn languages(&self, id: &str, args: &Value) -> Result<Value> {
        {
            let mut s = self.settings.lock().unwrap();
            match (args["from"].as_str(), args["to"].as_str()) {
                (Some(from), Some(to)) => s.langs.insert(id.into(), (from.into(), to.into())),
                _ => s.langs.remove(id),
            };
            self.store.put("settings.json", &serde_json::to_vec(&*s).unwrap())?;
        }
        self.apply_settings();
        Ok(self.dicts())
    }

    fn arrange(&self, args: &Value) -> Result<Value> {
        {
            let mut s = self.settings.lock().unwrap();
            s.order = serde_json::from_value(args["order"].clone()).or_else(|_| bad("order"))?;
            s.off = serde_json::from_value(args["off"].clone()).or_else(|_| bad("off"))?;
            self.store.put("settings.json", &serde_json::to_vec(&*s).unwrap())?;
        }
        self.apply_settings();
        Ok(self.dicts())
    }

    fn apply_settings(&self) {
        let s = self.settings.lock().unwrap();
        let place: HashMap<&str, usize> = s.order.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
        let mut slots = self.slots.write().unwrap();
        slots.sort_by_key(|x| place.get(x.info.id.as_str()).copied().unwrap_or(usize::MAX));
        for x in slots.iter_mut() {
            x.info.enabled = !s.off.contains(&x.info.id);
            if let Some((from, to)) = x.info.own.take() {
                (x.info.meta.from, x.info.meta.to) = (from, to);
            }
            if let Some(chosen) = s.langs.get(&x.info.id) {
                x.info.own = Some((x.info.meta.from.clone(), x.info.meta.to.clone()));
                (x.info.meta.from, x.info.meta.to) = chosen.clone();
            }
        }
    }

    fn active(&self) -> Vec<(Info, Arc<Live>)> {
        let slots = self.slots.read().unwrap();
        slots.iter().filter(|s| s.info.enabled).filter_map(|s| Some((s.info.clone(), s.live.clone()?))).collect()
    }

    /// Dictionaries for a pair of languages, and the pair that was used: it is
    /// turned around when the word is written in the other language's letters.
    fn matching(&self, word: &str, pair: &Pair) -> (Vec<(Info, Arc<Live>)>, Pair) {
        let mut p = pair.clone();
        let fits = |l: &str| l.is_empty() || lang::fits(word, l);
        if p.swap && !fits(&p.from) && !p.to.is_empty() && fits(&p.to) {
            std::mem::swap(&mut p.from, &mut p.to);
        }
        let mut dicts = self.active();
        dicts.retain(|(i, _)| (p.from.is_empty() || i.meta.from == p.from) && (p.to.is_empty() || i.meta.to == p.to));
        (dicts, p)
    }

    fn stems(&self, word: &str) -> Vec<String> {
        let morphs = self.morphs.read().unwrap().clone();
        let files = self.files.read().unwrap().clone();
        let mut out: Vec<String> = Vec::new();
        for (path, cell) in &morphs.0 {
            let Some(m) = cell.get_or_init(|| Morph::open(&*files, path).ok()) else { continue };
            for s in m.stems(word).iter().map(|s| fold(s)) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        out
    }

    fn suggest(&self, query: &str, limit: usize, deep: u64, pair: &Pair) -> Result<Value> {
        let key = fold(query);
        let (dicts, pair) = self.matching(query, pair);
        let words = collect(&dicts, &key, limit)?;
        let mut inner = if deep > 0 { collect_inner(&dicts, &key, limit, deep)? } else { vec![] };
        inner.retain(|w| !words.contains_key(&(fold(&w.0), w.0.clone())));
        let mut similar = false;
        let mut list = Vec::new();
        if words.is_empty() && inner.is_empty() && !key.is_empty() {
            similar = true;
            list = self.similar(query, &key, &dicts, limit.min(20))?;
        }
        let row = |word: &str, n: usize, inner: bool| json!({ "word": word, "dicts": n, "inner": inner });
        // Phrases always get some room, however many words begin with the query.
        let room = limit - inner.len().min(limit / 4);
        words.iter().take(room).for_each(|((_, w), n)| list.push(row(w, *n, false)));
        let left = limit.saturating_sub(list.len());
        inner.iter().take(left).for_each(|(w, n)| list.push(row(w, *n, true)));
        Ok(json!({ "words": list, "similar": similar, "from": pair.from, "to": pair.to }))
    }

    /// Guesses for a word that is not in any dictionary, best first.
    fn similar(&self, query: &str, key: &str, dicts: &[(Info, Arc<Live>)], limit: usize) -> Result<Vec<Value>> {
        let exact = |forms: Vec<String>| -> Result<Vec<(String, usize)>> {
            let mut out: Vec<(String, usize)> = Vec::new();
            for form in forms {
                let mut found: BTreeMap<String, usize> = BTreeMap::new();
                for d in dicts {
                    let words: HashSet<String> = d.1.words.exact(&form)?.into_iter().map(|e| e.word).collect();
                    words.into_iter().for_each(|w| *found.entry(w).or_default() += 1);
                }
                out.extend(found);
            }
            Ok(out)
        };
        let mut forms = self.stems(query);
        forms.extend(base_forms(query));
        let mut words = exact(forms)?;
        // A typing mistake.
        let mut typos = exact(edits(key))?;
        typos.sort_by_key(|w| std::cmp::Reverse(w.1));
        words.extend(typos);
        if words.is_empty() && key.chars().count() >= 5 {
            words = two_mistakes(dicts, key)?;
        }
        // Drop letters from the end until something matches.
        let mut short = key;
        while words.is_empty() && short.chars().count() > 2 {
            short = &short[..short.char_indices().next_back().unwrap().0];
            words = collect(dicts, short, limit)?.into_iter().map(|((_, w), n)| (w, n)).collect();
        }
        let mut seen = HashSet::new();
        words.retain(|w| seen.insert(w.0.clone()));
        Ok(words.into_iter().take(limit).map(|(w, n)| json!({ "word": w, "dicts": n, "inner": false })).collect())
    }

    /// Which dictionaries have the word, or its base form.
    fn lookup(&self, word: &str, pair: &Pair) -> Result<Value> {
        let (dicts, pair) = self.matching(word, pair);
        let stems = self.stems(word);
        let mut forms = vec![fold(word)];
        forms.extend(stems);
        let mut found = Vec::new();
        for guesses in [false, true] {
            if guesses {
                // Rules of thumb may be wrong ("news" is not "new"), so they are the last resort.
                forms = base_forms(word);
            }
            for (info, live) in &dicts {
                for (i, form) in forms.iter().enumerate() {
                    let Some(entry) = live.words.exact(form)?.into_iter().next() else { continue };
                    let word = if i == 0 && !guesses { word } else { &entry.word };
                    found.push(json!({ "id": info.id, "name": info.meta.name, "format": info.meta.format, "word": word }));
                    break;
                }
            }
            if !found.is_empty() {
                break;
            }
        }
        // The word itself when any dictionary has it.
        let shown = if found.iter().any(|f| f["word"] == word) { word } else { found.first().and_then(|f| f["word"].as_str()).unwrap_or(word) };
        Ok(json!({ "word": shown, "dicts": found, "from": pair.from, "to": pair.to }))
    }

    fn live(&self, id: &str) -> Result<(Info, Arc<Live>)> {
        let slots = self.slots.read().unwrap();
        match slots.iter().find(|s| s.info.id == id).and_then(|s| Some((s.info.clone(), s.live.clone()?))) {
            Some(x) => Ok(x),
            None => bad("the dictionary is not ready"),
        }
    }

    /// A complete page with all articles of one dictionary for a word.
    fn article(&self, id: &str, word: &str, look: render::Look) -> Result<Value> {
        let (info, live) = self.live(id)?;
        let mut articles = Vec::new();
        let mut seen = HashSet::new();
        live.collect(word, false, &mut seen, &mut articles, 0)?;
        let files = self.files.read().unwrap().clone();
        let html = render::page(&info.meta.format, &articles, &look, &|name| live.resource(&files, name));
        Ok(json!({ "html": html, "count": articles.len() }))
    }

    fn media(&self, id: &str, name: &str) -> Result<Value> {
        let (_, live) = self.live(id)?;
        let name = render::local_name(name).unwrap_or_default();
        let files = self.files.read().unwrap().clone();
        // Lingvo keeps recordings for all of its dictionaries in separate archives.
        let data = live.resource(&files, &name).or_else(|| {
            let sounds = self.active().into_iter().filter(|(i, l)| i.meta.format == "LSA" && !Arc::ptr_eq(l, &live));
            sounds.into_iter().find_map(|(_, l)| l.resource(&files, &name))
        });
        let Some(data) = data else { return bad(format!("{name} is not in the dictionary")) };
        let (mime, data) = match sound::speex_to_wav(&data) {
            Some(wav) => ("audio/wav", wav),
            // An archive cuts its recordings out as .wav, whatever their names say.
            None if data.starts_with(b"RIFF") => ("audio/wav", data),
            None => (render::mime(&name), data),
        };
        Ok(packed(mime, &data))
    }

    /// The picture of a dictionary: from a file next to it or from inside.
    fn icon(&self, id: &str) -> Result<Value> {
        let (info, live) = self.live(id)?;
        let files = self.files.read().unwrap().clone();
        let stem = formats::stem(&info.path);
        let near = formats::ICONS.iter().find_map(|e| io::read_all(&*files.open(&format!("{stem}{e}")).ok()?).ok());
        let Some(data) = near.or_else(|| live.dict.icon()) else { return Ok(Value::Null) };
        let mime = match &data[..] {
            [0x89, b'P', b'N', b'G', ..] => "image/png",
            [b'B', b'M', ..] => "image/bmp",
            [0, 0, 1, 0, ..] => "image/x-icon",
            [0xff, 0xd8, ..] => "image/jpeg",
            [b'G', b'I', b'F', b'8', ..] => "image/gif",
            _ => return Ok(Value::Null),
        };
        Ok(packed(mime, &data))
    }
}

fn packed(mime: &str, data: &[u8]) -> Value {
    json!({ "mime": mime, "data": base64::engine::general_purpose::STANDARD.encode(data) })
}

/// Languages to search in; empty means any.
#[derive(Clone)]
struct Pair {
    from: String,
    to: String,
    swap: bool,
}
impl Pair {
    fn of(args: &Value) -> Self {
        let s = |k: &str| args[k].as_str().unwrap_or("").to_string();
        Pair { from: s("from"), to: s("to"), swap: args["swap"].as_bool().unwrap_or(false) }
    }
}

type Found = BTreeMap<(String, String), usize>;

/// Words starting with `key` and how many dictionaries have them. The map is
/// ordered by folded word, so exact matches come first.
fn collect(dicts: &[(Info, Arc<Live>)], key: &str, limit: usize) -> Result<Found> {
    let mut out = Found::new();
    if key.is_empty() {
        return Ok(out);
    }
    for (_, live) in dicts {
        let mut mine: HashSet<(String, String)> = HashSet::new();
        live.words.prefix(key, |e| {
            mine.insert((e.fold, e.word));
            mine.len() < limit
        })?;
        for w in mine {
            *out.entry(w).or_default() += 1;
        }
    }
    Ok(out)
}

/// Phrases with a word starting with `key` that has at most `deep` words before it.
fn collect_inner(dicts: &[(Info, Arc<Live>)], key: &str, limit: usize, deep: u64) -> Result<Vec<(String, usize)>> {
    if key.chars().count() < 2 {
        return Ok(vec![]);
    }
    // By word: how well it fits (whole words first, then closer to the start), dictionaries.
    let mut out: BTreeMap<String, ((bool, u64), usize)> = BTreeMap::new();
    for (_, live) in dicts {
        let Some(inner) = &live.inner else { continue };
        let mut mine: BTreeMap<String, (bool, u64)> = BTreeMap::new();
        let mut looked = 0;
        inner.prefix(key, |e| {
            if e.loc.0 <= deep {
                let part = e.fold[key.len()..].chars().next().is_some_and(|c| c != ' ');
                let rank = (part, e.loc.0);
                mine.entry(e.word).and_modify(|r| *r = rank.min(*r)).or_insert(rank);
            }
            looked += 1;
            mine.len() < limit && looked < 5000
        })?;
        for (w, rank) in mine {
            let x = out.entry(w).or_insert((rank, 0));
            *x = (x.0.min(rank), x.1 + 1);
        }
    }
    let mut list: Vec<_> = out.into_iter().collect();
    list.sort_by_key(|w| w.1 .0);
    Ok(list.into_iter().map(|(w, (_, n))| (w, n)).collect())
}

/// Everything one typing mistake away: a letter lost, added, replaced or two
/// neighbours swapped.
fn edits(key: &str) -> Vec<String> {
    let w: Vec<char> = key.chars().collect();
    if w.len() < 3 || w.len() > 24 {
        return vec![];
    }
    let letters: Vec<char> = match lang::script_of(key) {
        Some(lang::Script::Latin) => ('a'..='z').collect(),
        Some(lang::Script::Cyrillic) => ('а'..='я').chain("іґєў".chars()).filter(|c| *c != 'й').collect(),
        Some(lang::Script::Greek) => ('α'..='ω').collect(),
        _ => vec![],
    };
    let mut out = Vec::new();
    let mut put = |parts: &[&[char]]| out.push(parts.concat().into_iter().collect::<String>().trim().to_string());
    for i in 0..=w.len() {
        let (a, b) = w.split_at(i);
        if let [x, rest @ ..] = b {
            put(&[a, rest]);
            if let [y, rest @ ..] = rest {
                if x != y {
                    put(&[a, &[*y, *x], rest]);
                }
            }
        }
        for &c in &letters {
            if let [x, rest @ ..] = b {
                if *x != c {
                    put(&[a, &[c], rest]);
                }
            }
            put(&[a, &[c], b]);
        }
    }
    let mut seen = HashSet::new();
    out.retain(|s| seen.insert(s.clone()));
    out
}

/// Words two mistakes away that begin the same way.
fn two_mistakes(dicts: &[(Info, Arc<Live>)], key: &str) -> Result<Vec<(String, usize)>> {
    let want: Vec<char> = key.chars().collect();
    let start = want[0].to_string();
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for (_, live) in dicts {
        let mut mine = HashSet::new();
        live.words.prefix(&start, |e| {
            if e.fold.chars().count().abs_diff(want.len()) <= 2 && distance(&want, &e.fold) <= 2 {
                mine.insert(e.word);
            }
            true
        })?;
        mine.into_iter().for_each(|w| *found.entry(w).or_default() += 1);
    }
    let mut out: Vec<_> = found.into_iter().collect();
    out.sort_by_key(|w| std::cmp::Reverse(w.1));
    Ok(out)
}

fn distance(a: &[char], b: &str) -> usize {
    let mut row: Vec<usize> = (0..=a.len()).collect();
    for (j, c) in b.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = j + 1;
        for i in 0..a.len() {
            let next = (diagonal + (a[i] != c) as usize).min(row[i] + 1).min(row[i + 1] + 1);
            diagonal = std::mem::replace(&mut row[i + 1], next);
        }
    }
    row[a.len()]
}

impl Live {
    fn collect(
        &self,
        word: &str,
        redirected: bool,
        seen: &mut HashSet<(u64, u64)>,
        out: &mut Vec<String>,
        depth: u32,
    ) -> Result<()> {
        let mut entries: Vec<Entry> = self.words.exact(&fold(word))?;
        // "Polish" before "polish" when that is what was asked for.
        entries.sort_by_key(|e| e.word != word);
        if redirected && entries.first().is_some_and(|e| e.word == word) {
            entries.retain(|e| e.word == word);
        }
        for e in entries {
            if !seen.insert(e.loc) {
                continue;
            }
            match self.dict.article(&e.word, e.loc)? {
                Article::Html(h) => out.push(h),
                Article::Redirect(target) if depth < 8 => self.collect(&target, true, seen, out, depth + 1)?,
                Article::Redirect(_) => {}
            }
        }
        Ok(())
    }

    fn resource(&self, files: &Files, name: &str) -> Option<Vec<u8>> {
        let key = resource_key(name);
        if key.is_empty() {
            return None;
        }
        // Loose files win, so that users can override styles.
        for dir in &self.dirs {
            if let Ok(f) = files.open(&format!("{dir}{key}")) {
                return io::read_all(&*f).ok();
            }
        }
        if let Ok(Some(data)) = self.dict.resource(name) {
            return Some(data);
        }
        let e = self.resources.as_ref()?.exact(&key).ok()?.into_iter().next()?;
        self.dict.resource_at(e.loc).ok()
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use std::path::PathBuf;

    pub struct DirVfs(pub PathBuf);
    impl DirVfs {
        pub fn fixtures() -> Self {
            DirVfs(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
        }
    }
    impl Vfs for DirVfs {
        fn list(&self, _: bool) -> Vec<(String, u64)> {
            vec![]
        }
        fn open(&self, path: &str) -> Result<Source> {
            Ok(Arc::new(std::fs::File::open(self.0.join(path))?))
        }
    }

    #[derive(Default)]
    pub struct Words(pub Vec<(String, (u64, u64))>);
    impl Sink for Words {
        fn word(&mut self, word: &str, loc: (u64, u64)) {
            self.0.push((word.into(), loc))
        }
        fn resource(&mut self, _: &str, _: (u64, u64)) {}
    }
}
