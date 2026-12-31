//! 代理定義的 `hooks`（REQ-332）：依來源順序的（事件名稱、matcher 群組），
//! 以及解析時的警告。只解析，不執行。
//!
//! 所有事件（含 `Stop`）都保留：代理作為子代理結束時以 `SubagentStop` 執行（SA-394），
//! 以 `--agent` 作為主會話時則以 `Stop` 執行；matcher 是否套用由呼叫端判斷。

use crate::subagent::files::clean;
use crate::plugin::hooks::load::load_table;
use oh_my_moda_config::settings::HookMatcher;
use serde_json::Value;

/// 代理定義的 `hooks`：依來源順序的（事件名稱、matcher 群組），以及解析時的警告。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentHooks {
    /// 依來源順序的（事件名稱、matcher 群組）。
    pub groups: Vec<(String, HookMatcher)>,
    /// 解析時的警告（經過 [`clean`]，不含命令內容）。
    pub warnings: Vec<String>,
}

impl AgentHooks {
    /// 解析一份代理定義的 `hooks` 物件。`Err` 表示整份不可用（非物件，或 `load_table` 失敗）。
    ///
    /// 所有事件都保留（含 `Stop`）；不在此處捨棄 `Stop`，是否執行由呼叫端依事件判斷。
    /// `Problem` 轉成 `warning: <origin>: <reason>`。
    pub fn parse(value: &Value, origin: &str) -> Result<Self, String> {
        let table = match value.as_object() {
            Some(t) => t,
            None => return Err(format!("{origin}: hooks 必須是物件")),
        };
        let loaded = match load_table(origin, table) {
            Ok(l) => l,
            Err(problem) => return Err(clean(&format!("{origin}: {}", problem.reason))),
        };
        let groups: Vec<(String, HookMatcher)> = loaded
            .hooks
            .into_iter()
            .map(|h| (h.event, h.group))
            .collect();
        // `Problem` 轉成警告：`warning: <origin>: <reason>`。
        let warnings: Vec<String> = loaded
            .problems
            .into_iter()
            .map(|problem| clean(&format!("warning: {origin}: {}", problem.reason)))
            .collect();
        Ok(Self { groups, warnings })
    }
}

#[cfg(test)]
mod tests;
