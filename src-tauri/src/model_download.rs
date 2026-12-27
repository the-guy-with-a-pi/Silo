use crate::hf_store::{fetch_hub_files, validate_repo_id, HubFile};
use reqwest::Client;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::State;
#[path = "download_paths.rs"]
mod paths;
use paths::{download_url, safe_relative_path, verified_hash};

#[derive(Default)]
pub struct DownloadState {
    active: AtomicBool,
    progress: Mutex<Option<DownloadProgress>>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    file_name: String,
    downloaded_bytes: u64,
    total_bytes: u64,
    active: bool,
    complete: bool,
    message: Option<String>,
}

#[tauri::command]
pub fn get_download_progress(
    state: State<'_, DownloadState>,
) -> Result<Option<DownloadProgress>, String> {
    state
        .progress
        .lock()
        .map(|progress| progress.clone())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn download_hub_model(
    state: State<'_, DownloadState>,
    repo_id: String,
    file_path: String,
    model_directory: String,
) -> Result<String, String> {
    if state
        .active
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("A model download is already in progress.".to_string());
    }

    let result = download_model(&state, &repo_id, &file_path, &model_directory).await;
    state.active.store(false, Ordering::Release);
    finish_progress(&state, &result)?;
    result
}

async fn download_model(
    state: &DownloadState,
    repo_id: &str,
    file_path: &str,
    model_directory: &str,
) -> Result<String, String> {
    let (owner, name) = validate_repo_id(repo_id)?;
    let relative_path = safe_relative_path(file_path)?;
    if !file_path.to_ascii_lowercase().ends_with(".gguf") {
        return Err("Only GGUF model files can be downloaded.".to_string());
    }
    if model_directory.trim().is_empty() {
        return Err("Choose a model folder in Settings before downloading.".to_string());
    }

    let metadata = fetch_hub_files(repo_id)
        .await?
        .into_iter()
        .find(|file| file.path == file_path)
        .ok_or_else(|| "That GGUF file is no longer available in the repository.".to_string())?;
    let sha256 = verified_hash(&metadata)?;
    let root = PathBuf::from(model_directory);
    let target = root.join(owner).join(name).join(relative_path);
    if target.exists() {
        return Err(format!("This file already exists: {}", target.display()));
    }
    let parent = target
        .parent()
        .ok_or_else(|| "Could not determine model download folder.".to_string())?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;

    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "The model filename is not valid Unicode.".to_string())?
        .to_string();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let temp_path = parent.join(format!(".{file_name}.{}-{nonce}.part", std::process::id()));
    set_progress(
        state,
        DownloadProgress {
            file_name,
            downloaded_bytes: 0,
            total_bytes: metadata.size_bytes,
            active: true,
            complete: false,
            message: None,
        },
    )?;

    let result = stream_and_verify(
        &temp_path, &target, repo_id, file_path, &metadata, &sha256, state,
    )
    .await;
    if let Err(error) = result {
        if temp_path.exists() {
            fs::remove_file(&temp_path)
                .map_err(|cleanup| format!("{error}; could not remove partial file: {cleanup}"))?;
        }
        return Err(error);
    }
    Ok(target.to_string_lossy().into_owned())
}

async fn stream_and_verify(
    temp_path: &Path,
    target: &Path,
    repo_id: &str,
    file_path: &str,
    metadata: &HubFile,
    expected_hash: &str,
    state: &DownloadState,
) -> Result<(), String> {
    let url = download_url(repo_id, file_path)?;
    let mut response = Client::builder()
        .timeout(Duration::from_secs(43_200))
        .build()
        .map_err(|error| error.to_string())?
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Hugging Face download failed: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Hugging Face download failed: {error}"))?;

    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp_path)
        .map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0_u64;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Model download interrupted: {error}"))?
    {
        output
            .write_all(&chunk)
            .map_err(|error| format!("Could not write model file: {error}"))?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;
        let mut progress = current_progress(state)?;
        progress.downloaded_bytes = downloaded;
        set_progress(state, progress)?;
    }
    output.sync_all().map_err(|error| error.to_string())?;
    drop(output);

    if downloaded != metadata.size_bytes {
        return Err(format!(
            "Download size mismatch: expected {} bytes, received {downloaded}.",
            metadata.size_bytes
        ));
    }
    let actual_hash: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if actual_hash != expected_hash {
        return Err("SHA-256 verification failed; the incomplete model was discarded.".to_string());
    }
    fs::rename(temp_path, target).map_err(|error| error.to_string())?;
    Ok(())
}

fn current_progress(state: &DownloadState) -> Result<DownloadProgress, String> {
    state
        .progress
        .lock()
        .map_err(|error| error.to_string())?
        .clone()
        .ok_or_else(|| "Download progress was not initialized.".to_string())
}

fn set_progress(state: &DownloadState, progress: DownloadProgress) -> Result<(), String> {
    *state.progress.lock().map_err(|error| error.to_string())? = Some(progress);
    Ok(())
}

fn finish_progress(state: &DownloadState, result: &Result<String, String>) -> Result<(), String> {
    let mut progress = state.progress.lock().map_err(|error| error.to_string())?;
    if let Some(progress) = progress.as_mut() {
        progress.active = false;
        progress.complete = result.is_ok();
        progress.message = result.as_ref().err().cloned();
    }
    Ok(())
}

#[cfg(test)]
#[path = "model_download_tests.rs"]
mod tests;
