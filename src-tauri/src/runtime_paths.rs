use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn default_model_directory(documents: &Path) -> PathBuf {
    documents.join("Silo").join("Models")
}

pub fn find_runtime_server(roots: &[PathBuf], executable: &str) -> Result<Option<PathBuf>, String> {
    let mut pending = roots.to_vec();
    while let Some(directory) = pending.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        };
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            if entry
                .file_type()
                .map_err(|error| error.to_string())?
                .is_dir()
            {
                pending.push(path);
            } else if path.file_name().and_then(|name| name.to_str()) == Some(executable) {
                return Ok(Some(path));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::{default_model_directory, find_runtime_server};
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn default_models_live_under_user_documents() {
        assert_eq!(
            default_model_directory(std::path::Path::new("Documents")),
            std::path::PathBuf::from("Documents")
                .join("Silo")
                .join("Models")
        );
    }

    #[test]
    fn finds_bundled_runtime_below_resource_directory() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("silo-runtime-test-{unique}"));
        let nested = root.join("llama-runtime").join("bin");
        fs::create_dir_all(&nested).unwrap();
        let server = nested.join("llama-server.exe");
        fs::write(&server, b"runtime").unwrap();

        assert_eq!(
            find_runtime_server(&[root.clone()], "llama-server.exe").unwrap(),
            Some(server)
        );
        fs::remove_dir_all(root).unwrap();
    }
}
