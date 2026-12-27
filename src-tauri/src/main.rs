#![windows_subsystem = "windows"]

mod device_probe;
mod engine;
mod engine_state;
mod engine_types;
mod hf_store;
mod host_telemetry;
mod model_download;
mod model_library;
mod runtime_paths;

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
    pub runtime_override: bool,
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
            runtime_override: false,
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

fn apply_defaults(app: &AppHandle, config: &mut Config) -> Result<(), String> {
    if config.model_directory.trim().is_empty() {
        let directory = runtime_paths::default_model_directory(
            &app.path()
                .document_dir()
                .map_err(|error| error.to_string())?,
        );
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        config.model_directory = directory.to_string_lossy().into_owned();
    }
    let override_valid =
        config.runtime_override && std::path::Path::new(&config.server_path).is_file();
    if !override_valid {
        config.runtime_override = false;
        let resource_directory = app
            .path()
            .resource_dir()
            .map_err(|error| error.to_string())?;
        let bundled = runtime_paths::find_runtime_server(
            &[
                resource_directory.join("llama-runtime"),
                resource_directory.join("resources/llama-runtime"),
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/llama-runtime"),
            ],
            if cfg!(target_os = "windows") {
                "llama-server.exe"
            } else {
                "llama-server"
            },
        )?;
        config.server_path = bundled
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
    }
    Ok(())
}

#[tauri::command]
fn fetch_config(app: AppHandle) -> Result<Config, String> {
    let path = config_path(&app)?;
    let mut config = if path.exists() {
        let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
        serde_json::from_str(&contents).map_err(|error| error.to_string())?
    } else {
        Config::default()
    };
    config.version = env!("CARGO_PKG_VERSION").to_string();
    config.debug_mode = cfg!(debug_assertions);
    apply_defaults(&app, &mut config)?;
    Ok(config)
}

#[tauri::command]
fn save_config(app: AppHandle, mut config: Config) -> Result<Config, String> {
    config.version = env!("CARGO_PKG_VERSION").to_string();
    config.debug_mode = cfg!(debug_assertions);
    apply_defaults(&app, &mut config)?;
    let contents = serde_json::to_vec_pretty(&config).map_err(|error| error.to_string())?;
    fs::write(config_path(&app)?, contents).map_err(|error| error.to_string())?;
    Ok(config)
}

fn main() {
    tauri::Builder::default()
        .manage(engine::EngineState::default())
        .manage(model_download::DownloadState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            fetch_config,
            save_config,
            engine::list_models,
            engine::start_engine,
            engine::stop_engine,
            engine::engine_status,
            engine::send_chat,
            host_telemetry::host_telemetry,
            hf_store::search_hub_models,
            hf_store::get_hub_files,
            model_download::download_hub_model,
            model_download::get_download_progress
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
        config.runtime_override = true;
        config.local_api_enabled = true;

        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("\"setupComplete\":true"));
        assert!(serialized.contains("\"modelDirectory\":\"models\""));
        assert!(serialized.contains("\"runtimeOverride\":true"));

        let restored: Config = serde_json::from_str(&serialized).unwrap();
        assert!(restored.setup_complete);
        assert!(restored.local_api_enabled);
        assert!(restored.runtime_override);
    }

    #[test]
    fn older_preferences_default_to_the_bundled_runtime() {
        let restored: Config = serde_json::from_str(r#"{"serverPath":"old-engine.exe"}"#).unwrap();
        assert!(!restored.runtime_override);
        assert_eq!(restored.server_path, "old-engine.exe");
    }
}
