use super::health::HealthStatus;
use oh_my_moda_agent::prompt_text::is_terminal_control;

/// `/mcp` 單一伺服器頁面「Server message」列的顯示處理（REQ-122）。
/// 僅負責將伺服器提供的資料格式化為可安全於終端顯示的內容；
/// 不發起連線、不自動重試、不停用伺服器、不改變核准狀態。

/// 顯示長度上限（NFR-122-01：超過截斷並提示已截斷；具體上限為實作細節）。
const SERVER_MESSAGE_MAX_CHARS: usize = 1000;

/// 終端安全處理：去除換行、Tab 與所有終端控制字元（C0、DEL、C1、雙向控制；D-091），
/// 避免伺服器錯誤訊息藉終端控制序列惡意執行（FR-122-06）。
pub(crate) fn sanitize_terminal(s: &str) -> String {
    s.chars().filter(|c| !matches!(c, '\n' | '\t') && !is_terminal_control(*c)).collect()
}

/// 超過上限則截斷並提示；否則原樣回傳。
pub(crate) fn truncate_message(s: &str) -> String {
    if s.chars().count() <= SERVER_MESSAGE_MAX_CHARS {
        return s.to_string();
    }
    let kept: String = s.chars().take(SERVER_MESSAGE_MAX_CHARS).collect();
    format!("{kept}…（已截斷，超過 {SERVER_MESSAGE_MAX_CHARS} 字元）")
}

/// 將伺服器回傳的錯誤訊息處理為可安全在終端顯示的單行內容。
pub(crate) fn format_server_message(message: &str) -> String {
    truncate_message(&sanitize_terminal(message))
}

/// 將健康檢查結果轉為顯示用的（健檢行文字，可選的 Server message 內容）。
/// Server message 僅於 JSON-RPC 錯誤時產生，其餘情況為空狀態（不殘留舊訊息）。
pub(crate) fn render_health(health: &HealthStatus) -> (String, Option<String>) {
    match health {
        HealthStatus::Ok => ("可達".to_string(), None),
        // 原因可能含 stdio 伺服器的 stderr 與伺服器回傳的文字：與 Server message 相同，去除控制字元並截斷（FR-122-06）。
        HealthStatus::Unreachable(reason) => (format!("不可達（{}）", format_server_message(reason)), None),
        HealthStatus::JsonRpcError { code, message } => (
            format!("不可達（JSON-RPC 錯誤 {code}）"),
            Some(format_server_message(message)),
        ),
        // D-315：401／403 的狀態說明與 JSON-RPC 錯誤碼同列，Server message 與 JsonRpcError 相同處理。
        HealthStatus::Denied { reason, code, message } => (
            format!("不可達（{}；JSON-RPC 錯誤 {code}）", format_server_message(reason)),
            Some(format_server_message(message)),
        ),
    }
}

#[cfg(test)]
mod tests;
