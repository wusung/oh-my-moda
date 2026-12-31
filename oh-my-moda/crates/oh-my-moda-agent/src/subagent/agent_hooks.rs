//! 代理定義的 `hooks`（REQ-332 第 1 批，SA-392）：依來源順序的（事件名稱、matcher 群組），
//! 以及解析時的警告。只解析，不執行。
//!
//! `Stop` 不會被保留；代理檔與 `--agents` 設定 `hooks.Stop` 時只發出警告，不執行。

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
    /// `Stop` 不保留；底下有 hook 時加一則警告。`Problem` 轉成 `warning: <origin>: <reason>`。
    pub fn parse(value: &Value, origin: &str) -> Result<Self, String> {
        let table = match value.as_object() {
            Some(t) => t,
            None => return Err(format!("{origin}: hooks 必須是物件")),
        };
        let mut warnings: Vec<String> = Vec::new();
        let loaded = match load_table(origin, table) {
            Ok(l) => l,
            Err(problem) => return Err(clean(&format!("{origin}: {}", problem.reason))),
        };
        let mut groups: Vec<(String, HookMatcher)> = loaded
            .hooks
            .into_iter()
            .map(|h| (h.event, h.group))
            .collect();
        // `Stop` 不保留；底下有 hook 時才加一則警告（`Stop: []` 不警告）。
        let stop_has_hooks = table
            .get("Stop")
            .and_then(|v| v.as_array())
            .is_some_and(|arr| !arr.is_empty());
        groups.retain(|(event, _)| event != "Stop");
        if stop_has_hooks {
            warnings.push(clean(&format!(
                "warning: {origin} 的 hooks.Stop 目前不會執行"
            )));
        }
        // `Problem` 轉成警告：`warning: <origin>: <reason>`。
        for problem in loaded.problems {
            warnings.push(clean(&format!("warning: {origin}: {}", problem.reason)));
        }
        Ok(Self { groups, warnings })
    }
}

#[cfg(test)]
mod tests;
