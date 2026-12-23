use crate::{
    bad,
    fold::{base_forms, fold},
    formats::{self, resource_key, Article, Dictionary, Meta, Sink},
    index::{Entry, Index, IndexBuilder},
    io, render, Error, Result, Source,
};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, Mutex, RwLock},
};

/// The files the user gave us. Paths use `/` and are relative.
pub trait Vfs: Send + Sync {
    fn list(&self) -> Vec<(String, u64)>;
    fn open(&self, path: &str) -> Result<Source>;
}

/// Our own files: indexes and settings.
pub trait Store: Send + Sync {
    fn get(&self, name: &str) -> Option<Source>;
    fn put(&self, name: &str, data: &[u8]) -> Result<()>;
}

/// Lets formats find companions whatever the letter case of their names.
struct Files {
    vfs: Arc<dyn Vfs>,
    real: HashMap<String, (String, u64)>,
}
impl Vfs for Files {
    fn list(&self) -> Vec<(String, u64)> {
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
    enabled: bool,
    state: State,
    error: String,
}

struct Slot {
    info: Info,
    live: Option<Arc<Live>>,
}

struct Live {
    dict: Box<dyn Dictionary>,
    words: Index,
    resources: Option<Index>,
    /// Folders to look for loose files in, most specific first.
    dirs: Vec<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Settings {
    order: Vec<String>,
    off: HashSet<String>,
}

pub struct Engine {
    vfs: Arc<dyn Vfs>,
    store: Arc<dyn Store>,
    files: RwLock<Arc<Files>>,
    slots: RwLock<Vec<Slot>>,
    settings: Mutex<Settings>,
}

struct Builders {
    words: IndexBuilder,
    resources: IndexBuilder,
    has_resources: bool,
}
impl Sink for Builders {
    fn word(&mut self, word: &str, loc: (u64, u64)) {
        self.words.add(word, loc)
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
        Engine { vfs, store, files: RwLock::new(Arc::new(files)), slots: RwLock::default(), settings: Mutex::new(settings) }
    }

    /// One entry point for every host. Errors come back as text for the user.
    pub fn call(&self, method: &str, args: &Value) -> std::result::Result<Value, String> {
        let s = |k: &str| args[k].as_str().unwrap_or("");
        let r = match method {
            "refresh" => self.refresh(),
            "dicts" => Ok(self.dicts()),
            "index" => self.index(s("id")),
            "arrange" => self.arrange(args),
            "suggest" => self.suggest(s("query"), args["limit"].as_u64().unwrap_or(50) as usize),
            "lookup" => self.lookup(s("word")),
            "article" => self.article(s("id"), s("word"), serde_json::from_value(args["look"].clone()).unwrap_or_default()),
            "media" => self.media(s("id"), s("name")),
            _ => bad(format!("unknown method {method}")),
        };
        r.map_err(|e| e.to_string())
    }

    fn dicts(&self) -> Value {
        json!(self.slots.read().unwrap().iter().map(|s| &s.info).collect::<Vec<_>>())
    }

    /// Looks at the files again and opens every dictionary that has an index.
    fn refresh(&self) -> Result<Value> {
        let list = self.vfs.list();
        let mut paths: Vec<_> = list.iter().filter(|f| formats::is_main_file(&f.0)).cloned().collect();
        paths.sort();
        let real = list.into_iter().map(|f| (f.0.to_lowercase(), f)).collect();
        let files = Arc::new(Files { vfs: self.vfs.clone(), real });
        *self.files.write().unwrap() = files.clone();

        let mut old: HashMap<String, Slot> =
            self.slots.write().unwrap().drain(..).map(|s| (s.info.id.clone(), s)).collect();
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
        let Some(words) = self.store.get(&Self::cache_name(info, "words")).and_then(|s| Index::open(s).ok()) else {
            return Ok(None);
        };
        let resources = self.store.get(&Self::cache_name(info, "files")).and_then(|s| Index::open(s).ok());
        info.words = words.count;
        info.state = State::Ready;
        info.error.clear();
        let dir = info.path.rsplit_once('/').map_or(String::new(), |d| format!("{}/", d.0));
        let stem = info.path.strip_suffix(".dz").unwrap_or(&info.path);
        let dirs = vec![format!("{stem}.files/"), format!("{dir}res/"), dir];
        Ok(Some(Arc::new(Live { dict, words, resources, dirs })))
    }

    /// Builds the index of one dictionary. Long: up to a minute on a phone.
    fn index(&self, id: &str) -> Result<Value> {
        let Some(mut info) = self.slots.read().unwrap().iter().find(|s| s.info.id == id).map(|s| s.info.clone()) else {
            return bad("no such dictionary");
        };
        let files = self.files.read().unwrap().clone();
        let mut run = || -> Result<Option<Arc<Live>>> {
            let dict = formats::open(&*files, &info.path)?;
            let mut b = Builders { words: Default::default(), resources: Default::default(), has_resources: false };
            dict.scan(&mut b)?;
            if b.has_resources {
                self.store.put(&Self::cache_name(&info, "files"), &b.resources.build())?;
            }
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
            *slot = Slot { info: info.clone(), live };
        }
        Ok(json!(info))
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
        }
    }

    fn active(&self) -> Vec<(Info, Arc<Live>)> {
        let slots = self.slots.read().unwrap();
        slots.iter().filter(|s| s.info.enabled).filter_map(|s| Some((s.info.clone(), s.live.clone()?))).collect()
    }

    fn suggest(&self, query: &str, limit: usize) -> Result<Value> {
        let key = fold(query);
        let dicts = self.active();
        let mut similar = false;
        let mut words = collect(&dicts, &key, limit)?;
        if words.is_empty() && !key.is_empty() {
            similar = true;
            for form in base_forms(query) {
                for d in &dicts {
                    for e in d.1.words.exact(&form)? {
                        *words.entry((e.fold, e.word)).or_default() += 1;
                    }
                }
            }
            // Drop letters from the end until something matches.
            let mut short = key.as_str();
            while words.is_empty() && short.chars().count() > 2 {
                short = &short[..short.char_indices().next_back().unwrap().0];
                words = collect(&dicts, short, limit.min(20))?;
            }
        }
        let list: Vec<_> =
            words.into_iter().take(limit).map(|((_, word), n)| json!({ "word": word, "dicts": n })).collect();
        Ok(json!({ "words": list, "similar": similar }))
    }

    /// Which dictionaries have the word. Falls back to its base form.
    fn lookup(&self, word: &str) -> Result<Value> {
        let dicts = self.active();
        let mut forms = vec![fold(word)];
        forms.extend(base_forms(word));
        for (i, form) in forms.iter().enumerate() {
            let mut found = Vec::new();
            for (info, live) in &dicts {
                if !live.words.exact(form)?.is_empty() {
                    found.push(json!({ "id": info.id, "name": info.meta.name, "format": info.meta.format }));
                }
            }
            if !found.is_empty() {
                let word = if i == 0 { word } else { form };
                return Ok(json!({ "word": word, "dicts": found }));
            }
        }
        Ok(json!({ "word": word, "dicts": [] }))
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
        match live.resource(&files, &name) {
            Some(data) => Ok(json!({
                "mime": render::mime(&name),
                "data": base64::engine::general_purpose::STANDARD.encode(data),
            })),
            None => bad(format!("{name} is not in the dictionary")),
        }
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
        fn list(&self) -> Vec<(String, u64)> {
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
