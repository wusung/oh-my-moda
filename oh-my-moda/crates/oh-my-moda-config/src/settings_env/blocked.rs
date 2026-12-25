//! 任何設定檔都不能設的變數（REQ-297 FR-297-06）。
//!
//! 新增由 ommd 自己寫入、決定讀哪些設定，或決定是否信任的 `OMMD_*` 變數時，加在這裡。

/// ommd 自有的變數，省略 `OMMD_` 開頭；`OMD_` 舊名相同。一行一筆、依字母序。
const OMMD: &[&str] = &[
    "BG_ATTACH",
    "BG_RESPAWN",
    "BG_STORE",
    "BG_WORKER",
    "INTERRUPT_DIR",
    "MANAGED_SETTINGS_FILE",
    "NONINTERACTIVE",
    "RESTRICTED",
    "SCRATCHPAD_DIR",
    "SESSION_ID",
    "SETTINGS_FILE",
    "SETTING_SOURCES",
    "SKILL_DIR",
    "SKILL_NAME",
    "TRUST_WORKSPACE",
];

/// Claude Code 在每個設定檔都忽略的變數。一行一筆、依字母序。
/// 來源：<https://code.claude.com/docs/en/env-vars>「Variables Claude Code ignores in `env`」（2026-12-24）；
/// 另加 `DISABLE_DEFERRED_TOOL_RESUME`（REQ-169）、`RESUME_HINT_COMMAND`（REQ-170）。
const CLAUDE_CODE: &[&str] = &[
    "CLAUDE_CODE_ACCOUNT_UUID",
    "CLAUDE_CODE_ATTRIBUTION_PROJECT",
    "CLAUDE_CODE_DISABLE_DANGEROUS_RM_TIMEOUT",
    "CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME",
    "CLAUDE_CODE_DISABLE_INLINE_SHELL_RM_PROMPT",
    "CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT",
    "CLAUDE_CODE_DISABLE_POWERSHELL_CMD_RM_DENY",
    "CLAUDE_CODE_DISABLE_SUBSTITUTION_RM_PROMPT",
    "CLAUDE_CODE_DISABLE_ULTRAREVIEW_TRUST_CHECK",
    "CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR",
    "CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_PROJECT_DIR_NAME",
    "CLAUDE_CODE_REMOTE",
    "CLAUDE_CODE_RESTRICTED",
    "CLAUDE_CODE_RESUME_HINT_COMMAND",
    "CLAUDE_CODE_STRICT_INLINE_SHELL_RM_PROMPT",
    "CLAUDE_CODE_WARN_DISK_FREE_GIB",
    "CLAUDE_CODE_WARN_MEMORY_FREE_GIB",
];

/// managed 只能停用（`0`），不能啟用（REQ-114）。
const CODE_MODE: &str = "CLAUDE_CODE_EXPERIMENTAL_CODE_MODE";

pub(super) fn is_blocked(name: &str, layer: &str, value: &str) -> bool {
    let ommd = name.strip_prefix("OMMD_").or_else(|| name.strip_prefix("OMD_"));
    ommd.is_some_and(|rest| OMMD.contains(&rest))
        || CLAUDE_CODE.contains(&name)
        || (name == CODE_MODE && layer == "managed" && value != "0")
}
