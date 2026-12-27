use super::describe_server_exit;

#[test]
fn access_violation_message_suggests_checking_for_auxiliary_mtp_weights() {
    let message = describe_server_exit(Some(0xC0000005u32 as i32));
    if cfg!(target_os = "windows") {
        assert!(message.contains("MTP draft weights"));
        assert!(message.contains("complete chat model"));
    } else {
        assert!(message.contains("exited with status"));
    }
}
