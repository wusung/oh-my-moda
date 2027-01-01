//! `-p` 不存在的斜線命令：原文照送模型，並在開頭附 system-reminder，結束碼 0（SA-448）。
//!
//! 邊界：第 0 字元是 `/`，首段（到空白為止）非空且只含 ASCII 英數、`_`、`-`、`:`，
//! 且該字串不是檔案系統上存在的路徑；並排除內建命令、使用者技能/自訂命令、外掛命令、
//! MCP prompt（`/mcp__…`）與 `unsupported` 清單。`--disable-slash-commands` 時不加提醒。
//! `--safe-mode` 下不載入使用者技能/自訂命令，無法區分既存在與純不存在的命令，
//! 故不附提醒，維持原文送模型。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::is_user_defined;
use oh_my_moda_agent::slash_commands::registry::{self, unsupported, PrintKind};
use std::path::Path;

/// `-p` 收到看起來像斜線命令但不存在的 prompt 時，回傳 system-reminder 文字；否則
/// 回傳 `None`（交給既有流程送模型，`prompt_text` 不變）。
///
/// `disabled`：`--disable-slash-commands`。`safe_mode`：`--safe-mode`，下使用者技能不可用。
/// `prompt` 應為原文（raw_prompt），避免 initialPrompt 接在前面後認不出斜線命令。
pub(super) fn apply(
    prompt: &str,
    disabled: bool,
    safe_mode: bool,
    agent: &Agent,
) -> Option<String> {
    if disabled {
        return None;
    }
    let token = registry::prompt_name(prompt)?;
    if !token.starts_with('/') {
        return None;
    }
    let name = &token[1..];
    if name.is_empty() || !name.chars().all(is_known_name_char) {
        return None;
    }
    // 檔案系統上存在的路徑不是「不存在的斜線命令」。
    if Path::new(token).exists() {
        return None;
    }
    // 已存在的內建命令不附提醒。
    if registry::find(token).is_some()
        || unsupported::COMMANDS.contains(&token)
        || unsupported::SKILLS.contains(&token)
        || name.starts_with("mcp__")
    {
        return None;
    }
    // 與現有命令相近的變體（大小寫不同，或某個已存在命令是其前綴），不附提醒，
    // 讓現有流程處理（例如 /code-reviewx 與 /code-review、/USAGE 與 /usage）。
    // 僅檢查 registry::COMMANDS（已存在的內建命令）；unsupported 清單的命令現有
    // 行為即為「isn't available」，不納入前綴／大小寫寬鬆匹配，避免誤殺 /Init 等
    // 純不存在命令（交接單規定 /Init 應附提醒）。
    // `token` 含前導 `/`，比對時須使用不含 `/` 的 `name`，否則大小寫比對與前綴比對
    // 都會因前導 `/` 不匹配而失效（例如 /CODE-REVIEW 與 /code-review）。
    let name_up = name.to_ascii_uppercase();
    let near_existing = registry::COMMANDS.iter().any(|c| {
        // c.name 含前導 `/`，比對時須去掉，否則大小寫比對與前綴比對都會失效
        let cname = &c.name[1..];
        cname.to_ascii_uppercase() == name_up || name.starts_with(cname)
    });
    if near_existing {
        return None;
    }
    // 已存在的使用者技能或自訂命令不附提醒（不論 safe_mode）。大小寫不敏感
    // 比對，避免 /MYCMD 對應已存在的 /mycmd 時仍誤附提醒。
    if is_user_defined(agent, name) {
        return None;
    }
    let name_lower = name.to_ascii_lowercase();
    if name_lower != name && is_user_defined(agent, name_lower.as_str()) {
        return None;
    }
    Some(build_reminder(agent, safe_mode, token))
}

/// 在 `-p` 送模型前，若 `raw_prompt` 是不存在的斜線命令，將 system-reminder 預pend
/// 到 `prompt_text`（已接 initialPrompt）；否則 `prompt_text` 不變。`stream-json`
/// 與互動模式不改（呼叫端保證 output_format 非 stream-json 時才傳入）。
pub(super) fn handle(
    raw_prompt: &str,
    disabled: bool,
    safe_mode: bool,
    agent: &Agent,
    output_format: &str,
    prompt_text: &mut String,
) {
    if output_format == "stream-json" {
        return;
    }
    // --safe-mode 下不載入使用者技能/自訂命令（catalog 為空），無法區分既存在與
    // 純不存在的命令，故不附 system-reminder，維持原文送模型（與 SA-318 現有行為一致）。
    if safe_mode {
        return;
    }
    if let Some(reminder) = apply(raw_prompt, disabled, safe_mode, agent) {
        *prompt_text = format!("{reminder}\n\n{prompt_text}");
    }
}

/// 建立 system-reminder 文字。可用清單先列使用者可呼叫的技能／自訂命令（只排除
/// `user-invocable: false`），再列內建非 `Unavailable` 指令；`--safe-mode` 不列使用者技能。
fn build_reminder(agent: &Agent, safe_mode: bool, token: &str) -> String {
    let mut available: Vec<String> = Vec::new();
    // 使用者可呼叫的技能與自訂命令排在前面（--safe-mode 不列）。
    if !safe_mode {
        let catalog = agent.load_skill_catalog();
        for entry in catalog.entries() {
            if entry.user_invocable {
                available.push(format!("/{}", entry.name));
            }
        }
    }
    // 內建非 Unavailable 指令排在後面。
    for c in registry::COMMANDS {
        if c.print != PrintKind::Unavailable {
            available.push(c.name.to_string());
        }
    }
    let display: Vec<&str> = available.iter().take(5).map(|s| s.as_str()).collect();
    let total = available.len();
    let more = total.saturating_sub(display.len());
    let list = display.join(", ");
    let more_text = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    format!(
        "The user's message starts with the slash command {token}, but no command with that name is available in this session, so it did not run. Slash commands available in this session: {list}{more_text}. Treat the message as a plain request and do the task with the tools you have. If the task needs that command, tell the user it is not installed in this session. The user can add it as an organization plugin or a project skill. Do not give installation steps you are not sure of. Do not say the command ran."
    )
}

fn is_known_name_char(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'a'..='z' | '0'..='9' | '_' | '-' | ':')
}
