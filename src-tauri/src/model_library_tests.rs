use super::{is_loadable_model_path, list_models, unsupported_model_reason};
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn identifies_mtp_draft_weights_by_name_or_folder() {
    assert!(unsupported_model_reason(Path::new("models/MTP/mtp-qwen.gguf")).is_some());
    assert!(unsupported_model_reason(Path::new("models/qwen-mtp-draft.gguf")).is_some());
    assert!(unsupported_model_reason(Path::new("models/qwen-instruct-Q4_K_M.gguf")).is_none());
}

#[test]
fn excludes_auxiliary_and_split_files_but_keeps_small_standalone_quants() {
    for path in [
        "models/mmproj-model.gguf",
        "models/model-00001-of-00002.gguf",
        "models/model-part1.gguf",
        "models/model-draft.gguf",
        "models/ngram/model.gguf",
        "models/model-ngram.gguf",
        "models/adapter-model.gguf",
    ] {
        assert!(!is_loadable_model_path(Path::new(path)), "{path}");
    }
    assert!(is_loadable_model_path(Path::new(
        "models/tiny-chat-Q2_K.gguf"
    )));
    assert!(is_loadable_model_path(Path::new(
        "models/flora-2b-Q4_K_M.gguf"
    )));
}

#[test]
fn model_scan_finds_nested_gguf_and_ignores_projectors() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("silo-model-test-{unique}"));
    let nested = root.join("nested");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("chat.gguf"), b"model").unwrap();
    fs::write(nested.join("mmproj-test.gguf"), b"projector").unwrap();

    let models = list_models(root.to_string_lossy().into_owned()).unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].name, "chat.gguf");

    let mtp = root.join("MTP");
    fs::create_dir_all(&mtp).unwrap();
    fs::write(mtp.join("mtp-chat.gguf"), b"draft").unwrap();
    let models = list_models(root.to_string_lossy().into_owned()).unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].name, "chat.gguf");
    fs::remove_dir_all(root).unwrap();
}
