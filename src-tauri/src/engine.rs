use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::Duration,
};
use tauri::{AppHandle, Manager, State};

const HOST: &str = "127.0.0.1";
const PORT: &str = "9931";
const MODEL_ALIAS: &str = "silo-chat";

#[derive(Default)]
pub struct EngineState {
    child: Mutex<Option<Child>>,
}

impl Drop for EngineState {
    fn drop(&mut self) {
        if let Ok(child) = self.child.get_mut() {
            if let Some(mut process) = child.take() {
                let _ = process.kill();
            }
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModel {
    name: String,
    path: String,
    size_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    running: bool,
    ready: bool,
    message: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct CompletionResponse {
    choices: Vec<CompletionChoice>,
}

#[derive(Deserialize)]
struct CompletionChoice {
    message: ChatMessage,
}

#[tauri::command]
pub fn list_models(directory: String) -> Result<Vec<LocalModel>, String> {
    if directory.trim().is_empty() {
        return Ok(Vec::new());
    }
    let root = PathBuf::from(directory);
    if !root.is_dir() {
        return Err(format!("Model folder does not exist: {}", root.display()));
    }

    let mut pending = vec![root];
    let mut models = Vec::new();
    while let Some(folder) = pending.pop() {
        for item in fs::read_dir(folder).map_err(|error| error.to_string())? {
            let item = item.map_err(|error| error.to_string())?;
            let item_type = item.file_type().map_err(|error| error.to_string())?;
            let path = item.path();
            if item_type.is_dir() {
                pending.push(path);
            } else if is_model_file(&path) {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                if !name.starts_with("mmproj-") {
                    let size_bytes = item.metadata().map_err(|error| error.to_string())?.len();
                    models.push(LocalModel {
                        name: name.to_string(),
                        path: path.to_string_lossy().into_owned(),
                        size_bytes,
                    });
                }
            }
        }
    }
    models.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(models)
}

fn is_model_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("gguf"))
        .unwrap_or(false)
}

#[tauri::command]
pub fn start_engine(
    app: AppHandle,
    state: State<'_, EngineState>,
    server_path: String,
    model_path: String,
) -> Result<(), String> {
    let server = PathBuf::from(server_path);
    let model = PathBuf::from(model_path);
    if !server.is_file() {
        return Err("Select a valid llama-server executable in Settings.".to_string());
    }
    if !model.is_file() || !is_model_file(&model) {
        return Err("Select a valid GGUF model file.".to_string());
    }

    let mut process = state.child.lock().map_err(|error| error.to_string())?;
    stop_process(&mut process)?;

    let log_path = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?
        .join("llama-server.log");
    let output = File::create(log_path).map_err(|error| error.to_string())?;
    let error_output = output.try_clone().map_err(|error| error.to_string())?;
    let mut command = Command::new(&server);
    command
        .current_dir(server.parent().unwrap_or_else(|| Path::new(".")))
        .args(["--model", model.to_string_lossy().as_ref()])
        .args(["--host", HOST, "--port", PORT])
        .args(["--alias", MODEL_ALIAS])
        .args(["--n-gpu-layers", "auto"])
        .args(["--ctx-size", "8192"])
        .stdout(Stdio::from(output))
        .stderr(Stdio::from(error_output));

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }

    *process = Some(command.spawn().map_err(|error| error.to_string())?);
    Ok(())
}

fn stop_process(process: &mut Option<Child>) -> Result<(), String> {
    if let Some(mut child) = process.take() {
        if child
            .try_wait()
            .map_err(|error| error.to_string())?
            .is_none()
        {
            child.kill().map_err(|error| error.to_string())?;
            child.wait().map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn stop_engine(state: State<'_, EngineState>) -> Result<(), String> {
    let mut process = state.child.lock().map_err(|error| error.to_string())?;
    stop_process(&mut process)
}

#[tauri::command]
pub async fn engine_status(state: State<'_, EngineState>) -> Result<EngineStatus, String> {
    let (running, message) = {
        let mut process = state.child.lock().map_err(|error| error.to_string())?;
        let outcome = match process.as_mut() {
            Some(child) => match child.try_wait().map_err(|error| error.to_string())? {
                None => (true, None),
                Some(status) => (
                    false,
                    Some(format!("llama-server exited with status {status}.")),
                ),
            },
            None => (false, None),
        };
        if !outcome.0 {
            *process = None;
        }
        outcome
    };
    let ready = if running {
        Client::builder()
            .timeout(Duration::from_secs(1))
            .build()
            .map_err(|error| error.to_string())?
            .get(format!("http://{HOST}:{PORT}/health"))
            .send()
            .await
            .map(|response| response.status().is_success())
            .unwrap_or(false)
    } else {
        false
    };
    Ok(EngineStatus {
        running,
        ready,
        message,
    })
}

#[tauri::command]
pub async fn send_chat(
    state: State<'_, EngineState>,
    messages: Vec<ChatMessage>,
) -> Result<String, String> {
    let running = {
        let mut process = state.child.lock().map_err(|error| error.to_string())?;
        match process.as_mut() {
            Some(child) => child
                .try_wait()
                .map_err(|error| error.to_string())?
                .is_none(),
            None => false,
        }
    };
    if !running {
        return Err("Start a model before sending a message.".to_string());
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .post(format!("http://{HOST}:{PORT}/v1/chat/completions"))
        .json(&serde_json::json!({
            "model": MODEL_ALIAS,
            "messages": messages,
            "stream": false
        }))
        .send()
        .await
        .map_err(|error| format!("Could not reach llama-server: {error}"))?;
    let status = response.status();
    let body = response.text().await.map_err(|error| error.to_string())?;
    if !status.is_success() {
        return Err(format!("llama-server returned {status}: {body}"));
    }
    let completion: CompletionResponse =
        serde_json::from_str(&body).map_err(|error| error.to_string())?;
    completion
        .choices
        .first()
        .map(|choice| choice.message.content.clone())
        .ok_or_else(|| "llama-server returned no assistant response.".to_string())
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
