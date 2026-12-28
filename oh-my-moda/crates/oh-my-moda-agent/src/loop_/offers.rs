//! 「不再詢問」類選項的來源與套用（REQ-316 FR-316-10～12、16、25；SA-355 c-2a）。
//!
//! 只有一般的權限詢問（`NeedsPrompt`）才可能有第 2 項；其他來源（hook、分類器、`always_ask`）傳 `Offers::default()`。
//! 效果檢查：加上規則後同一個判定必須放行，才提供；所以 ask、deny、受保護路徑等都自動排除。

use super::file_gate;
use super::prompt_answer::PromptAnswer;
use super::rule_decision;
use super::AgenticLoop;
use crate::approval_prompt::dialog::{Answer, Offers, SaveRule};
use crate::session_rules::with_allow;
use oh_my_moda_config::local_rules::{self, SaveOutcome};
use oh_my_moda_config::permission_rules::web_fetch::host_of;
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::ToolCall;
use std::path::Path;

impl AgenticLoop {
    /// 這次一般詢問的第 2 項（只有能存成規則的工具）。
    pub(super) fn offers_for(&self, call: &ToolCall) -> Offers {
        let Some(rule) = self.save_rule_for(call) else { return Offers::default() };
        let base = self.session_rules_applied();
        let with = with_allow(&base, std::slice::from_ref(&rule.rule));
        let arg = file_gate::webfetch_url(&call.name, &call.args);
        let registered = self.tools.get(&call.name);
        match rule_decision::evaluate(&call.name, &call.args, &with, registered, self.plan_mode.get(), arg.as_deref(), None) {
            RuleDecision::Allow(_) => Offers { save_rule: Some(rule), ..Offers::default() },
            _ => Offers::default(),
        }
    }

    /// WebFetch 的主機規則與 MCP 工具規則。沙箱鎖定時不提供 WebFetch（FR-073-09 會移除這類規則）。
    fn save_rule_for(&self, call: &ToolCall) -> Option<SaveRule> {
        if call.name.eq_ignore_ascii_case("webfetch") {
            if self.settings.sandbox_locked {
                return None;
            }
            let host = host_of(file_gate::webfetch_url(&call.name, &call.args)?.as_str())?;
            return Some(SaveRule {
                label: format!("Yes, and don't ask again for {host}"),
                rule: format!("WebFetch(domain:{host})"),
            });
        }
        call.name.starts_with("mcp__").then(|| SaveRule {
            label: "Yes, and don't ask again for this tool in this project".to_string(),
            rule: call.name.clone(),
        })
    }

    /// 目前生效的設定（含本次會話的規則）。
    fn session_rules_applied(&self) -> Settings {
        self.session_rules.applied_to(&self.settings).unwrap_or_else(|| (*self.settings).clone())
    }

    /// 把選定的意義換成回答。第 2 項中尚未由選單提供的類別（accept edits、讀取目錄）在 c-2b 實作。
    pub(super) fn apply_answer(&self, answer: Answer, denied: &dyn Fn() -> PromptAnswer) -> PromptAnswer {
        match answer {
            Answer::Yes => PromptAnswer::Allow(None),
            Answer::SaveRule(rule) => {
                self.remember_rule(&rule);
                PromptAnswer::Allow(None)
            }
            Answer::AcceptEdits | Answer::ReadDir(_) | Answer::No => denied(),
        }
    }

    /// 先加入本次會話的規則（一定生效），再寫入 `.claude/settings.local.json`；寫入失敗只顯示警告（FR-316-16）。
    fn remember_rule(&self, rule: &str) {
        self.session_rules.add(rule);
        let cwd = std::env::current_dir().unwrap_or_default();
        let path = local_rules::settings_path(&cwd);
        match local_rules::add_allow(&path, rule) {
            Ok(SaveOutcome::Added { created: true }) => {
                if let Some(root) = path.parent().and_then(Path::parent) {
                    if let Err(warning) = local_rules::after_create(root) {
                        eprintln!("{warning}");
                    }
                }
            }
            Ok(_) => {}
            Err(e) => eprintln!("規則只在本次會話有效，未存檔（{}）：{e}", path.display()),
        }
    }
}
