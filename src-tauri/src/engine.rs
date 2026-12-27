use reqwest::Client;
use std::{
    fs::File,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, State};

use crate::{
    device_probe::probe_devices,
    engine_state::RuntimeInfo,
    engine_types::{ChatMessage, ChatResult, CompletionResponse},
    model_library::{is_model_file, unsupported_model_reason, LocalModel},
};

pub use crate::{engine_state::EngineState, engine_types::EngineStatus};

const HOST: &str = "127.0.0.1";
const PORT: &str = "9931";
const MODEL_ALIAS: &str = "silo-chat";

#[tauri::command]
pub fn list_models(directory: String) -> Result<Vec<LocalModel>, String> {
    crate::model_library::list_models(directory)
}

#[tauri::command]
pub fn start_engine(
    app: AppHandle,
    state: State<'_, EngineState>,
    server_path: String,
    model_path: String,
    auto_fit: bool,
) -> Result<(), String> {
    let server = PathBuf::from(server_path);
    let model = PathBuf::from(model_path);
    if !server.is_file() {
        return Err("Select a valid llama-server executable in Settings.".to_string());
    }
    if !model.is_file() || !is_model_file(&model) {
        return Err("Select a valid GGUF model file.".to_string());
    }
    if let Some(reason) = unsupported_model_reason(&model) {
        return Err(reason);
    }

    let device_info = probe_devices(&server);
    let mut process = state.child.lock().map_err(|error| error.to_string())?;
    stop_process(&mut process)?;
    *state.info.lock().map_err(|error| error.to_string())? = RuntimeInfo::default();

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
        .args(["--fit", if auto_fit { "on" } else { "off" }])
        .arg("--metrics");
    if auto_fit {
        command
            .args(["--fit-target", "1536"])
            .args(["--fit-ctx", "4096"]);
    } else {
        command
            .args(["--n-gpu-layers", "auto"])
            .args(["--ctx-size", "8192"]);
    }
    command
        .stdout(Stdio::from(output))
        .stderr(Stdio::from(error_output));

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }

    *process = Some(command.spawn().map_err(|error| error.to_string())?);
    let mut info = state.info.lock().map_err(|error| error.to_string())?;
    *info = RuntimeInfo {
        model: model
            .file_name()
            .map(|name| name.to_string_lossy().into_owned()),
        backend: device_info
            .as_ref()
            .ok()
            .and_then(|device| device.backend.clone()),
        device: device_info
            .as_ref()
            .ok()
            .and_then(|device| device.names.clone()),
        auto_fit,
        warning: device_info.err(),
        ..RuntimeInfo::default()
    };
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
    stop_process(&mut process)?;
    *state.info.lock().map_err(|error| error.to_string())? = RuntimeInfo::default();
    Ok(())
}

fn describe_server_exit(code: Option<i32>) -> String {
    if cfg!(target_os = "windows") && code.map(|value| value as u32) == Some(0xC0000005) {
        return "llama-server crashed with a Windows access violation (0xC0000005). Check that the selected GGUF is a complete chat model; MTP draft weights cannot be loaded by themselves.".to_string();
    }
    format!("llama-server exited with status {code:?}.")
}

#[tauri::command]
pub async fn engine_status(state: State<'_, EngineState>) -> Result<EngineStatus, String> {
    let (running, message) = {
        let mut process = state.child.lock().map_err(|error| error.to_string())?;
        let outcome = match process.as_mut() {
            Some(child) => match child.try_wait().map_err(|error| error.to_string())? {
                None => (true, None),
                Some(status) => (false, Some(describe_server_exit(status.code()))),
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
    let mut info = state.info.lock().map_err(|error| error.to_string())?;
    if !running {
        *info = RuntimeInfo::default();
    }
    Ok(EngineStatus {
        running,
        ready,
        message,
        engine: "llama.cpp".to_string(),
        device_warning: info.warning.clone(),
        backend: info.backend.clone(),
        device: info.device.clone(),
        model: info.model.clone(),
        auto_fit: info.auto_fit,
        tokens_per_second: info.tokens_per_second,
        prompt_tokens: info.prompt_tokens,
        completion_tokens: info.completion_tokens,
        has_response: info.has_response,
    })
}

#[tauri::command]
pub async fn send_chat(
    state: State<'_, EngineState>,
    messages: Vec<ChatMessage>,
) -> Result<ChatResult, String> {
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
    let started = Instant::now();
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
    let choice = completion
        .choices
        .first()
        .ok_or_else(|| "llama-server returned no assistant response.")?;
    let duration_ms = started.elapsed().as_millis().max(1) as u64;
    let prompt_tokens = completion.usage.as_ref().map(|usage| usage.prompt_tokens);
    let completion_tokens = completion
        .usage
        .as_ref()
        .map(|usage| usage.completion_tokens);
    let tokens_per_second =
        completion_tokens.map(|tokens| tokens as f64 * 1000.0 / duration_ms as f64);
    let mut info = state.info.lock().map_err(|error| error.to_string())?;
    info.tokens_per_second = tokens_per_second;
    info.prompt_tokens = prompt_tokens;
    info.completion_tokens = completion_tokens;
    info.has_response = true;
    Ok(ChatResult {
        content: choice.message.content.clone(),
        duration_ms,
        prompt_tokens,
        completion_tokens,
        tokens_per_second,
    })
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
