//! 顯示、複製、通知偏好設定鍵（REQ-338：FR-338-01、04、05、06）。
//! 這些鍵為 Claude Code settings-reference 的**頂層鍵**（非巢狀區段），ommd 本輪僅做**讀取與型別驗證**，不新增任何對應功能（PM 裁決 OQ-1）。
//! 型別正確時接受；型別錯誤時依 REQ-011 從 `from_file` 的鍵級降級處理（該鍵退回預設、不 fail-closed、不使整個 settings 檔失效）。
//! 未實作的鍵不報錯、不生效，全部列於下方 `NOT_APPLICABLE`；`/config` 不得顯示未實作的鍵。
//!
//! 鍵與型別（來源：官方 settings-reference，2026-12-25）：
//! - autoScrollEnabled：bool（預設 true）
//! - wheelScrollAccelerationEnabled：bool（預設 true）
//! - syntaxHighlightingDisabled：bool（預設 false）
//! - maxProseWidth：u64（最小 40，CC v2.1.282+）
//! - emojiCompletionEnabled：bool（預設 true）
//! - terminalProgressBarEnabled：bool（預設 true）
//! - terminalTitleFromRename：bool（預設 true）
//! - footerLinksRegexes：Vec<String>（正則陣列）
//! - prStatusFooterEnabled：bool（預設 true）
//! - awaySummaryEnabled：bool（預設 true）
//! - copyOnSelect：bool（預設 true）
//! - copyFullResponse：bool（預設 false）
//! - diffTool：String（預設 "auto"）
//! - externalEditorContext：bool（預設 false）
//! - spellcheck：object（enabled / checker / language / color）
//! - showNotificationPreviews：bool（預設 true，逐步推出）
//! - inputNeededNotifEnabled：bool（Remote Control 限定，ommd 不適用）

/// 未實作鍵的清單：鍵名（settings.json 的 JSON 鍵） → 列為不適用的理由。
/// 依字母序排列；本輪皆因「ommd 未實作對應功能，僅做讀取與驗證（REQ-338 FR-338-05）」
/// 或「Remote Control 限定，ommd 無此功能（REQ-338 不在範圍）」而不生效。
pub const NOT_APPLICABLE: &[(&str, &str)] = &[
    ("autoScrollEnabled", "ommd 未實作自動捲動行為，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("awaySummaryEnabled", "ommd 未實作離開後會話摘要，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("copyFullResponse", "ommd 未實作 `/copy` 直接複製完整回應，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("copyOnSelect", "ommd 未實作選取自動複製，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("diffTool", "ommd 未實作外部編輯器 diff，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("emojiCompletionEnabled", "ommd 未實作 emoji 建議，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("externalEditorContext", "ommd 未實作外部編輯器內容，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("footerLinksRegexes", "ommd 未實作 footer 徽章，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("inputNeededNotifEnabled", "Remote Control 限定鍵，ommd 無 Remote Control（REQ-338 不在範圍）"),
    ("maxProseWidth", "ommd 未實作回應寬度限制，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("prStatusFooterEnabled", "ommd 未實作 footer PR／MR 徽章，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("showNotificationPreviews", "ommd 未實作桌面通知預覽，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("spellcheck", "ommd 未實作拼字檢查，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("syntaxHighlightingDisabled", "ommd 未實作語法高亮開關，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("terminalProgressBarEnabled", "ommd 未實作終端機進度列，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("terminalTitleFromRename", "ommd 未實作終端機標題重命名，僅讀取與驗證（REQ-338 FR-338-05）"),
    ("wheelScrollAccelerationEnabled", "ommd 未實作滾輪加速，僅讀取與驗證（REQ-338 FR-338-05）"),
];
