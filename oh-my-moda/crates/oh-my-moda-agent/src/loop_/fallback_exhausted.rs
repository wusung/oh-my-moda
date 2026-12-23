//! 備援模型鏈全部失敗的錯誤（REQ-174）。

/// `Display` 列出試過的模型與狀態，不含回應本文。刻意不以 `source` 提供 `last`：
/// 依型別或文字分類錯誤的呼叫端結果不變，只有互動畫面（[`crate::api_error`]）取用。
#[derive(Debug)]
pub struct FallbackExhausted {
    pub(crate) message: String,
    pub(crate) tried: Vec<String>,
    /// 最後一個模型的錯誤。
    pub(crate) last: Option<anyhow::Error>,
}

impl FallbackExhausted {
    /// `failures`：（模型, 失敗類別）。
    pub(super) fn new(failures: &[(String, String)], last: Option<anyhow::Error>) -> Self {
        let summary = failures.iter().map(|(n, c)| format!("{n}: {c}")).collect::<Vec<_>>().join(", ");
        Self {
            message: format!("all fallback models exhausted ({summary})"),
            tried: failures.iter().map(|(name, _)| name.clone()).collect(),
            last,
        }
    }
}

impl std::fmt::Display for FallbackExhausted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FallbackExhausted {}
