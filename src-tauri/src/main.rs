// Coquille de l'application : une seule commande `call` relaie vers l'API du moteur (zcd-core).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::path::PathBuf;
use std::sync::Mutex;
use zcd_core::store::Store;

struct AppState(Mutex<Store>);

#[tauri::command]
fn call(state: tauri::State<AppState>, cmd: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    let mut store = state.0.lock().map_err(|e| e.to_string())?;
    store.call(&cmd, &args)
}

fn data_dir() -> PathBuf {
    // Même dossier que la version Python : %APPDATA%\ZCD Analytics Pro (données reprises automatiquement).
    let base = std::env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("ZCD Analytics Pro");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn main() {
    let dir = data_dir();
    let store = Store::open(&dir.join("zcd-v1.sqlite3")).expect("base de données");
    let _ = store.import_legacy(&dir.join("zcd.sqlite3"));
    tauri::Builder::default()
        .manage(AppState(Mutex::new(store)))
        .invoke_handler(tauri::generate_handler![call])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de ZCD Analytics");
}
