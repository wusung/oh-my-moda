//! 內建 CLI 命令名稱：模型誤以 `Skill` 呼叫時，提示改由使用者執行。

/// 依字母序；含 ommd 的斜線命令，以及 Claude Code 有而 ommd 尚無的 `compact`。
const BUILTIN: &[&str] = &[
    "agent",
    "autocompact",
    "clear",
    "code-review",
    "compact",
    "config",
    "context",
    "copy",
    "cost",
    "debug",
    "exit",
    "goal",
    "help",
    "keybindings",
    "login",
    "logout",
    "mcp",
    "model",
    "output-style",
    "permission-mode",
    "permissions",
    "plan",
    "quit",
    "recap",
    "resume",
    "review",
    "run",
    "skill",
    "skill-doctor",
    "stats",
    "statusline",
    "teleport",
    "usage",
    "usage-credits",
];

pub(super) fn is_builtin(name: &str) -> bool {
    BUILTIN.binary_search(&name).is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn list_is_sorted_for_binary_search() {
        assert!(super::BUILTIN.is_sorted());
    }
}
