//! 工具呼叫一律交給指定的本機核准者（REQ-047 FR-047-06～08、FR-047-11）。
//!
//! 給「提示來自別處」的會話使用，例如 `--remote-control`。設定了
//! [`AgenticLoop::local_approver`](crate::AgenticLoop::local_approver) 之後，權限閘門只能拒絕，不能放行：
//! allow 規則、權限模式與 hook 的 `allow` 都不能代替核准者。

use async_trait::async_trait;

/// 核准者的回答。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// 執行這一次。
    Approved,
    /// 不執行；內容是給模型的原因。
    Refused(String),
}

/// 回答工具呼叫的本機使用者。無法詢問時必須回傳 [`Verdict::Refused`]。
#[async_trait]
pub trait LocalApprover: Send + Sync {
    /// `tool` 是工具名稱（`Bash`、`Write`…）。`shown` 是實際會執行的內容，可直接印在終端機：
    /// 控制字元已改成可見的寫法，不可信的文字都有縮排。
    async fn ask(&self, tool: &str, shown: &str) -> Verdict;
}
