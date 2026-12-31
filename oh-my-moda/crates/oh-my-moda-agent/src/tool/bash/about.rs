//! 給模型的工具說明（REQ-320 FR-320-10）。
//!
//! 只依 shell 的種類決定，會話中不變，也不含路徑與版本，才不會使提示快取失效。

use oh_my_moda_config::bash_script::ShellKind;

const BASH: &str = "Executes a bash command. Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command. Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use bash only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management. Prefer absolute paths over cd. The user may not see command output, so put the results they need in your reply.";

const SH: &str = "Executes a shell command with POSIX sh, because bash is not available on this machine. Do not use bash syntax such as [[ ]], arrays or <( ). Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command. Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use this tool only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management. Prefer absolute paths over cd. The user may not see command output, so put the results they need in your reply.";

/// 可移入背景時（非裸模式、背景未停用）附加的說明。
const BACKGROUND: &str = " A foreground command that passes its time limit (30 seconds by default) is moved to the background, and the result gives its task_id and output_file. A command that starts with sleep is stopped at the limit instead. To wait for a condition, use one command that loops until it holds.";

/// 裸模式或停用背景工作時附加的說明。
const NO_BACKGROUND: &str = " A command that passes its time limit (30 seconds by default) is stopped. To wait for a condition, use one command that loops until it holds.";

/// 給模型的 bash 工具說明；`bare` 與 `background_disabled` 決定時間上限後的行為句。
pub(super) fn description(shell: ShellKind, bare: bool, background_disabled: bool) -> String {
    let base = match shell {
        ShellKind::Bash => BASH.to_string(),
        ShellKind::Sh => SH.to_string(),
    };
    if bare || background_disabled {
        format!("{base}{NO_BACKGROUND}")
    } else {
        format!("{base}{BACKGROUND}")
    }
}

/// `command` 參數的說明。
pub(super) fn command(shell: ShellKind) -> &'static str {
    match shell {
        ShellKind::Bash => "The bash command to execute",
        ShellKind::Sh => "The POSIX sh command to execute",
    }
}

/// 可以要求在沙箱外執行時，給模型的使用條件。
pub(super) fn unsandboxed_available() -> &'static str {
    "Commands run inside a sandbox by default. Use `dangerouslyDisableSandbox: true` only when the user explicitly asks for it, or when a command just failed and the output shows that the sandbox caused the failure. Decide again for every command; an earlier exception does not carry over. If the failure involves credentials, files or hosts that the task does not need, tell the user instead of retrying outside the sandbox."
}

/// 不允許在沙箱外執行時的說明。
pub(super) fn unsandboxed_disabled() -> &'static str {
    "All commands run inside a sandbox; `dangerouslyDisableSandbox` is disabled by the settings and has no effect."
}

/// `dangerouslyDisableSandbox` 參數的說明。
pub(super) fn dangerously_disable_sandbox(status: super::SandboxStatus) -> &'static str {
    match status {
        super::SandboxStatus::Available => "When true, run the command outside of the sandbox. Defaults to false.",
        super::SandboxStatus::Disabled => "Disabled by the settings: the command runs inside the sandbox whatever the value is.",
        super::SandboxStatus::Unavailable => "",
    }
}

#[cfg(test)]
mod tests;
