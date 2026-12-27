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
                if !name.starts_with("mmproj-") {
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

pub fn is_model_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("gguf"))
        .unwrap_or(false)
}

#[cfg(test)]
#[path = "model_library_tests.rs"]
mod tests;
