//! 免權限工具的呼叫為什麼仍要核准：會造成的損失（REQ-189 FR-189-26，D-249），或會放寬的範圍（FR-189-04，D-095）。

/// 使用者核准的是這一份內容；執行時的情況不同，核准就不適用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loss {
    /// 核准畫面與拒絕訊息中的說明。
    pub text: String,
    /// 完整的內容，只用來比較：數量相同但對象不同，也是不同的損失。
    pub detail: String,
    /// 每次都要由使用者核准；allow 規則、hook、bypassPermissions 與 `--permission-prompts auto` 都不能免除。
    pub always_ask: bool,
}
