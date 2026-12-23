//! 給模型的工具說明（REQ-320 FR-320-10）。
//!
//! 只依 shell 的種類決定，會話中不變，也不含路徑與版本，才不會使提示快取失效。

use oh_my_moda_config::bash_script::ShellKind;

const BASH: &str = "Executes a bash command. Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command. Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use bash only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management.";

const SH: &str = "Executes a shell command with POSIX sh, because bash is not available on this machine. Do not use bash syntax such as [[ ]], arrays or <( ). Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command. Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use this tool only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management.";

pub(super) fn description(shell: ShellKind) -> &'static str {
    match shell {
        ShellKind::Bash => BASH,
        ShellKind::Sh => SH,
    }
}

/// `command` 參數的說明。
pub(super) fn command(shell: ShellKind) -> &'static str {
    match shell {
        ShellKind::Bash => "The bash command to execute",
        ShellKind::Sh => "The POSIX sh command to execute",
    }
}
