//! Bash 結果的組成（SA-314；REQ-294 FR-294-01、02、08）：沒超過上限時原樣回傳，
//! 有效結果超過時存檔並給預覽，失敗結果超過時給頭尾摘錄。

use super::capture::Stream;
use super::exit_meaning;
use super::limits::{self, CharLimits, MAX_LENGTH_ENV};
use crate::tool::output_limit::excerpt::{first_chars, head_and_tail, saved_message, unsaved_message, EXCERPT_THRESHOLD, PREVIEW_CHARS};
use crate::tool::output_limit::store::{Saved, ToolResults};
use crate::tool::output_limit::{self, OutputContext};
use serde_json::{json, Value};
use std::io::{self, Write};

const STDERR_SEPARATOR: &[u8] = b"\n--- stderr ---\n";

/// 已結束的命令。
#[derive(Debug)]
pub(crate) struct Finished {
    pub status: Option<i32>,
    pub stdout: Stream,
    pub stderr: Stream,
    /// 存檔保留的量（bytes）。
    pub stored: u64,
    /// 命令的行程群組；命令結束後可能還有背景行程。
    pub group: Option<u32>,
}

fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn ends(stream: &Stream) -> String {
    match stream.complete() {
        Some(all) => lossy(all),
        None => lossy(&[stream.head(), &stream.tail()].concat()),
    }
}

impl Finished {
    /// stdout 開頭與結尾保留在記憶體的部分；供判斷失敗原因，不是完整輸出。
    pub fn stdout_text(&self) -> String {
        ends(&self.stdout)
    }

    /// 同上，stderr。
    pub fn stderr_text(&self) -> String {
        ends(&self.stderr)
    }

    /// 送給模型的結果。沒有 agent 環境（例如 `/run`）時不截斷。
    pub fn into_result(mut self, command: &str) -> io::Result<Value> {
        let Some(context) = output_limit::current() else { return self.untruncated() };
        let env = std::env::var(MAX_LENGTH_ENV).ok();
        let limits = limits::resolve(context.settings.bash_output_max_chars, env.as_deref());
        let valid = exit_meaning::is_valid(command, self.status);
        let max = if valid { limits.valid } else { limits.read_back.min(EXCERPT_THRESHOLD) };
        if let Some((stdout, stderr)) = self.within(max) {
            return Ok(self.result(stdout, stderr));
        }
        let text = if valid { self.save(&context, limits) } else { self.failure_excerpt(limits) };
        Ok(self.result(text, String::new()))
    }

    fn result(&self, stdout: String, stderr: String) -> Value {
        json!({ "stdout": stdout, "stderr": stderr, "status": self.status })
    }

    fn untruncated(&mut self) -> io::Result<Value> {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        self.stdout.copy_to(&mut stdout, u64::MAX)?;
        self.stderr.copy_to(&mut stderr, u64::MAX)?;
        Ok(self.result(lossy(&stdout), lossy(&stderr)))
    }

    /// 合計不超過 `max` 個字元時的完整輸出。
    fn within(&self, max: usize) -> Option<(String, String)> {
        let (stdout, stderr) = (lossy(self.stdout.complete()?), lossy(self.stderr.complete()?));
        (stdout.chars().count() + stderr.chars().count() <= max).then_some((stdout, stderr))
    }

    /// 合併輸出（與存檔內容相同的順序）的開頭，至少涵蓋最大的讀回範圍。
    fn head(&self) -> String {
        let mut head = self.stdout.head().to_vec();
        if self.stdout.complete().is_some() && !self.stderr.is_empty() {
            head.extend_from_slice(STDERR_SEPARATOR);
            head.extend_from_slice(self.stderr.head());
        }
        lossy(&head)
    }

    fn tail(&self) -> String {
        let mut tail = self.stdout.tail();
        if !self.stderr.is_empty() {
            tail.extend_from_slice(STDERR_SEPARATOR);
            tail.extend(self.stderr.tail());
        }
        lossy(&tail)
    }

    /// 頭尾都取自從輸出開頭讀回的範圍，移除字數也以該範圍計算（比照 Claude Code）。
    fn failure_excerpt(&self, limits: CharLimits) -> String {
        let head = self.head();
        let range = first_chars(&head, limits.read_back);
        // 讀回範圍調到門檻以下時沒有中段可移除；註明截斷，否則模型會以為是全部輸出。
        head_and_tail(range).unwrap_or_else(|| format!("{range}\n\n... [output truncated after {} characters] ...", limits.read_back))
    }

    fn save(&mut self, context: &OutputContext, limits: CharLimits) -> String {
        let total_bytes = self.stdout.bytes() + self.stderr.bytes();
        match self.write_to(&context.results) {
            Ok(saved) => saved_message(&saved, &self.head(), PREVIEW_CHARS.min(limits.valid)),
            Err(e) => {
                let chars = self.stdout.char_count() + self.stderr.char_count();
                unsaved_message(total_bytes, chars, &e, &self.head(), &self.tail(), limits.valid)
            }
        }
    }

    /// 存原始位元組：stdout，之後（stderr 不是空的才有）分隔行與 stderr。
    fn write_to(&mut self, results: &ToolResults) -> io::Result<Saved> {
        let mut total_bytes = self.stdout.bytes();
        let mut stored_bytes = 0;
        let path = results.save("bash", |file| {
            stored_bytes = self.stdout.copy_to(file, self.stored)?;
            if !self.stderr.is_empty() {
                total_bytes += STDERR_SEPARATOR.len() as u64 + self.stderr.bytes();
                let room = self.stored - stored_bytes;
                if room > STDERR_SEPARATOR.len() as u64 {
                    file.write_all(STDERR_SEPARATOR)?;
                    let separator = STDERR_SEPARATOR.len() as u64;
                    stored_bytes += separator + self.stderr.copy_to(file, room - separator)?;
                }
            }
            Ok(())
        })?;
        Ok(Saved { path, total_bytes, stored_bytes })
    }
}

/// hook 改寫後的輸出（SA-346）：上限、存檔內容與有效結果相同，超過時合併到 stdout。
pub(crate) fn limit_text(stdout: String, stderr: String) -> (String, String) {
    let Some(context) = output_limit::current() else { return (stdout, stderr) };
    let env = std::env::var(MAX_LENGTH_ENV).ok();
    let max = limits::resolve(context.settings.bash_output_max_chars, env.as_deref()).valid;
    if stdout.chars().count() + stderr.chars().count() <= max {
        return (stdout, stderr);
    }
    let separator = if stderr.is_empty() { "".into() } else { String::from_utf8_lossy(STDERR_SEPARATOR) };
    let text = format!("{stdout}{separator}{stderr}");
    (output_limit::save_excerpt(&context.results, "bash", &text, max), String::new())
}

#[cfg(all(test, unix))]
mod tests;
