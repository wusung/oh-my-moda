//! FR-021-08：裸模式系統提示只含代理內文（沒有時為身分句）、CWD、Date，再疊加 `--append-system-prompt`；
//! 不加 scratchpad、輸出風格、工具使用指引、環境區塊等其他段落。

use super::system_prompt_parts::SystemPromptParts;
use super::Agent;
use chrono::Local;

pub(super) fn parts(agent: &Agent) -> SystemPromptParts {
    let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| ".".to_string());
    let date = Local::now().format("%Y-%m-%d").to_string();
    // FR-021-04／REQ-015：自動探索的 CLAUDE.md／AGENTS.md 不載入；指示檔位於 before 與 after 之間，
    // 只疊加 --add-dir 明確指定的指令檔內容。
    // D-345：`--agent` 選的代理，內文取代身分句。
    let identity = agent.replacement_prompt().unwrap_or_else(|| "You are ommd, an AI assistant running in the terminal.".to_string());
    let before = vec![identity, format!("CWD: {}", cwd), format!("Date: {}", date)];
    let after = agent.system_prompt_append.iter().cloned().collect();
    SystemPromptParts { before, after, reminder: None }
}
