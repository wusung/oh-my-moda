//! REQ-016 FR-016-06：`--print "/debug"` 本地顯示偵錯模式狀態（是否啟用、類別過濾器、
//! 輸出位置），不送模型；互動模式的 `/debug` 走 slash command 清單，輸出相同。

/// prompt 去頭尾空白後為 `/debug` 時回傳狀態文字。
pub(super) fn answer(prompt: &str) -> Option<String> {
    (prompt.trim() == "/debug").then(|| oh_my_moda_config::debug::status())
}
