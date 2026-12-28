use super::{
    has_loadable_model_metadata, quantization, sha256_oid, validate_repo_id, HubModel, RepoSibling,
};

#[test]
fn recognizes_common_quantization_names() {
    assert_eq!(quantization("model-Q4_K_M.gguf"), "Q4_K_M");
    assert_eq!(quantization("model-IQ4_XS.gguf"), "IQ4_XS");
    assert_eq!(quantization("model-f16.gguf"), "Other");
}

#[test]
fn rejects_repo_ids_that_could_escape_the_hub_path() {
    assert!(validate_repo_id("owner/model-name").is_ok());
    assert!(validate_repo_id("../model").is_err());
    assert!(validate_repo_id("owner/model/extra").is_err());
}

#[test]
fn only_accepts_sha256_lfs_object_ids() {
    let hash = "a".repeat(64);
    assert_eq!(sha256_oid(&hash), Some(hash));
    assert_eq!(sha256_oid("a".repeat(40).as_str()), None);
}

#[test]
fn repository_search_metadata_filters_auxiliary_only_repositories() {
    let auxiliary_only = HubModel {
        id: "owner/model".to_string(),
        downloads: 0,
        likes: 0,
        siblings: Some(vec![RepoSibling {
            rfilename: "MTP/mtp-model.gguf".to_string(),
        }]),
    };
    assert!(!has_loadable_model_metadata(&auxiliary_only));

    let standalone = HubModel {
        id: "owner/model".to_string(),
        downloads: 0,
        likes: 0,
        siblings: Some(vec![RepoSibling {
            rfilename: "tiny-chat-Q2_K.gguf".to_string(),
        }]),
    };
    assert!(has_loadable_model_metadata(&standalone));
}
