//! SA-202：Agent loop 對齊（REQ-202）端對端驗收（以 echo mock 執行，不碰真實網路）。
//!
//! AC-202-01：`OMD_DEBUG=1 ommd -p "hi"` 的 stderr 印出註冊工具名稱清單，
//! 且該清單不得出現未註冊的幻覺名稱（舊事實：multi_tool_parallel 從未註冊）。
//! AC-202-05／06 的超限中止語義於 crates/oh-my-moda-agent/src/loop_/tests.rs
//! 單元層詳驗（含進度摘要），此處僅做印路徑冒煙。

use assert_cmd::Command;
use predicates::prelude::*;
mod common;

#[test]
fn ac202_01_debug_prints_registered_tools_to_stderr_in_print_mode() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.env("OMMD_DEBUG", "1")
        .args(["-p", "hi"])
        .assert()
        .success()
        .stderr(predicate::str::contains("ommd: tools: ["))
        .stderr(predicate::str::contains("multi_tool_parallel").not());
}
