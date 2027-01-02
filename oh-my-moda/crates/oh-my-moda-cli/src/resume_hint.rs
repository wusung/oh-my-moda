//! SA-170（REQ-170）：互動模式正常結束時印出接續會話的提示。
//!
//! 只有本次執行期間送過訊息的目前會話才印（空會話沒有東西可接續）。

use std::io::Write;
use std::sync::Mutex;
use uuid::Uuid;

/// 可用來指定提示中命令名稱的環境變數。設定檔的 `env` 不能設定它。
const COMMAND_VAR: &str = "CLAUDE_CODE_RESUME_HINT_COMMAND";

#[derive(Default)]
struct State {
    current: Option<Uuid>,
    sent: Vec<Uuid>,
}

impl State {
    fn sent(&mut self) {
        if let Some(id) = self.current.filter(|id| !self.sent.contains(id)) {
            self.sent.push(id);
        }
    }

    fn resumable(&self) -> Option<Uuid> {
        self.current.filter(|id| self.sent.contains(id))
    }
}

static STATE: Mutex<State> = Mutex::new(State { current: None, sent: Vec::new() });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// 目前的會話（啟動與每次切換時呼叫）；`None` 表示不持久化。
pub fn current(id: Option<Uuid>) {
    state().current = id;
}

/// 使用者的訊息送進了目前的會話。
pub fn sent() {
    state().sent();
}

/// `quiet`：`--no-session-persistence` 或背景工作階段。stdout 寫不進去時不報錯。
pub fn print(quiet: bool) {
    let Some(id) = state().resumable().filter(|_| !quiet) else { return };
    let _ = std::io::stdout().write_all(lines(std::env::var(COMMAND_VAR).ok().as_deref(), id).as_bytes());
}

/// 提示的兩行。名稱只收 ASCII 的 `\w[\w-]*`（尾端換行先去掉），其餘用 `ommd`。
fn lines(command: Option<&str>, id: Uuid) -> String {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let valid = |name: &&str| name.starts_with(word) && name.chars().all(|c| word(c) || c == '-');
    let command = command.map(|c| c.trim_end_matches('\n')).filter(valid).unwrap_or("ommd");
    format!("Resume this session with:\n{command} --resume {id}\n")
}

#[cfg(test)]
mod tests;
