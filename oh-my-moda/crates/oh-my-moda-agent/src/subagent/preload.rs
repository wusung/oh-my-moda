//! 技能預載入（REQ-332 C1～C7）：子代理啟動前，把 `skills` 欄位宣告的技能全文
//! 前置為使用者訊息，再送入子代理迴路。
//!
//! 供 `tool/agent.rs` 的 `run_subagent` 與 `agent.rs` 的 `forward_subagent` 呼叫，
//! 取代直接的 `exec_agent.run(prompt, None)`。

use crate::agent::Agent;
use crate::skill_catalog::SkillEntry;
use crate::subagent::files::clean;
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::skill_rules::{evaluate, SkillRuleTarget};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

/// 已印過的技能載入警告，同一則在同一行程只印一次。
static SHOWN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

/// 技能預載入：把 `skills` 欄位宣告的技能全文作為使用者訊息前置於委派內容，
/// 後面每個技能全文各一則。沒有 `skills` 時與 `run(prompt, None)` 相同。
///
/// 取名稱：去掉前後空白與開頭的 `/`，略過空字串與重複的，取前 32 個。
/// 以 `load_skill_catalog().resolve(名稱)` 解析；目錄只載入一次，沒有 `skills` 時不載入。
/// 解析後是同一個技能的只送一次。
///
/// 略過並警告：找不到；`disable_model_invocation`；`!skill_override.model_invocable()`；
/// `skill_rules::evaluate` 為 `Deny`（`invoked` 用去掉 `/` 後的名稱，`args` 為空字串）。
///
/// 全文用 `skill_prompt(&entry, "")`，它已包含目錄開頭、內嵌命令的權限判定與執行。
/// 回傳 `Err` 時不送子代理請求，`Agent` 工具回傳錯誤：
/// `Agent '<代理>' was not started: skill '<技能>': <原因>`。
pub(crate) async fn run_delegated(agent: &Agent, prompt: String) -> anyhow::Result<String> {
    let (entries, agent_name) = build_entries(agent)?;
    let mut messages: Vec<String> = vec![prompt];
    for entry in &entries {
        let full = match agent.skill_prompt(entry, "").await {
            Ok(full) => full,
            Err(reason) => {
                anyhow::bail!(
                    "Agent '{agent_name}' was not started: skill '{}': {reason}",
                    entry.name
                );
            }
        };
        messages.push(full);
    }
    agent.run_prompts(messages, None, false).await
}

/// 組出要預載入的技能清單（非 async，避免 `run_delegated` 的 future 捕獲目錄等型別）。
/// 回傳 `(entries, agent_name)`；`agent_name` 用於錯誤訊息。
fn build_entries(agent: &Agent) -> anyhow::Result<(Vec<SkillEntry>, String)> {
    let def = match agent
        .default_agent_type()
        .and_then(|name| agent.subagent_manager.get_agent_type(name))
    {
        Some(def) => def,
        None => return Ok((Vec::new(), String::new())),
    };
    if def.skills.is_empty() {
        return Ok((Vec::new(), String::new()));
    }

    let catalog = agent.load_skill_catalog();
    let permissions = &agent.settings.permissions;

    let mut seen = HashSet::new();
    let names: Vec<String> = def
        .skills
        .iter()
        .filter_map(|s| {
            let n = s.trim().trim_start_matches('/').trim().to_string();
            if n.is_empty() || !seen.insert(n.clone()) {
                None
            } else {
                Some(n)
            }
        })
        .take(32)
        .collect();

    let agent_name = def.name.clone();
    let mut entries: Vec<SkillEntry> = Vec::new();
    for name in &names {
        let entry = match catalog.resolve(name) {
            Some(e) => e,
            None => {
                warn_skill(&agent_name, name, "找不到");
                continue;
            }
        };
        if entry.disable_model_invocation {
            warn_skill(&agent_name, name, "技能設定了 disable-model-invocation");
            continue;
        }
        if !entry.skill_override.model_invocable() {
            warn_skill(&agent_name, name, "技能被停用");
            continue;
        }
        let other_names = entry.other_names();
        let target = SkillRuleTarget {
            name: &entry.name,
            invoked: name,
            other_names: &other_names,
            args: "",
        };
        if let RuleDecision::Deny(rule) = evaluate(permissions, &target) {
            warn_skill(&agent_name, name, &format!("被規則 {rule} 拒絕"));
            continue;
        }
        if !entries.iter().any(|e| e.name == entry.name) {
            entries.push(entry.clone());
        }
    }

    Ok((entries, agent_name))
}

/// 組出警告文字，所有可輸入的欄位（代理名、技能名、原因）都經過 clean。
fn warning_line(agent: &str, name: &str, reason: &str) -> String {
    clean(&format!(
        "warning: 代理 '{agent}' 的 skills：{name} 未載入（{reason}）"
    ))
}

fn warn_skill(agent: &str, name: &str, reason: &str) {
    let line = warning_line(agent, name, reason);
    if SHOWN.lock().unwrap_or_else(|e| e.into_inner()).insert(line.clone()) {
        oh_my_moda_config::terminal_output::print(|| eprintln!("{line}"));
    }
}

#[cfg(test)]
mod tests;

