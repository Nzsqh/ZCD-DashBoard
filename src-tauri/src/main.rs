#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::path::PathBuf;
use std::sync::Mutex;
use zcd_core::store::Store;

struct AppState(Mutex<Store>);

/// The only command: forwards to the engine's API (see zcd_core::store::Store::call).
#[tauri::command]
fn call(state: tauri::State<AppState>, cmd: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    let mut store = state.0.lock().map_err(|e| e.to_string())?;
    store.call(&cmd, &args)
}

/// Opens a partner's Discord invite in the default browser. Only discord.gg invites are accepted.
#[tauri::command]
fn open_invite(url: String) -> Result<(), String> {
    let code = url.strip_prefix("https://discord.gg/").ok_or("not a Discord invite")?;
    if code.is_empty() || !code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("not a Discord invite".into());
    }
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(&url).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

fn data_dir() -> PathBuf {
    // Same folder as the first version, so its data is picked up: %APPDATA%\ZCD Analytics Pro
    let base = std::env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("ZCD Analytics Pro");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn main() {
    let dir = data_dir();
    let store = Store::open(&dir.join("zcd-v1.sqlite3")).expect("could not open the database");
    let _ = store.import_legacy(&dir.join("zcd.sqlite3"));
    tauri::Builder::default()
        .manage(AppState(Mutex::new(store)))
        .invoke_handler(tauri::generate_handler![call, open_invite])
        .run(tauri::generate_context!())
        .expect("could not start ZCD Analytics");
}
