use super::{list_models, unsupported_model_reason};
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
    assert!(models[0].can_load);

    let mtp = root.join("MTP");
    fs::create_dir_all(&mtp).unwrap();
    fs::write(mtp.join("mtp-chat.gguf"), b"draft").unwrap();
    let models = list_models(root.to_string_lossy().into_owned()).unwrap();
    let auxiliary = models
        .iter()
        .find(|model| model.name == "mtp-chat.gguf")
        .unwrap();
    assert!(!auxiliary.can_load);
    assert!(auxiliary
        .unsupported_reason
        .as_deref()
        .unwrap()
        .contains("MTP"));
    fs::remove_dir_all(root).unwrap();
}
