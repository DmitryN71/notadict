use dict_core::{Engine, Error, Result, Source, Store, Vfs};
use dict_host::{Host, HostExt};
use serde_json::Value;
use std::{path::PathBuf, sync::Arc};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager, State, Wry};

struct Files(Host<Wry>);
impl Vfs for Files {
    fn list(&self) -> Vec<(String, u64)> {
        self.0.list().unwrap_or_default()
    }
    fn open(&self, path: &str) -> Result<Source> {
        Ok(Arc::new(self.0.open(path).map_err(Error::Io)?))
    }
}

struct Cache(PathBuf);
impl Store for Cache {
    fn get(&self, name: &str) -> Option<Source> {
        Some(Arc::new(std::fs::File::open(self.0.join(name)).ok()?))
    }
    fn put(&self, name: &str, data: &[u8]) -> Result<()> {
        // Through a temporary file: the app may be killed at any moment.
        let tmp = self.0.join(format!("{name}.tmp"));
        std::fs::write(&tmp, data)?;
        Ok(std::fs::rename(tmp, self.0.join(name))?)
    }
    fn remove(&self, name: &str) {
        let _ = std::fs::remove_file(self.0.join(name));
    }
}

type Answer<T> = std::result::Result<T, String>;

#[tauri::command]
async fn call(engine: State<'_, Arc<Engine>>, method: String, args: Value) -> Answer<Value> {
    let engine = engine.inner().clone();
    spawn_blocking(move || engine.call(&method, &args)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn add_folder(app: AppHandle) -> Answer<bool> {
    spawn_blocking(move || app.host().add_folder()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn folders(app: AppHandle) -> Answer<Value> {
    spawn_blocking(move || app.host().folders()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn forget_folder(app: AppHandle, id: String) -> Answer<()> {
    spawn_blocking(move || app.host().forget_folder(&id)).await.map_err(|e| e.to_string())?
}

/// Deletes dictionaries from the user's folder for good. The interface asks first.
#[tauri::command]
async fn delete_files(app: AppHandle, paths: Vec<String>) -> Answer<()> {
    spawn_blocking(move || paths.iter().try_for_each(|p| app.host().delete(p))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn speak(app: AppHandle, text: String, lang: String) -> Answer<()> {
    spawn_blocking(move || app.host().speak(&text, &lang)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn open_url(app: AppHandle, url: String) -> Answer<()> {
    if !["http://", "https://", "mailto:"].iter().any(|s| url.starts_with(s)) {
        return Err("only web links can be opened".into());
    }
    spawn_blocking(move || app.host().open_url(&url)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn paste(app: AppHandle) -> Answer<String> {
    spawn_blocking(move || app.host().paste()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn save(app: AppHandle, name: String, text: String) -> Answer<bool> {
    spawn_blocking(move || app.host().save(&name, &text)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn take_query(app: AppHandle) -> Answer<Option<String>> {
    spawn_blocking(move || app.host().take_query()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn theme(app: AppHandle, dark: bool, color: String) -> Answer<()> {
    spawn_blocking(move || app.host().theme(dark, &color)).await.map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(dict_host::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?.join("index");
            std::fs::create_dir_all(&dir)?;
            let files = Files(app.host().inner().clone());
            app.manage(Arc::new(Engine::new(Arc::new(files), Arc::new(Cache(dir)))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![call, add_folder, folders, forget_folder, delete_files, speak, open_url, paste, save, take_query, theme])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
