//! Stop / SubagentStop / UserPromptSubmit hook 的腳本遺失判定（SA-348 / FR-311-14）。
//!
//! 腳本檔不存在時，`python3 x.py`、`sh x.sh` 等會以 exit 2 結束。ommd 不該把這當成
//! 「要停」而擋下，應與 `Exited` 相同處理：印警告並繼續下一個 hook。

/// 全部成立才回 `true`：
/// - 事件為 `Stop` 或 `SubagentStop`（不論來源），或 `UserPromptSubmit` 且 `from_plugin`。
///   其他事件一律 `false`，包括 `PreToolUse`。
/// - `stdout` 去除空白後是空的。
/// - `stderr` 含 `No such file` 或 `can't open`（區分大小寫，照條文）。
pub(super) fn is_missing_script(event: &str, from_plugin: bool, stdout: &str, stderr: &str) -> bool {
    let event_ok = match event {
        "Stop" | "SubagentStop" => true,
        "UserPromptSubmit" => from_plugin,
        _ => false,
    };
    let stdout_empty = stdout.trim().is_empty();
    let stderr_missing = stderr.contains("No such file") || stderr.contains("can't open");
    event_ok && stdout_empty && stderr_missing
}

#[cfg(test)]
mod tests;
