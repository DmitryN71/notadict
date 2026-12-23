//! Dictionary file formats behind one interface.

mod bits;
pub mod dsl;
mod lsd;
mod mdx;
mod stardict;
mod zip;

use crate::{engine::Vfs, Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Meta {
    pub name: String,
    pub format: String,
    /// Languages as the dictionary spells them; empty when unknown.
    pub from: String,
    pub to: String,
}

/// Receives everything searchable while a dictionary is scanned.
pub trait Sink {
    fn word(&mut self, word: &str, loc: (u64, u64));
    /// A file inside the dictionary, for formats that need their own index.
    fn resource(&mut self, path: &str, loc: (u64, u64));
}

pub enum Article {
    Html(String),
    /// Show the article of another headword instead.
    Redirect(String),
}

pub trait Dictionary: Send + Sync {
    fn meta(&self) -> &Meta;
    fn scan(&self, sink: &mut dyn Sink) -> Result<()>;
    fn article(&self, word: &str, loc: (u64, u64)) -> Result<Article>;
    /// Finds a picture, sound, style or script by the name articles use.
    fn resource(&self, _name: &str) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
    /// Reads what [`Sink::resource`] reported.
    fn resource_at(&self, _loc: (u64, u64)) -> Result<Vec<u8>> {
        Err(Error::Bad("no such resource".into()))
    }
}

/// How resource paths are compared.
pub fn resource_key(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches(['.', '/']).to_lowercase()
}

/// Files that start a dictionary. The rest are its companions.
pub fn is_main_file(path: &str) -> bool {
    let p = path.to_lowercase();
    let p = p.strip_suffix(".dz").unwrap_or(&p);
    let name = p.rsplit('/').next().unwrap_or(p);
    !name.starts_with('.')
        && [".dsl", ".lsd", ".mdx", ".ifo"].iter().any(|e| p.ends_with(e))
        && !p.ends_with("_abrv.dsl")
}

pub fn open(vfs: &dyn Vfs, path: &str) -> Result<Box<dyn Dictionary>> {
    let p = path.to_lowercase();
    Ok(if p.ends_with(".lsd") {
        Box::new(lsd::Lsd::open(vfs, path)?)
    } else if p.ends_with(".mdx") {
        Box::new(mdx::Mdx::open(vfs, path)?)
    } else if p.ends_with(".ifo") {
        Box::new(stardict::StarDict::open(vfs, path)?)
    } else if p.ends_with(".dsl") || p.ends_with(".dsl.dz") {
        Box::new(dsl::Dsl::open(vfs, path)?)
    } else {
        return Err(Error::Unsupported("unknown file type".into()));
    })
}

/// The part of a path without folders and dictionary extensions.
fn base_name(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let name = name.strip_suffix(".dz").unwrap_or(name);
    name.rsplit_once('.').map_or(name, |n| n.0)
}
