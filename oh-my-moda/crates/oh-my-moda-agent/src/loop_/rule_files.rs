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
use std::path::{Path, PathBuf};

impl AgenticLoop {
    /// 記下工具碰到的檔案。讀取不論成敗都算；寫入與修改要成功（Claude Code 2.1.358 實測）。
    pub(super) fn touch_file(&self, tool: &str, target: Option<&FileTarget>, failed: bool) {
        let counts = match canonical(tool).as_str() {
            "read" => true,
            "write" | "edit" => !failed,
            _ => false,
        };
        if let Some(target) = target.filter(|_| counts) {
            self.touched_files.lock().unwrap().push(target.path().to_path_buf());
        }
    }

    /// 記下 Bash 命令讀取的檔案（REQ-182 FR-182-04）。
    /// 僅決定是否附上規則，不影響唯讀判定或權限結果。
    /// 只有結果的 `status` 恰好為數字 `0` 才計入（背景執行、逾時、中斷皆不計入）。
    pub(super) fn touch_command(
        &self,
        command: &str,
        result: &Value,
        cwd: &Path,
        home: Option<&Path>,
    ) {
        // 目前沒有任何帶 `paths` 的規則時直接返回，不解析。
        let scoped = self
            .system_prompt_source
            .as_ref()
            .and_then(|s| Some(s.claude_md.scoped()));
        let Some(_scoped) = scoped.filter(|s| !s.is_empty()) else { return };
        let status_zero = result.get("status").is_some_and(|v| v.as_u64() == Some(0));
        match shell_reads::files_read(command, cwd, home) {
            Ok(reads) if status_zero => {
                let mut touched = self.touched_files.lock().unwrap();
                for read in reads {
                    if !read.path.try_exists().unwrap_or(false) {
                        debug::log("rules", &format!("bash-read-nomatch file-not-exists"));
                        continue;
                    }
                    if let Some(n) = read.first_line {
                        // 以位元組計算行數：最後一行沒有換行也算一行（非 UTF-8 不會漏判）。
                        let line_count = std::fs::read(&read.path).map_or(0, |bytes| {
                            let nl = bytes.iter().filter(|&&b| b == b'\n').count() as u64;
                            let last_newline = bytes.last().is_some_and(|&b| b == b'\n');
                            nl + u64::from(!last_newline && !bytes.is_empty())
                        });
                        if n > line_count {
                            debug::log("rules", &format!("bash-read-nomatch sed-first-line-out-of-range"));
                            continue;
                        }
                    }
                    debug::log("rules", &format!("bash-read-match {}", read.path.display()));
                    touched.push(read.path);
                }
            }
            Ok(_reads) => {
                // 結束碼不是 0，或在背景執行／逾時／中斷（無 `status` 欄位）。
                debug::log("rules", "bash-read-nomatch exit-status");
            }
            Err(reason) => {
                debug::log("rules", &format!("bash-read-nomatch {reason}"));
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
