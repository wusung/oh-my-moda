//! `GIT_OPTIONAL_LOCKS` 注入（SA-333）：子程序看得到的值。

use super::set_unless;

/// 子程序印出 `GIT_OPTIONAL_LOCKS`；未設定時印出 `unset`。
async fn child_sees(already_set: bool) -> String {
    let mut cmd = tokio::process::Command::new("sh");
    cmd.arg("-c").arg(r#"printf %s "${GIT_OPTIONAL_LOCKS-unset}""#);
    // 不依賴測試行程的環境
    cmd.env_remove("GIT_OPTIONAL_LOCKS");
    set_unless(&mut cmd, already_set);
    let out = cmd.output().await.expect("sh should run");
    String::from_utf8(out.stdout).expect("utf-8 output")
}

#[tokio::test]
async fn unset_in_parent_is_set_to_zero_for_child() {
    assert_eq!(child_sees(false).await, "0");
}

#[tokio::test]
async fn existing_value_in_parent_is_not_overridden() {
    // 行程環境已有此變數時不設定；子程序沿用行程環境（測試不改行程環境）
    assert_eq!(child_sees(true).await, "unset");
}
