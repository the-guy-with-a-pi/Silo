use crate::hf_store::{validate_repo_id, HubFile};
use reqwest::Url;
use std::path::{Component, Path, PathBuf};

pub(super) fn download_url(repo_id: &str, file_path: &str) -> Result<Url, String> {
    let (owner, name) = validate_repo_id(repo_id)?;
    let relative_path = safe_relative_path(file_path)?;
    let mut url = Url::parse("https://huggingface.co").map_err(|error| error.to_string())?;
    let mut segments = url
        .path_segments_mut()
        .map_err(|_| "Could not build Hugging Face download URL.".to_string())?;
    segments.extend([owner, name, "resolve", "main"]);
    for component in relative_path.components() {
        if let Component::Normal(value) = component {
            segments.push(
                value
                    .to_str()
                    .ok_or_else(|| "Model filename is not valid Unicode.".to_string())?,
            );
        }
    }
    drop(segments);
    Ok(url)
}

pub(super) fn safe_relative_path(value: &str) -> Result<PathBuf, String> {
    if value.is_empty() || value.contains('\\') || value.contains(':') {
        return Err("Invalid model file path.".to_string());
    }
    let path = Path::new(value);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("Invalid model file path.".to_string());
    }
    Ok(path.to_path_buf())
}

pub(super) fn verified_hash(file: &HubFile) -> Result<String, String> {
    let hash = file
        .sha256
        .as_deref()
        .ok_or_else(|| {
            "Hugging Face did not provide a SHA-256 checksum for this file.".to_string()
        })?
        .trim_start_matches("sha256:")
        .to_ascii_lowercase();
    if hash.len() != 64 || !hash.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err("The repository returned an invalid SHA-256 checksum.".to_string());
    }
    Ok(hash)
}
