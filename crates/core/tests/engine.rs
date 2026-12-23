//! Whole path from files to a page, the way the app uses it.

use dict_core::{Engine, Error, Result, Source, Store, Vfs};
use serde_json::{json, Value};
use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex}};

struct Fixtures;
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}
impl Vfs for Fixtures {
    fn list(&self) -> Vec<(String, u64)> {
        let mut out = vec![];
        for dir in ["lsd", "mdx"] {
            for e in std::fs::read_dir(root().join(dir)).unwrap().flatten() {
                out.push((format!("{dir}/{}", e.file_name().to_string_lossy()), e.metadata().unwrap().len()));
            }
        }
        out
    }
    fn open(&self, path: &str) -> Result<Source> {
        Ok(Arc::new(std::fs::File::open(root().join(path)).map_err(Error::Io)?))
    }
}
#[derive(Default)]
struct Mem(Mutex<HashMap<String, Vec<u8>>>);
impl Store for Mem {
    fn get(&self, name: &str) -> Option<Source> {
        Some(Arc::new(self.0.lock().unwrap().get(name)?.clone()))
    }
    fn put(&self, name: &str, data: &[u8]) -> Result<()> {
        self.0.lock().unwrap().insert(name.into(), data.into());
        Ok(())
    }
}

fn engine(store: Arc<Mem>) -> (Engine, HashMap<String, String>) {
    let e = Engine::new(Arc::new(Fixtures), store);
    let mut ids = HashMap::new();
    for d in e.call("refresh", &Value::Null).unwrap().as_array().unwrap() {
        if d["state"] == "new" {
            let r = e.call("index", &json!({ "id": d["id"] })).unwrap();
            assert_eq!(r["state"], "ready", "{r}");
        }
        ids.insert(d["path"].as_str().unwrap().to_string(), d["id"].as_str().unwrap().to_string());
    }
    (e, ids)
}
fn html(e: &Engine, id: &str, word: &str) -> String {
    let page = e.call("article", &json!({ "id": id, "word": word })).unwrap();
    page["html"].as_str().unwrap().split_once("<body>").unwrap().1.to_string()
}

#[test]
fn every_mdict_flavour_reads_the_same() {
    let (e, ids) = engine(Default::default());
    for name in ["plain", "encrypted", "utf16", "old_lzo"] {
        let id = &ids[&format!("mdx/{name}.mdx")];
        for i in [0, 1, 1499, 2998, 2999] {
            let h = html(&e, id, &format!("WORD{i:04}"));
            assert!(h.contains(&format!("<b>article {i}</b> {}<", "text ".repeat(i % 50))), "{name} {i}: {h}");
        }
        assert!(html(&e, id, "кот").contains(">cat<"), "{name}");
        assert!(!html(&e, id, "loop").contains("LINK"), "{name}");
        if name != "utf16" {
            // Both spellings lead to one article with embedded files.
            let h = html(&e, id, "naive");
            assert_eq!(h.matches("<article").count(), 1, "{h}");
            assert_eq!(h.matches("data:image/png;base64,iVBORyBmYWtl").count(), 2, "{name}: {h}");
            let m = e.call("media", &json!({ "id": id, "name": "sound://uk/c.mp3" })).unwrap();
            assert_eq!((m["mime"].as_str(), m["data"].as_str()), (Some("audio/mpeg"), Some("SUQzIGZha2U=")));
        }
    }
}

#[test]
fn search_order_and_settings() {
    let store = Arc::new(Mem::default());
    let (e, ids) = engine(store.clone());
    let s = e.call("suggest", &json!({ "query": "word00", "limit": 5 })).unwrap();
    assert_eq!(s["words"][0], json!({ "word": "word0000", "dicts": 4 }));
    assert_eq!(s["words"].as_array().unwrap().len(), 5);

    // Inflected and unknown words.
    assert_eq!(e.call("lookup", &json!({ "word": "colours" })).unwrap()["word"], "colour");
    let s = e.call("suggest", &json!({ "query": "colourz" })).unwrap();
    assert_eq!((s["similar"].as_bool(), s["words"][0]["word"].as_str()), (Some(true), Some("colour")));
    assert!(e.call("lookup", &json!({ "word": "zzz" })).unwrap()["dicts"].as_array().unwrap().is_empty());

    // The arrangement survives a restart, and nothing is indexed again.
    let (last, off) = (&ids["mdx/utf16.mdx"], &ids["mdx/plain.mdx"]);
    e.call("arrange", &json!({ "order": [last], "off": [off] })).unwrap();
    let e = Engine::new(Arc::new(Fixtures), store);
    let all = e.call("refresh", &Value::Null).unwrap();
    assert!(all.as_array().unwrap().iter().all(|d| d["state"] == "ready"));
    let found = e.call("lookup", &json!({ "word": "word0001" })).unwrap();
    let found: Vec<_> = found["dicts"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap()).collect();
    assert_eq!(found.len(), 3);
    assert_eq!(found[0], last);
    assert!(!found.contains(&off.as_str()));
}

#[test]
fn a_lingvo_dictionary_from_file_to_page() {
    let (e, ids) = engine(Default::default());
    let h = html(&e, &ids["lsd/overlay_x5.lsd"], "abc");
    assert!(h.contains("abcd <img src=\"data:image/bmp;base64,Qk0"), "{}", &h[..200]);
    let s = e.call("suggest", &json!({ "query": "bipolar affective" })).unwrap();
    assert_eq!(s["words"][0]["word"], "bipolar affective disorder");
}
