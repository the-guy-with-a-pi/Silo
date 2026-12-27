#![windows_subsystem = "windows"]

use serde::Serialize;

#[derive(Serialize)]
pub struct Config {
    pub version: String,
    pub debug_mode: bool,
}

#[tauri::command]
fn fetch_config() -> Config {
    Config {
        version: env!("CARGO_PKG_VERSION").to_string(),
        debug_mode: cfg!(debug_assertions),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![fetch_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
