//! Folders come from the system picker, so the app needs no storage permission.

use serde::{de::DeserializeOwned, Deserialize};
use serde_json::json;
use std::{collections::HashMap, fs::File, io, os::fd::FromRawFd, sync::{Arc, RwLock}};
use tauri::{plugin::{PluginApi, PluginHandle}, AppHandle, Runtime};

pub struct Host<R: Runtime> {
    plugin: PluginHandle<R>,
    uris: Arc<RwLock<HashMap<String, String>>>,
}
impl<R: Runtime> Clone for Host<R> {
    fn clone(&self) -> Self {
        Host { plugin: self.plugin.clone(), uris: self.uris.clone() }
    }
}

pub fn start<R: Runtime, C: DeserializeOwned>(_: &AppHandle<R>, api: PluginApi<R, C>) -> Result<Host<R>, Box<dyn std::error::Error>> {
    Ok(Host { plugin: api.register_android_plugin("dict.host", "HostPlugin")?, uris: Default::default() })
}

#[derive(Deserialize)]
struct Listing {
    files: Vec<Item>,
}
#[derive(Deserialize)]
struct Item {
    path: String,
    uri: String,
    size: u64,
}
#[derive(Deserialize)]
struct Fd {
    fd: i32,
}
#[derive(Deserialize)]
struct Picked {
    picked: bool,
}
#[derive(Deserialize)]
struct Text {
    text: String,
}
#[derive(Deserialize)]
struct Query {
    query: Option<String>,
}

impl<R: Runtime> Host<R> {
    fn run<T: DeserializeOwned>(&self, command: &str, args: serde_json::Value) -> Result<T, String> {
        self.plugin.run_mobile_plugin(command, args).map_err(|e| e.to_string())
    }

    pub fn list(&self) -> Result<Vec<(String, u64)>, String> {
        let l: Listing = self.run("list", json!({}))?;
        let out = l.files.iter().map(|f| (f.path.clone(), f.size)).collect();
        *self.uris.write().unwrap() = l.files.into_iter().map(|f| (f.path, f.uri)).collect();
        Ok(out)
    }

    pub fn open(&self, path: &str) -> io::Result<File> {
        let uri = self.uris.read().unwrap().get(path).cloned().ok_or(io::ErrorKind::NotFound)?;
        let fd: Fd = self.run("open", json!({ "uri": uri })).map_err(io::Error::other)?;
        // The plugin detached the descriptor, so it is ours to close.
        Ok(unsafe { File::from_raw_fd(fd.fd) })
    }

    pub fn add_folder(&self) -> Result<bool, String> {
        Ok(self.run::<Picked>("pickFolder", json!({}))?.picked)
    }

    /// `[{ id, name }]`
    pub fn folders(&self) -> Result<serde_json::Value, String> {
        self.run::<serde_json::Value>("folders", json!({})).map(|mut v| v["folders"].take())
    }

    pub fn forget_folder(&self, id: &str) -> Result<(), String> {
        self.run::<serde_json::Value>("forgetFolder", json!({ "uri": id })).map(drop)
    }

    pub fn delete(&self, path: &str) -> Result<(), String> {
        let uri = self.uris.read().unwrap().get(path).cloned().ok_or("the file is gone")?;
        self.run::<serde_json::Value>("delete", json!({ "uri": uri })).map(drop)
    }

    pub fn speak(&self, text: &str, lang: &str) -> Result<(), String> {
        self.run::<serde_json::Value>("speak", json!({ "text": text, "lang": lang })).map(drop)
    }

    pub fn open_url(&self, url: &str) -> Result<(), String> {
        self.run::<serde_json::Value>("openUrl", json!({ "url": url })).map(drop)
    }

    pub fn paste(&self) -> Result<String, String> {
        Ok(self.run::<Text>("paste", json!({}))?.text)
    }

    pub fn save(&self, name: &str, text: &str) -> Result<bool, String> {
        Ok(self.run::<Picked>("save", json!({ "name": name, "text": text }))?.picked)
    }

    pub fn take_query(&self) -> Result<Option<String>, String> {
        Ok(self.run::<Query>("takeQuery", json!({}))?.query)
    }

    pub fn theme(&self, dark: bool, color: &str) -> Result<(), String> {
        self.run::<serde_json::Value>("theme", json!({ "dark": dark, "color": color })).map(drop)
    }
}
