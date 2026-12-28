//! FR-168-28／AC-168-39：`-p` 持續中斷時的最後一段文字與通知。

use std::fmt;

/// 續寫次數用完時由 `AgenticLoop::run` 回傳的錯誤。
/// `Display` 只顯示通知；最後一段文字由 CLI 的 `-p` text 輸出路徑取出印到
/// stdout，讓 json／stream-json／子代理只使用通知，不污染 stdout。
#[derive(Debug, Clone)]
pub struct InterruptedOutput {
    pub text: String,
    pub notice: String,
}

impl fmt::Display for InterruptedOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.notice)
    }
}

impl std::error::Error for InterruptedOutput {}
