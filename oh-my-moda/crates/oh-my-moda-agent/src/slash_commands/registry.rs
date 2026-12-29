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
    /// 維持現況：由 `-p` 既有的個別攔截處理，沒有攔截的原文送模型（種類由 SA-318 填）。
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

use PrintKind::{Compact, ForegroundReview, Unchanged};

/// 全部斜線指令，依字母序。
pub const COMMANDS: &[SlashCommand] = &[
    cmd("/agent", Unchanged),
    cmd("/autocompact", Unchanged),
    cmd("/clear", Unchanged),
    cmd("/code-review", ForegroundReview),
    cmd("/compact", Compact),
    cmd("/config", Unchanged),
    cmd("/context", Unchanged),
    cmd("/copy", Unchanged),
    cmd("/cost", Unchanged),
    cmd("/debug", Unchanged),
    cmd("/exit", Unchanged),
    cmd("/goal", Unchanged),
    cmd("/help", Unchanged),
    cmd("/keybindings", Unchanged),
    cmd("/login", Unchanged),
    cmd("/logout", Unchanged),
    cmd("/mcp", Unchanged),
    cmd("/model", Unchanged),
    cmd("/new", Unchanged),
    cmd("/output-style", Unchanged),
    cmd("/permission-mode", Unchanged),
    cmd("/permissions", Unchanged),
    cmd("/plan", Unchanged),
    cmd("/quit", Unchanged),
    cmd("/recap", Unchanged),
    cmd("/reset", Unchanged),
    cmd("/resume", Unchanged),
    cmd("/review", ForegroundReview),
    cmd("/run", Unchanged),
    cmd("/skill", Unchanged),
    cmd("/skill-doctor", Unchanged),
    cmd("/stats", Unchanged),
    cmd("/statusline", Unchanged),
    cmd("/tasks", Unchanged),
    cmd("/teleport", Unchanged),
    cmd("/usage", Unchanged),
    cmd("/usage-credits", Unchanged),
];

/// 依名稱（含 `/`，大小寫須相符）查表。
pub fn find(name: &str) -> Option<&'static SlashCommand> {
    COMMANDS.iter().find(|c| c.name == name)
}

/// 從 prompt 判定指令（FR-296-01）：第一個字元是 `/`，名稱取到第一個空白或換行為止。
pub fn from_prompt(prompt: &str) -> Option<&'static SlashCommand> {
    find(prompt.split(char::is_whitespace).next()?)
}

#[cfg(test)]
mod tests;
