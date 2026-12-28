use crate::model_library::is_loadable_model_path;
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubModel {
    id: String,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    likes: u64,
    #[serde(default, skip_serializing)]
    siblings: Option<Vec<RepoSibling>>,
}

#[derive(Deserialize)]
struct RepoSibling {
    rfilename: String,
}

#[derive(Deserialize)]
struct TreeEntry {
    #[serde(rename = "type")]
    kind: String,
    path: String,
    size: Option<u64>,
    lfs: Option<LfsMetadata>,
}

#[derive(Deserialize)]
struct LfsMetadata {
    oid: String,
    size: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubFile {
    pub path: String,
    pub size_bytes: u64,
    pub quantization: String,
    pub sha256: Option<String>,
}

#[tauri::command]
pub async fn search_hub_models(query: String) -> Result<Vec<HubModel>, String> {
    let query = query.trim();
    if query.len() < 2 {
        return Err("Enter at least two characters to search Hugging Face.".to_string());
    }

    let mut models: Vec<HubModel> = Client::new()
        .get("https://huggingface.co/api/models")
        .query(&[
            ("library", "gguf"),
            ("search", query),
            ("limit", "20"),
            ("sort", "downloads"),
            ("direction", "-1"),
            ("full", "true"),
        ])
        .send()
        .await
        .map_err(|error| format!("Hugging Face search failed: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Hugging Face search failed: {error}"))?
        .json()
        .await
        .map_err(|error| format!("Could not read Hugging Face results: {error}"))?;
    models.retain(has_loadable_model_metadata);
    models.sort_by(|left, right| right.downloads.cmp(&left.downloads));
    Ok(models)
}

#[tauri::command]
pub async fn get_hub_files(repo_id: String) -> Result<Vec<HubFile>, String> {
    fetch_hub_files(&repo_id).await
}

fn has_loadable_model_metadata(model: &HubModel) -> bool {
    model.siblings.as_ref().map_or(true, |siblings| {
        siblings
            .iter()
            .any(|file| is_loadable_model_path(Path::new(&file.rfilename)))
    })
}

pub(crate) async fn fetch_hub_files(repo_id: &str) -> Result<Vec<HubFile>, String> {
    let url = repo_tree_url(repo_id)?;
    let entries: Vec<TreeEntry> = Client::new()
        .get(url)
        .query(&[("recursive", "true"), ("expand", "true")])
        .send()
        .await
        .map_err(|error| format!("Could not inspect {repo_id}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Could not inspect {repo_id}: {error}"))?
        .json()
        .await
        .map_err(|error| format!("Could not read files for {repo_id}: {error}"))?;

    let mut files: Vec<HubFile> = entries
        .into_iter()
        .filter(|entry| entry.kind == "file" && is_gguf(&entry.path))
        .filter(|entry| is_loadable_model_path(Path::new(&entry.path)))
        .map(|entry| HubFile {
            quantization: quantization(&entry.path),
            path: entry.path,
            size_bytes: entry
                .lfs
                .as_ref()
                .and_then(|lfs| lfs.size)
                .or(entry.size)
                .unwrap_or_default(),
            sha256: entry.lfs.and_then(|lfs| sha256_oid(&lfs.oid)),
        })
        .collect();
    files.sort_by(|left, right| {
        quant_rank(&left.quantization)
            .cmp(&quant_rank(&right.quantization))
            .then_with(|| left.path.cmp(&right.path))
    });
    Ok(files)
}

pub(crate) fn validate_repo_id(repo_id: &str) -> Result<(&str, &str), String> {
    let (owner, name) = repo_id
        .split_once('/')
        .ok_or_else(|| "Hugging Face model id must be owner/name.".to_string())?;
    let valid = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "._-".contains(character))
    };
    if !valid(owner) || !valid(name) || name.contains('/') {
        return Err("Invalid Hugging Face model id.".to_string());
    }
    Ok((owner, name))
}

fn repo_tree_url(repo_id: &str) -> Result<Url, String> {
    let (owner, name) = validate_repo_id(repo_id)?;
    let mut url = Url::parse("https://huggingface.co").map_err(|error| error.to_string())?;
    url.path_segments_mut()
        .map_err(|_| "Could not build Hugging Face URL.".to_string())?
        .extend(["api", "models", owner, name, "tree", "main"]);
    Ok(url)
}

pub(crate) fn quantization(path: &str) -> String {
    let upper = path.to_ascii_uppercase();
    [
        "Q8_0", "Q6_K", "Q5_K_M", "Q5_K", "Q4_K_M", "IQ4_XS", "Q4_K", "Q4_0", "Q3_K_M", "Q2_K",
    ]
    .iter()
    .find(|quant| upper.contains(**quant))
    .copied()
    .unwrap_or("Other")
    .to_string()
}

fn sha256_oid(value: &str) -> Option<String> {
    let hash = value.trim_start_matches("sha256:");
    (hash.len() == 64 && hash.chars().all(|character| character.is_ascii_hexdigit()))
        .then(|| hash.to_ascii_lowercase())
}

fn quant_rank(quant: &str) -> usize {
    [
        "Q8_0", "Q6_K", "Q5_K_M", "Q5_K", "Q4_K_M", "IQ4_XS", "Q4_K", "Q4_0", "Q3_K_M", "Q2_K",
    ]
    .iter()
    .position(|item| *item == quant)
    .unwrap_or(usize::MAX)
}

fn is_gguf(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".gguf")
}

#[cfg(test)]
#[path = "hf_store_tests.rs"]
mod tests;
