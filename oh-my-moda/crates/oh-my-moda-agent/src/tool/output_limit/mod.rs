//! 工具輸出過長時的共用處理（SA-314；REQ-294）：[`store`] 存檔、[`excerpt`] 摘錄。
//!
//! 不含個別工具的規則：上限與成功、失敗的判定由各工具自己決定。
//! [`Agent::run`](crate::Agent::run) 以 [`scope`] 帶入本次執行的設定與存檔位置，工具以 [`current`] 取得；
//! 不經 agent 直接呼叫的工具沒有這個環境，輸出不截斷。

pub mod cleanup;
pub mod excerpt;
pub mod store;

use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;
use excerpt::{saved_message, unsaved_message, PREVIEW_CHARS};
use serde_json::Value;
use std::cell::RefCell;
use std::future::Future;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use store::{Saved, ToolResults};

/// 一次 agent 執行的設定與存檔位置。
#[derive(Clone)]
pub struct OutputContext {
    pub settings: Arc<Settings>,
    pub results: Arc<ToolResults>,
}

tokio::task_local! {
    static CONTEXT: OutputContext;
}

/// 在 `context` 生效的範圍內執行 `run`；子代理以自己的環境覆蓋。
pub async fn scope<F: Future>(context: OutputContext, run: F) -> F::Output {
    CONTEXT.scope(context, run).await
}

pub fn current() -> Option<OutputContext> {
    CONTEXT.try_with(Clone::clone).ok()
}

/// 在阻塞執行緒內生效的輸出上限（thread_local），由 `blocking::run` 在呼叫端取值後還原。
std::thread_local! {
    static BLOCKING_CONTEXT: RefCell<Option<OutputContext>> = RefCell::new(None);
}

/// 將 `context` 還原到本執行緒；guard Drop 時清除。
pub(super) fn enter_blocking(context: Option<OutputContext>) -> BlockingOutputLimitGuard {
    BLOCKING_CONTEXT.with(|c| *c.borrow_mut() = context);
    BlockingOutputLimitGuard
}

/// 取得阻塞執行緒內的輸出上限（沒有時為 `None`）。
pub(super) fn blocking_current() -> Option<OutputContext> {
    BLOCKING_CONTEXT.with(|c| c.borrow().clone())
}

pub(super) struct BlockingOutputLimitGuard;
impl Drop for BlockingOutputLimitGuard {
    fn drop(&mut self) {
        BLOCKING_CONTEXT.with(|c| *c.borrow_mut() = None);
    }
}

/// 每份存檔保留的量，與 Bash 相同。
const MAX_STORED_BYTES: usize = 64 * 1024 * 1024;

/// 已在記憶體中的過長文字：存檔並換成大小、路徑與預覽；無法存檔時給不超過 `max_chars` 的頭尾摘錄。
/// `name` 是工具名稱，用於檔名。
pub fn save_excerpt(results: &ToolResults, name: &str, text: &str, max_chars: usize) -> String {
    let stored = &text.as_bytes()[..text.len().min(MAX_STORED_BYTES)];
    match results.save(name, |file| file.write_all(stored)) {
        Ok(path) => {
            let saved = Saved { path, total_bytes: text.len() as u64, stored_bytes: stored.len() as u64 };
            saved_message(&saved, text, PREVIEW_CHARS.min(max_chars))
        }
        Err(e) => unsaved_message(text.len() as u64, text.chars().count() as u64, &e, text, text, max_chars),
    }
}

/// 可免核准讀取存檔的工具（FR-294-07）。
fn can_read_results(tool_name: &str) -> bool {
    matches!(tool_name, "read" | "grep")
}

/// `tool_name` 可讀取的存檔目錄（已解析），供工作目錄圍欄使用。
pub fn readable_root(tool_name: &str, cwd: &Path) -> Option<PathBuf> {
    current().filter(|_| can_read_results(tool_name))?.results.resolved_dir(cwd)
}

/// 讀取本工作階段的存檔不需核准。deny 與 ask 規則優先；設定無法解析時不豁免，因為可能漏掉 deny。
///
/// 只認解析後仍在自己目錄內的一般檔案：搜尋整個目錄會跟著其中的連結讀到外面。
pub fn exempts_permission(rule: &RuleDecision, tool_name: &str, args: &Value, cwd: &Path) -> bool {
    if matches!(rule, RuleDecision::Deny(_) | RuleDecision::Ask(_)) || !can_read_results(tool_name) {
        return false;
    }
    let Some(context) = current().filter(|c| !c.settings.permissions_fail_closed) else { return false };
    let path = args.get("path").and_then(Value::as_str).filter(|p| !p.is_empty());
    path.is_some_and(|p| context.results.contains_file(Path::new(p), cwd))
}

#[cfg(test)]
mod tests;
