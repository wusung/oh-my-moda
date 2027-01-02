//! REQ-221 AC-221-09：互動 `/logout [provider]`（對應 Claude Code `/logout`）。
//!
//! 刪除憑證庫中的憑證（未給 provider＝全部）；冪等。模型每次請求重新解析金鑰，
//! 故同一 session 之後的請求立即失效（除非設定檔或環境變數仍提供金鑰）。

use crate::auth::AuthManager;

/// 移除憑證：給 provider 時移除該提供者，不給時移除全部。
pub fn remove(provider: Option<&str>) -> anyhow::Result<usize> {
    AuthManager::new().and_then(|mut m| match provider {
        Some(p) => m.remove_provider(p),
        None => m.remove_all(),
    })
}

/// `/logout` 進入點。
pub fn handle(parts: &[&str]) -> String {
    let provider = parts.get(1).copied();
    let result = remove(provider);
    message(provider, result)
}

/// 依移除結果組訊息（可單元測試）。
pub fn message(provider: Option<&str>, result: anyhow::Result<usize>) -> String {
    match (result, provider) {
        (Err(e), _) => format!("登出失敗：{e}"),
        (Ok(0), _) => "已是登出狀態".to_string(),
        (Ok(_), Some(p)) => format!("已登出提供者 '{p}'；之後的請求需重新登入（/login）"),
        (Ok(_), None) => "已登出全部提供者；之後的請求需重新登入（/login）".to_string(),
    }
}

#[cfg(test)]
mod tests;
