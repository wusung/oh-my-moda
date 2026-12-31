//! 斜線指令判定表（REQ-296 NFR-296-02）：互動模式與 `-p` 共用的唯一名稱清單。
//!
//! 新增指令：在 [`COMMANDS`] 依字母序加一行。沒有列在這裡的名稱，互動模式一律回
//! `Unknown command`。

/// `-p` 收到這個指令時的處理方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintKind {
    /// 前景執行程式碼審查，不呼叫主模型（REQ-276 FR-276-11）。
    ForegroundReview,
    /// 手動壓縮對話（REQ-310 FR-310-03）：由 `-p` 的 `print_compact` 處理。
    Compact,
    /// 在 `-p` 下在本機執行、不送模型（REQ-296 FR-296-02）。
    Local,
    /// 在 `-p` 下在本機執行，但要等 MCP 登記之後。
    LocalSession,
    /// 在 `-p` 下不可用：印「不可用」，不執行，也不送模型（REQ-296 FR-296-03）。
    Unavailable,
    /// 維持現況：由 `-p` 既有的個別攔截處理，沒有攔截的原文送模型。
    Unchanged,
}

/// 一個斜線指令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlashCommand {
    /// 含開頭的 `/`。
    pub name: &'static str,
    pub print: PrintKind,
}

const fn cmd(name: &'static str, print: PrintKind) -> SlashCommand {
    SlashCommand { name, print }
}

pub mod unsupported;

use PrintKind::{Compact, ForegroundReview, Local, LocalSession, Unavailable, Unchanged};

/// 全部斜線指令，依字母序。
pub const COMMANDS: &[SlashCommand] = &[
    cmd("/agent", Unavailable),
    cmd("/autocompact", Local),
    cmd("/clear", Local),
    cmd("/code-review", ForegroundReview),
    cmd("/compact", Compact),
    cmd("/config", Unavailable),
    cmd("/context", LocalSession),
    cmd("/copy", Unavailable),
    cmd("/cost", Local),
    cmd("/debug", Local),
    cmd("/exit", Unavailable),
    cmd("/goal", Local),
    cmd("/help", Unavailable),
    cmd("/keybindings", Unavailable),
    cmd("/login", Unavailable),
    cmd("/logout", Unavailable),
    cmd("/mcp", LocalSession),
    cmd("/model", Unavailable),
    cmd("/new", Local),
    cmd("/output-style", Local),
    cmd("/permission-mode", Unavailable),
    cmd("/permissions", Unavailable),
    cmd("/plan", Unavailable),
    cmd("/quit", Unavailable),
    cmd("/recap", Local),
    cmd("/reset", Local),
    cmd("/resume", Unavailable),
    cmd("/review", ForegroundReview),
    cmd("/run", Unavailable),
    cmd("/skill", Unavailable),
    cmd("/skill-doctor", Unavailable),
    cmd("/stats", Local),
    cmd("/status", Unavailable),
    cmd("/statusline", Unavailable),
    cmd("/tasks", Unavailable),
    cmd("/teleport", Unavailable),
    cmd("/usage", Local),
    cmd("/usage-credits", Unavailable),
];

/// 依名稱（含 `/`，大小寫須相符）查表。
pub fn find(name: &str) -> Option<&'static SlashCommand> {
    COMMANDS.iter().find(|c| c.name == name)
}

/// 從 prompt 取出指令名稱（到第一個空白或換行為止），不做大小寫或內建判斷。
pub fn prompt_name(prompt: &str) -> Option<&str> {
    prompt.split(char::is_whitespace).next()
}

/// 從 prompt 判定指令（FR-296-01）：第一個字元是 `/`，名稱取到第一個空白或換行為止。
pub fn from_prompt(prompt: &str) -> Option<&'static SlashCommand> {
    prompt_name(prompt).and_then(find)
}

/// `-p` 是否在本機回答這個 prompt、不送給模型。`/goal <條件>` 要送給模型，不算。
pub fn answers_locally(prompt: &str) -> bool {
    from_prompt(prompt)
        .is_some_and(|c| c.print == PrintKind::Local && (c.name != "/goal" || prompt[c.name.len()..].trim().is_empty()))
}

/// `-p` 沒有設定模型時，是否仍可在本機執行：`LocalSession` 指令不需模型（NFR-296-01）。
pub fn is_local_session(prompt: &str) -> bool {
    from_prompt(prompt).is_some_and(|c| c.print == PrintKind::LocalSession)
}

#[cfg(test)]
mod tests;
