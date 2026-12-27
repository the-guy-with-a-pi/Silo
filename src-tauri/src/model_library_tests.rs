use super::list_models;
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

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
    fs::remove_dir_all(root).unwrap();
}
