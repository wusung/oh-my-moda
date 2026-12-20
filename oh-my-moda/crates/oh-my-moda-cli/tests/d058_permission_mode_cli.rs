//! D-058：`--permission-mode` 接受 Claude Code camelCase 值；不合法值的錯誤訊息列出合法值。
//! clap 依序解析參數，`--permission-mode` 的值在 `--version` 提早結束前即經 value_parser 驗證。

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn permission_mode_bypass_permissions_accepted() {
    for v in ["default", "acceptEdits", "plan", "bypassPermissions", "dontAsk", "auto", "manual"] {
        Command::cargo_bin("ommd")
            .unwrap()
            .args(["--permission-mode", v, "--version"])
            .assert()
            .success();
    }
}

#[test]
fn permission_mode_invalid_lists_valid_values() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["--permission-mode", "yolo", "--version"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("'bypassPermissions'").and(predicate::str::contains("'acceptEdits'")));
}
