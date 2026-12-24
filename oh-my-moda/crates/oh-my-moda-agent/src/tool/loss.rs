//! 工具呼叫會造成的損失，核准之前告訴使用者（REQ-189 FR-189-26，D-249）。

/// 使用者核准的是這一份內容；執行時的情況不同，核准就不適用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loss {
    /// 核准畫面與拒絕訊息中的說明。
    pub text: String,
    /// 完整的內容，只用來比較：數量相同但對象不同，也是不同的損失。
    pub detail: String,
}
