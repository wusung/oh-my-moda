//! 每次請求之前附上已結束的背景命令（REQ-191 FR-191-13）與 MCP 事件訂閱通知（REQ-261）。

use super::AgenticLoop;
use crate::history::HistoryEntry;
use crate::background::take_for_model;
use crate::tool::bash::tasks::current_starter;
use crate::tool::mcp::SUBSCRIPTIONS;
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_model::traits::Generation;

/// 切換到 `bypassPermissions` 時傳給 `stop_active` 的原因；`take_notice` 會把它包成
/// `[Subscription stopped: ...]`（REQ-261 AC-261-04 第 3 點）。
const BYPASSED: &str = "the session has switched to a mode that bypasses permissions, and it was approved under one that asks.";

impl AgenticLoop {
    /// 將文字以 `Injected` 寫入訊息與會話紀錄；背景命令與訂閱通知共用，不複製兩份。
    pub(super) fn push_injected_texts(&self, texts: impl IntoIterator<Item = String>, messages: &mut Vec<Generation>) {
        for text in texts {
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }

    /// 只取目前啟動者的命令：子代理的迴圈不會取走主對話的通知。寫入會話紀錄，之後的請求仍看得到。
    pub(super) fn push_background_notices(&self, messages: &mut Vec<Generation>) {
        self.push_injected_texts(take_for_model(&current_starter()), messages);
    }

    /// 主對話取走 MCP 事件訂閱通知並寫入會話紀錄；子代理不取（其迴圈不會送到主模型）。
    pub(super) fn push_subscription_notices(&self, messages: &mut Vec<Generation>) {
        if !self.is_subagent {
            // 切到 bypassPermissions 時停止全部訂閱；通知附在下一次請求。
            if self.plan_mode.get() == PermissionMode::BypassPermissions {
                SUBSCRIPTIONS.stop_active(BYPASSED);
            }
            let prompts: Vec<String> = SUBSCRIPTIONS.take_for_main().into_iter().map(|n| n.prompt).collect();
            self.push_injected_texts(prompts, messages);
        }
    }
}
