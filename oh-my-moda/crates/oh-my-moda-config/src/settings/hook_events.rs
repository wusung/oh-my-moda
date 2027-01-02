//! hook 事件清單與不支援事件的警告（D-201）。
//!
//! 事件不支援或名稱不明時，底下的 hook 都不會執行；沒有警告的話，使用者會以為檢查有效。
//! 要逐檔檢查：各層合併後就不知道 hook 來自哪個檔。只警告，不影響同檔其他設定。
use super::HooksSettings;
use std::path::Path;

/// ommd 會觸發的事件與說明（`ommd hooks` 也用這份）；一行一筆、依字母序。
/// 支援新事件時，把名稱從 [`UNSUPPORTED`] 移到這裡。
#[rustfmt::skip]
pub const SUPPORTED: &[(&str, &str)] = &[
    ("Interrupt", "進行中的 turn 被中斷時觸發；payload source 為 user/session/system，matcher 可限定 source（僅 Allow，hook 失敗不阻斷也不恢復中斷；FR-109-07）。"),
    ("PermissionDenied", "auto 模式的權限分類器拒絕工具呼叫時觸發；matcher 可限定工具名稱（retry: true 告訴模型可再試；不撤銷拒絕；輸出與結束碼忽略）。"),
    ("PermissionRequest", "即將詢問使用者，或 `-p` 因無人回答而即將拒絕時觸發；matcher 可限定工具名稱（decision 為 allow/deny，可附 updatedInput；輸入無 tool_use_id）。"),
    ("PostToolBatch", "一批工具呼叫全部有結果後、下一個模型請求前觸發一次（tool_calls 列每筆的 tool_name、tool_input、tool_use_id、tool_response；可用 additionalContext 或 block，結束碼 2 亦擋下下一個請求）。"),
    ("PostToolUse", "工具成功後觸發；matcher 可限定工具名稱（可用 additionalContext 或 block 把說明送給模型，continue: false 結束回合；工具已執行，無法撤銷）。"),
    ("PostToolUseFailure", "工具執行失敗後觸發；matcher 可限定工具名稱（可用 additionalContext 或 block 把說明送給模型）。"),
    ("PreCompact", "壓縮對話之前觸發；matcher 可限定 trigger（manual／auto）（可用 block 或 exit 2 擋下壓縮，純文字會加入摘要指示；失敗預設照常壓縮，設 \"onFailure\": \"block\" 時擋下）。"),
    ("PreToolUse", "工具執行前觸發；matcher 可限定工具名稱（決策為 allow/ask/deny，可用 updatedInput 改寫參數；exit 2 或 deny 會阻擋，ask 強制詢問；hook 失敗預設不阻擋，設 \"onFailure\": \"block\" 時阻擋）。"),
    ("SessionEnd", "會話結束時觸發；matcher 可限定原因 clear、resume、prompt_input_exit、other（無法擋下結束，輸出不採用；預設最多 1.5 秒，可用 timeout 提高，上限 60 秒）。"),
    ("SessionStart", "會話開始時觸發；matcher 可限定來源 startup、resume、clear、fork（只接受 command hook；純文字與 additionalContext 送給模型，無法擋下會話）。"),
    ("Stop", "回合結束時觸發；不適用 matcher（可要求繼續對話或結束回合，失敗只印警告並允許）。"),
    ("StopFailure", "回合因 API 錯誤結束時觸發（取代 Stop；涵蓋非 HTTP、串流中斷、子代理錯誤）；matcher 可限定錯誤類型（輸出與結束碼忽略，terminalSequence 除外；-p 等 hook 執行完才結束行程）。"),
    ("SubagentStart", "子代理啟動或恢復時觸發；matcher 可限定代理類型（只能加上下文，不能阻擋；結束碼 2 只把 stderr 顯示給使用者，子代理照常啟動）。"),
    ("SubagentStop", "子代理結束回答時觸發；matcher 可限定代理類型（可要求子代理繼續或結束，失敗只印警告並允許）。"),
    ("UserPromptExpansion", "使用者輸入的 skill、自訂命令（slash_command）或 MCP prompt（mcp_prompt）展開前觸發（可阻擋展開或加上下文；command_args 保留原空白）。"),
    ("UserPromptSubmit", "使用者的訊息送給模型之前觸發；不適用 matcher（可用 block 或 exit 2 擋下、continue: false 停止，或以 additionalContext、純文字附加內容，以 sessionTitle 命名會話；預設逾時 30 秒，逾時或失敗預設放行，設 \"onFailure\": \"block\" 時阻擋）。"),
];

/// Claude Code 有、ommd 不會觸發的事件；一行一筆、依字母序。
/// 來源：<https://code.claude.com/docs/en/hooks>（2026-12-23，共 35 個事件）。
const UNSUPPORTED: &[&str] = &[
    "ConfigChange",
    "CwdChanged",
    "DirectoryAdded",
    "Elicitation",
    "ElicitationResult",
    "FileChanged",
    "InstructionsLoaded",
    "MessageDisplay",
    "Notification",
    "PostCompact",
    "PostModelSwitch",
    "PreModelSwitch",
    "PreSkillShellCommand",
    "Setup",
    "TaskCompleted",
    "TaskCreated",
    "TeammateIdle",
    "UserPromptExpansion",
    "WorktreeCreate",
    "WorktreeRemove",
];

/// 顯示名稱的字元上限；最長的事件名稱是 20 個字元。
const MAX_NAME: usize = 64;

/// ommd 是否會觸發這個事件；名稱須完全相同（區分大小寫）。
pub fn is_supported(event: &str) -> bool {
    SUPPORTED.iter().any(|(name, _)| *name == event)
}

/// Claude Code 的事件名稱（ommd 支援與不支援的都算）；名稱須完全相同。不認得的名稱是不明事件。
pub fn is_known(event: &str) -> bool {
    is_supported(event) || UNSUPPORTED.contains(&event)
}

/// 單一設定檔中不會執行的事件，每個事件一行，依名稱排序。底下沒有 hook 的事件不警告。
///
/// `hooks` 須為該檔實際載入的內容，未載入的 hook 不計入數量。
pub(super) fn unsupported_warnings(path: &Path, hooks: &HooksSettings) -> Vec<String> {
    // 專案層的候選路徑是相對路徑；訊息要顯示完整路徑。
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut events: Vec<(&String, usize)> = hooks
        .hooks
        .iter()
        .map(|(event, groups)| (event, groups.iter().map(|g| g.hooks.len()).sum()))
        .filter(|(event, count)| *count > 0 && !is_supported(event))
        .collect();
    events.sort();
    events
        .into_iter()
        .map(|(event, count)| {
            let (reason, hint) = if UNSUPPORTED.contains(&event.as_str()) {
                ("ommd does not support this event", String::new())
            } else {
                let hint = similar(event).map(|name| format!(" Did you mean \"{name}\"?")).unwrap_or_default();
                ("unknown hook event (possible typo)", hint)
            };
            let name = display_name(event);
            format!("{}: hooks.{name}: {reason}; its hooks will not run ({count} hook(s)).{hint}", path.display())
        })
        .collect()
}

/// 只有大小寫、前後空白或看不見的字元不同的正確名稱。
pub fn similar(event: &str) -> Option<&'static str> {
    let shown = display_name(event);
    let known = SUPPORTED.iter().map(|(name, _)| *name).chain(UNSUPPORTED.iter().copied());
    known.into_iter().find(|name| name.eq_ignore_ascii_case(shown.trim()))
}

/// 可安全顯示的事件名稱：移除控制、雙向與看不見的字元，並限制長度。
/// 名稱來自設定檔（可能是不受信任的專案），不得改寫終端機畫面。
pub fn display_name(event: &str) -> String {
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}')
    };
    let mut chars = event.chars().filter(|c| !hidden(*c));
    let mut name: String = chars.by_ref().take(MAX_NAME).collect();
    if chars.next().is_some() {
        name.push_str("...");
    }
    name
}

#[cfg(test)]
mod tests;
