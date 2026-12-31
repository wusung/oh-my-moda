//! 有 `paths` 的規則：Read、Write、Edit 碰到符合的檔案時附上（REQ-182 FR-182-04、11）。
//!
//! 是否已附上，看規則的標記是否還在這次請求的對話中：壓縮後消失就會再附一次，恢復會話時不重複。

use super::AgenticLoop;
use crate::claude_md::rules;
use crate::history::HistoryEntry;
use crate::tool::file_access::FileTarget;
use oh_my_moda_config::{debug, shell_reads, tool_names::canonical};
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::path::Path;

impl AgenticLoop {
    /// 記下工具碰到的檔案。讀取不論成敗都算；寫入與修改要成功（Claude Code 2.1.358 實測）。
    pub(super) fn touch_file(&self, tool: &str, target: Option<&FileTarget>, failed: bool) {
        let counts = match canonical(tool).as_str() {
            "read" => true,
            "write" | "edit" | "notebookedit" => !failed,
            _ => false,
        };
        if let Some(target) = target.filter(|_| counts) {
            self.touched_files.lock().unwrap().push(target.path().to_path_buf());
        }
    }

    /// 記下 Bash 命令讀取的檔案（REQ-182 FR-182-04）；只決定是否附上規則，不影響權限。
    /// `command` 是實際執行的命令，其他工具為 `None`。
    pub(super) fn touch_command(&self, command: Option<&str>, result: &Value) {
        let Some(command) = command else { return };
        if self.system_prompt_source.as_ref().is_none_or(|source| source.claude_md.scoped().is_empty()) {
            return;
        }
        let Ok(cwd) = crate::exec_cwd::current() else { return };
        let home = oh_my_moda_config::settings_env::command_home();
        let nomatch = |reason: &str| debug::log("rules", &format!("bash-read-nomatch {reason}"));
        let reads = match shell_reads::files_read(command, &cwd, home.as_deref()) {
            Ok(reads) => reads,
            Err(reason) => return nomatch(reason),
        };
        // 背景執行、逾時與中斷的結果沒有 `status`。
        if result.get("status").and_then(Value::as_i64) != Some(0) {
            return nomatch("exit-status");
        }
        for read in reads {
            if !read.path.is_file() {
                nomatch("not-a-file");
            } else if read.first_line.is_some_and(|first| first > line_count(&read.path)) {
                nomatch("sed-range");
            } else {
                debug::log("rules", &format!("bash-read-match {}", read.path.display()));
                self.touched_files.lock().unwrap().push(read.path);
            }
        }
    }

    /// 一批工具結果都已加入 `messages` 後呼叫；內容寫入會話紀錄。
    pub(super) fn attach_rules(&self, messages: &mut Vec<Generation>) {
        let touched = std::mem::take(&mut *self.touched_files.lock().unwrap());
        let Some(source) = self.system_prompt_source.as_ref().filter(|_| !touched.is_empty()) else { return };
        let scoped = source.claude_md.scoped();
        if scoped.is_empty() {
            return;
        }
        for file in touched {
            let real = file.canonicalize().ok();
            for rule in scoped.iter().filter(|rule| rule.applies(&file, real.as_deref())) {
                if messages.iter().any(|m| m.tool_calls.is_empty() && m.text.starts_with(&rule.head)) {
                    continue;
                }
                rules::log(&format!("on-demand:{}", file.display()), &rule.path);
                let entry = HistoryEntry::Injected { text: rule.text.clone() };
                messages.push(entry.to_generation());
                self.record_history(entry);
            }
        }
    }
}

/// 行數；最後一行沒有換行也算一行。以位元組計算，不要求 UTF-8。
fn line_count(path: &Path) -> u64 {
    let bytes = std::fs::read(path).unwrap_or_default();
    let newlines = bytes.iter().filter(|b| **b == b'\n').count() as u64;
    newlines + u64::from(bytes.last().is_some_and(|b| *b != b'\n'))
}
