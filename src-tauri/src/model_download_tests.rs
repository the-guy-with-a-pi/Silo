use super::paths::{download_url, safe_relative_path, verified_hash};
use crate::hf_store::HubFile;

#[test]
fn download_paths_stay_within_model_folder() {
    assert!(safe_relative_path("owner/model/Q4_K_M.gguf").is_ok());
    assert!(safe_relative_path("../outside.gguf").is_err());
    assert!(safe_relative_path("C:\\outside.gguf").is_err());
}

#[test]
fn hugging_face_path_segments_are_encoded_safely() {
    let url = download_url("owner/model", "nested/fine tune.gguf").unwrap();
    assert!(url
        .as_str()
        .contains("resolve/main/nested/fine%20tune.gguf"));
}

#[test]
fn downloads_require_sha256_metadata() {
    let file = HubFile {
        path: "model.gguf".to_string(),
        size_bytes: 42,
        quantization: "Q4_K_M".to_string(),
        sha256: None,
    };
    assert!(verified_hash(&file).is_err());
}
