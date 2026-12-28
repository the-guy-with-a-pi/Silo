use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModel {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
}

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
                    .and_then(|name| name.to_str())
                    .unwrap_or_default();
                if is_loadable_model_path(&path) {
                    models.push(LocalModel {
                        name: name.to_string(),
                        path: path.to_string_lossy().into_owned(),
                        size_bytes: item.metadata().map_err(|error| error.to_string())?.len(),
                    });
                }
            }
        }
    }
    models.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(models)
}

pub fn unsupported_model_reason(path: &Path) -> Option<String> {
    let file_name = path.file_name()?.to_str()?.to_ascii_lowercase();
    let auxiliary_folder = path
        .ancestors()
        .skip(1)
        .filter_map(Path::file_name)
        .filter_map(|name| name.to_str())
        .map(str::to_ascii_lowercase)
        .find(|name| {
            matches!(
                name.as_str(),
                "mtp"
                    | "draft"
                    | "drafts"
                    | "ngram"
                    | "projector"
                    | "projectors"
                    | "adapters"
                    | "adapter"
                    | "lora"
            )
        });
    if let Some(folder) = auxiliary_folder {
        return Some(auxiliary_reason(&folder));
    }
    if file_name.contains("mmproj") || file_name.contains("projector") {
        return Some(auxiliary_reason("projector"));
    }
    let tokens: Vec<&str> = file_name.split(['-', '_', '.']).collect();
    if tokens.iter().any(|token| {
        *token == "mtp" || *token == "draft" || *token == "drafts" || *token == "ngram"
    }) {
        return Some(auxiliary_reason("mtp"));
    }
    if tokens
        .iter()
        .any(|token| token.contains("adapter") || *token == "lora")
    {
        return Some(auxiliary_reason("adapter"));
    }
    if is_split_shard(&file_name) {
        return Some(
            "This is one shard of a split model. Download a supported single-file GGUF instead."
                .to_string(),
        );
    }
    None
}

fn auxiliary_reason(kind: &str) -> String {
    let label = match kind {
        "mtp" | "draft" => "draft weights",
        "ngram" => "n-gram cache",
        "projector" | "projectors" => "projector file",
        _ => "adapter weights",
    };
    format!("This GGUF contains auxiliary {label}, not a standalone chat model.")
}

pub fn is_loadable_model_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("gguf"))
        .unwrap_or(false)
        && unsupported_model_reason(path).is_none()
}

fn is_split_shard(file_name: &str) -> bool {
    if file_name.contains("-of-") || file_name.contains("_of_") {
        return true;
    }
    file_name
        .split(['-', '_', '.'])
        .any(|part| part.starts_with("part") && part[4..].chars().all(|c| c.is_ascii_digit()))
}

pub fn is_model_file(path: &Path) -> bool {
    is_loadable_model_path(path)
}

#[cfg(test)]
#[path = "model_library_tests.rs"]
mod tests;
