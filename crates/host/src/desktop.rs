use serde::de::DeserializeOwned;
use std::{fs::File, io, marker::PhantomData, path::{Path, PathBuf}, sync::{Arc, RwLock}};
use tauri::{plugin::PluginApi, AppHandle, Manager, Runtime};

pub struct Host<R: Runtime> {
    /// The list of chosen folders, one per line.
    config: PathBuf,
    folders: Arc<RwLock<Vec<PathBuf>>>,
    _r: PhantomData<fn() -> R>,
}
impl<R: Runtime> Clone for Host<R> {
    fn clone(&self) -> Self {
        Host { config: self.config.clone(), folders: self.folders.clone(), _r: PhantomData }
    }
}

pub fn start<R: Runtime, C: DeserializeOwned>(app: &AppHandle<R>, _: PluginApi<R, C>) -> Result<Host<R>, Box<dyn std::error::Error>> {
    let dir = app.path().app_config_dir()?;
    std::fs::create_dir_all(&dir)?;
    let config = dir.join("folders.txt");
    let folders = std::fs::read_to_string(&config).unwrap_or_default().lines().map(PathBuf::from).collect();
    Ok(Host { config, folders: Arc::new(RwLock::new(folders)), _r: PhantomData })
}

fn walk(dir: &Path, out: &mut Vec<(String, u64)>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            walk(&e.path(), out);
        } else if let Ok(m) = e.metadata() {
            out.push((e.path().to_string_lossy().replace('\\', "/"), m.len()));
        }
    }
}

impl<R: Runtime> Host<R> {
    pub fn list(&self) -> Result<Vec<(String, u64)>, String> {
        let mut out = Vec::new();
        self.folders.read().unwrap().iter().for_each(|f| walk(f, &mut out));
        Ok(out)
    }

    pub fn open(&self, path: &str) -> io::Result<File> {
        File::open(path)
    }

    pub fn add_folder(&self) -> Result<bool, String> {
        let Some(dir) = rfd::FileDialog::new().pick_folder() else { return Ok(false) };
        let mut folders = self.folders.write().unwrap();
        if !folders.contains(&dir) {
            folders.push(dir);
        }
        let text: Vec<_> = folders.iter().map(|f| f.to_string_lossy()).collect();
        std::fs::write(&self.config, text.join("\n")).map_err(|e| e.to_string())?;
        Ok(true)
    }

    pub fn speak(&self, _text: &str, _lang: &str) -> Result<(), String> {
        Err("no speech on this platform yet".into())
    }

    pub fn open_url(&self, url: &str) -> Result<(), String> {
        let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
            ("open", &[])
        } else if cfg!(windows) {
            ("rundll32", &["url.dll,FileProtocolHandler"])
        } else {
            ("xdg-open", &[])
        };
        std::process::Command::new(program).args(args).arg(url).spawn().map(drop).map_err(|e| e.to_string())
    }

    pub fn paste(&self) -> Result<String, String> {
        arboard::Clipboard::new().and_then(|mut c| c.get_text()).map_err(|e| e.to_string())
    }

    pub fn save(&self, name: &str, text: &str) -> Result<bool, String> {
        let Some(path) = rfd::FileDialog::new().set_file_name(name).save_file() else { return Ok(false) };
        std::fs::write(path, text).map(|_| true).map_err(|e| e.to_string())
    }

    pub fn take_query(&self) -> Result<Option<String>, String> {
        Ok(None)
    }

    pub fn theme(&self, _dark: bool, _color: &str) -> Result<(), String> {
        Ok(())
    }
}
