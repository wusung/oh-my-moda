use super::*;

/// 逾時錯誤訊息應包含「timed out after N ms」（N = limit.as_millis()）。
#[tokio::test]
async fn timeout_message_includes_limit_ms() {
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg("sleep 5");
    let err = output_with_timeout(cmd, std::time::Duration::from_millis(1000))
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("timed out after 1000ms"),
        "unexpected timeout message: {msg}"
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
