//! FR-168-28：斷線保留的文字與通知處理。
//!
//! 從 `loop_.rs::run` 拆出，避免單一函式超過模組化行數上限（AGENTS.md
//! 「程式碼結構：模組化」）。

use super::AgenticLoop;
use crate::history::assistant_text::mark;
use crate::interrupted_output::InterruptedOutput;
use oh_my_moda_model::traits::Generation;

/// 連線中斷的預設通知文字（與 `oh_my_moda_model::error::interruption_notice`
/// 的 `Connection` 分支一致；以 `&'static str` 避免在 `run` 中格式化）。
const CONNECTION_LOST_NOTICE: &str =
    "API Error: Connection lost mid-response. The response above may be incomplete.";

impl AgenticLoop {
    /// 處理 `generate_with_preserved` 回傳的保留內容與通知。
    ///
    /// 回傳：
    /// - `Ok(Some(text))`：互動模式應以 `text`（呼叫者再附上通知）結束回合；
    ///   通知不寫進對話歷史（AC-168-38）。
    /// - `Ok(None)`：`-p` / subagent 需繼續回合（已把保留的助手文字以 `mark()`
    ///   標記後寫入 `messages`，並推一則 `continue`；歷史檔維持不加標記）。
    /// - `Err(InterruptedOutput)`：`-p` / subagent 續寫次數用完；`Display` 只有通知，
    ///   最後一段文字由 CLI 的 `-p` text 輸出路徑印到 stdout（AC-168-39）。
    pub(super) fn handle_preserved(
        &mut self,
        generation: &Generation,
        notice: Option<&'static str>,
        messages: &mut Vec<Generation>,
        text_continues: &mut u32,
    ) -> Result<Option<String>, anyhow::Error> {
        if self.tool_events_visible() {
            // 互動模式：寫入歷史，正常結束回合，通知由呼叫者顯示，不寫進對話歷史。
            self.record_assistant(generation);
            return Ok(Some(generation.text.clone()));
        }
        // -p / subagent：自動續寫，最多 3 次（區域變數，每回合歸零）。
        *text_continues += 1;
        if *text_continues > 3 {
            // 用完：帶回最後一段文字與通知，避免 agent 直接印 stdout 污染
            // json／stream-json 與子代理的輸出。
            let suffix = notice.unwrap_or(CONNECTION_LOST_NOTICE);
            return Err(InterruptedOutput {
                text: generation.text.clone(),
                notice: suffix.to_string(),
            }.into());
        }
        // 先把斷線前的文字標記為助手再寫入 messages，讓 plain_role 路由到 assistant
        // 通道；工具呼叫保持原名以便模型／後續工具結果對應。
        messages.push(Generation {
            thinking: generation.thinking.clone(),
            usage: None,
            text: mark(&generation.text),
            tool_calls: generation.tool_calls.clone(),
        });
        // 歷史檔：文字維持不加標記，mcp 工具名重命名。
        let history_gen = super::mcp_alias::rename_mcp_history_calls(&mut Vec::new(), generation);
        self.record_assistant(&history_gen);
        // 加一則請模型接續的使用者訊息，繼續回合
        self.push_user_message(messages, "continue".to_string());
        Ok(None)
    }

    /// 處理 `run()` 中文字-only 的斷線保留。
    ///
    /// 回傳：
    /// - `Ok(Some(text))`：互動模式應以 `text`（已含通知）結束回合。
    /// - `Ok(None)`：`-p` / subagent 需繼續回合（caller 執行 continue）。
    /// - `Err`：`-p` / subagent 續寫次數用完。
    pub(super) fn handle_text_only_preserved(
        &mut self,
        generation: &Generation,
        notice: &'static str,
        messages: &mut Vec<Generation>,
        text_continues: &mut u32,
    ) -> Result<Option<String>, anyhow::Error> {
        match self.handle_preserved(generation, Some(notice), messages, text_continues)? {
            Some(text) => {
                let full = format!("{text}\n{notice}");
                // 文字已即時顯示：只補通知，並把整段記為已顯示，避免呼叫端再印一次文字。
                if crate::live_reply::extend_shown(&text, &full) {
                    println!("{notice}\n");
                }
                Ok(Some(full))
            }
            None => Ok(None),
        }
    }

    /// 有工具時顯示斷線通知（互動模式 `eprintln`，不寫進對話歷史、不影響 `-p` stdout）。
    pub(super) fn show_preserved_notice(&self, notice: Option<&'static str>, tool_events_visible: bool) {
        if let Some(notice) = notice {
            if tool_events_visible {
                oh_my_moda_config::terminal_output::print(|| eprintln!("{notice}"));
            }
        }
    }
}
