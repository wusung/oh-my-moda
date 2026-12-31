use super::*;

/// 逾時錯誤訊息應包含「timed out after N s」與上限秒數（N = limit.as_secs()）。
#[tokio::test]
async fn timeout_message_includes_limit_secs() {
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg("sleep 5");
    let err = output_with_timeout(cmd, std::time::Duration::from_secs(1))
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("timed out after 1s"),
        "unexpected timeout message: {msg}"
    );
    assert!(
        msg.contains("OMMD_BASH_TIMEOUT_SECS"),
        "missing env var hint: {msg}"
    );
}

/// G7：群組編號 0、1 不可送訊號，其餘可。純純量判斷，不實際發訊號。
#[test]
fn can_signal_group_rejects_zero_and_one() {
    assert!(!can_signal_group(0));
    assert!(!can_signal_group(1));
    assert!(can_signal_group(2));
    assert!(can_signal_group(12345));
}

#[cfg(target_os = "linux")]
mod descendants;
