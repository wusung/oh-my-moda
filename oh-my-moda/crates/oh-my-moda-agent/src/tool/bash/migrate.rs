//! SA-191 第 2 段：前景逾時移入背景（裁決 1～6、9）。
//!
//! 逾時時不送訊號；已擷取的輸出寫進輸出檔，之後的輸出接著寫（見 [`super::pipes`]）。
//! 交接的是同一個 `Child`、行程群組與 `SandboxRun`。
//!
//! 交接順序（任一步失敗：移除註冊與輸出檔、由仍有效的 `TreeGuard` 停止群組、回傳原逾時錯誤）：
//! 開輸出檔 → `tasks::register`（100 筆全在執行即失敗，裁決 2）→ `switch_both`
//! → `adopt` → 解除守衛。`register` 之後到解除守衛之間不含 `.await`。

use crate::tool::bash::adopt;
use crate::tool::bash::proc_group::Pending;
use crate::tool::bash::spawn_background::{open_output_file, output_path_for};
use crate::tool::bash::tasks::{self, Starter, Status};
use crate::tool::bash::time_limit::BackgroundTimeLimit;
use crate::tool::output_limit::cleanup;
use crate::tool::sandbox::SandboxRun;
use oh_my_moda_config::accepted_programs::is_env_assignment;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

#[cfg(test)]
mod tests;

/// 裁決 9：設為 `1` 時 Bash 不提供 `run_in_background`，模型傳入也忽略。
pub(crate) const DISABLE_ENV: &str = "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS";

/// 是否停用背景任務（裁決 9）。
pub(crate) fn background_disabled() -> bool {
    std::env::var(DISABLE_ENV).is_ok_and(|v| v == "1")
}

/// 裁決 2：不移入、照舊停止的情況（裸模式、停用背景、命令第一個詞為 `sleep`）。
pub(crate) fn blocked(command: &str, bare: bool) -> bool {
    bare || background_disabled() || first_word_is_sleep(command)
}

/// 略過開頭的環境變數指派後，第一個詞是否為 `sleep`。
fn first_word_is_sleep(command: &str) -> bool {
    command
        .split_whitespace()
        .find(|word| !is_env_assignment(word))
        .is_some_and(|word| word == "sleep")
}

/// 命令是否含會改變目錄的內建指令（裁決 3）。
pub(crate) fn changes_cwd(command: &str) -> bool {
    command
        .split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | '(' | ')'))
        .any(|token| matches!(token, "cd" | "pushd" | "popd" | "chdir"))
}

/// 移入背景所需的設定（由 `BashTool` 提供）。
pub(crate) struct Migrate<'a> {
    pub command: &'a str,
    /// 模型傳來的 `description`（`/tasks` 顯示用）。
    pub description: Option<String>,
    pub tasks_dir: Option<PathBuf>,
    /// 移入後的時限（裁決 4：從移入時重新計算）。
    pub limit: BackgroundTimeLimit,
    pub output_limit: u64,
    /// 前景時限，用於回傳訊息與失敗時的原逾時錯誤。
    pub timeout: Duration,
    pub cwd: PathBuf,
    pub starter: Starter,
}

/// 把逾時的前景命令移入背景。
pub(crate) async fn migrate(pending: Pending, sandbox: Option<SandboxRun>, m: Migrate<'_>) -> anyhow::Result<Value> {
    let task_id = pending.task_id().to_string();
    let pgid = pending.pgid();
    let output_file = match output_path_for(&m.tasks_dir, &task_id) {
        Ok(path) => path,
        Err(_) => return Err(pending.give_up(m.timeout).await),
    };
    let file = match open_output_file(&output_file) {
        Ok(file) => file,
        Err(_) => return Err(pending.give_up(m.timeout).await),
    };
    if m.tasks_dir.is_none() {
        cleanup::register(&output_file);
    }

    let entry = tasks::Entry {
        task_id: task_id.clone(),
        pgid,
        group_alive: true,
        command: m.command.to_string(),
        description: m.description,
        started_at: SystemTime::now(),
        status: Status::Running,
        exit_code: None,
        stop_reason: None,
        output_file: output_file.clone(),
        cwd: m.cwd.clone(),
        starter: m.starter,
        notified: false,
        detached: false,
    };
    if tasks::register(entry).is_err() {
        // 裁決 2：註冊表 100 筆全在執行，照舊停止。
        let _ = std::fs::remove_file(&output_file);
        return Err(pending.give_up(m.timeout).await);
    }

    // ---- register 之後到 detach 之前不含 .await ----
    if pending.attach_file(&file).is_err() {
        tasks::remove_entry(&task_id);
        let _ = std::fs::remove_file(&output_file);
        return Err(pending.give_up(m.timeout).await);
    }
    let child = pending.detach();
    adopt::adopt(child, sandbox, pgid, m.limit.limit_ms, &task_id);
    // ---- 守衛已解除 ----

    let mut message = format!(
        "Command did not complete within its {}ms timeout and was moved to the background\ntask_id: {}\noutput_file: {}",
        m.timeout.as_millis(),
        task_id,
        output_file.to_string_lossy()
    );
    if changes_cwd(m.command) {
        message.push_str(&format!(
            "\nSession cwd remains {}; directory changes made by the backgrounded command do not apply to subsequent commands.",
            m.cwd.display()
        ));
    }
    Ok(json!({
        "task_id": task_id,
        "output_file": output_file.to_string_lossy(),
        "message": message,
    }))
}
