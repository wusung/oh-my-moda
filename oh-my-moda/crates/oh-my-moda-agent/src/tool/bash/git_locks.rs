//! Bash 子程序的 `GIT_OPTIONAL_LOCKS=0`（SA-333，REQ-304 FR-304-13）。
//!
//! 唯讀的 `git status` 不搶索引鎖，避免與並行的 git 寫入互搶。只影響可省略的鎖，不影響 `git add` 等寫入。
//! 環境中已有這個變數時不覆蓋（lead 裁決：所有 Bash 命令都設定）。

const NAME: &str = "GIT_OPTIONAL_LOCKS";

/// 在子程序的 env 設定 `GIT_OPTIONAL_LOCKS=0`，行程環境已有此變數時不覆蓋。
pub(super) fn set(cmd: &mut tokio::process::Command) {
    set_unless(cmd, std::env::var_os(NAME).is_some());
}

fn set_unless(cmd: &mut tokio::process::Command, already_set: bool) {
    if !already_set {
        cmd.env(NAME, "0");
    }
}

#[cfg(test)]
mod tests;
