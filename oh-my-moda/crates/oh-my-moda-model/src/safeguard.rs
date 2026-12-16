//! REQ-245：保險絲（safeguard）／密碼分析（cryptanalysis）標記偵測與自動模型切換。
//!
//! 當模型端點回應將訊息標記為密碼分析時，ommd 自動切換至替代模型
//! （Fable 5.2 → Fable 5.1、Opus 5.5 → Opus 5），僅適用於當次請求，
//! 下一輪恢復原始模型。切換決策僅基於端點回應的標記，不由 ommd 端
//! 自行判斷訊息內容（NFR-245-02）。

use anyhow::Error;

/// 從模型端點回應的錯誤中偵測保險絲／密碼分析標記。
///
/// 訊號來自端點回應本身（錯誤碼／回應欄位），never 由 ommd 端自行
/// 判斷訊息內容。此處以錯誤顯示字串（攜帶 response body 片段）是否
/// 攜帶 `cryptanalysis` 標記作為判斷依據，供 `generate_with_fallback`
/// 決定是否切換至替代模型。
pub fn is_safeguard_signal(err: &Error) -> bool {
    let text = format!("{err}");
    if text.to_ascii_lowercase().contains("cryptanalysis") {
        return true;
    }
    err.chain()
        .skip(1)
        .any(|cause| format!("{cause}").to_ascii_lowercase().contains("cryptanalysis"))
}

/// 替代模型對應表（REQ-245 FR-245-02）。
///
/// 僅記錄受保險絲限制需切換的模型對；其餘模型回傳 `None`（不切換）。
pub fn alternative_model(model: &str) -> Option<String> {
    match model {
        "Fable 5.2" => Some("Fable 5.1".to_string()),
        "Opus 5.5" => Some("Opus 5".to_string()),
        _ => None,
    }
}

/// 偵測保險絲／密碼分析標記並回傳應切換到的替代模型（REQ-245 FR-245-02）。
///
/// 回傳 `Some(target)` 表示端點回應標記訊息為密碼分析且 `model` 有對應替代模型；
/// 回傳 `None` 表示不切換（無標記，或無對應替代模型）。
/// 決策僅基於端點回應的標記，不由 ommd 端自行判斷訊息內容（NFR-245-02）。
pub fn detect_switch(err: &Error, model: &str) -> Option<String> {
    if is_safeguard_signal(err) {
        alternative_model(model)
    } else {
        None
    }
}

/// 切換通知，單行、無 ANSI、不含機密（FR-245-04 日誌；不洩漏使用者訊息內容）。
pub fn format_switch_notice(from: &str, to: &str) -> String {
    format!("notice: model-safeguard-switch from={from} to={to}")
}

#[cfg(test)]
mod tests;
