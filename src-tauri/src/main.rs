#![windows_subsystem = "windows"]

mod engine;

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub version: String,
    pub debug_mode: bool,
    pub setup_complete: bool,
    pub model_directory: String,
    pub server_path: String,
    pub selected_model_path: String,
    pub local_api_enabled: bool,
    pub agent_tools_enabled: bool,
    pub airllm_enabled: bool,
    pub auto_tune_enabled: bool,
    pub infinite_context_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            debug_mode: cfg!(debug_assertions),
            setup_complete: false,
            model_directory: String::new(),
            server_path: String::new(),
            selected_model_path: String::new(),
            local_api_enabled: false,
            agent_tools_enabled: false,
            airllm_enabled: false,
            auto_tune_enabled: true,
            infinite_context_enabled: false,
        }
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?;
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory.join("silo_config.json"))
}

#[tauri::command]
fn fetch_config(app: AppHandle) -> Result<Config, String> {
    let path = config_path(&app)?;
    if !path.exists() {
        return Ok(Config::default());
    }

    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let mut config: Config = serde_json::from_str(&contents).map_err(|error| error.to_string())?;
    config.version = env!("CARGO_PKG_VERSION").to_string();
    config.debug_mode = cfg!(debug_assertions);
    Ok(config)
}

#[tauri::command]
fn save_config(app: AppHandle, mut config: Config) -> Result<Config, String> {
    config.version = env!("CARGO_PKG_VERSION").to_string();
    config.debug_mode = cfg!(debug_assertions);
    let contents = serde_json::to_vec_pretty(&config).map_err(|error| error.to_string())?;
    fs::write(config_path(&app)?, contents).map_err(|error| error.to_string())?;
    Ok(config)
}

fn main() {
    tauri::Builder::default()
        .manage(engine::EngineState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            fetch_config,
            save_config,
            engine::list_models,
            engine::start_engine,
            engine::stop_engine,
            engine::engine_status,
            engine::send_chat
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn saved_preferences_round_trip_using_frontend_field_names() {
        let mut config = Config::default();
        config.setup_complete = true;
        config.model_directory = "models".to_string();
        config.local_api_enabled = true;

        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("\"setupComplete\":true"));
        assert!(serialized.contains("\"modelDirectory\":\"models\""));

        let restored: Config = serde_json::from_str(&serialized).unwrap();
        assert!(restored.setup_complete);
        assert!(restored.local_api_enabled);
    }
}
