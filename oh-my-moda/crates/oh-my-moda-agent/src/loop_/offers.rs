//! 「不再詢問」類選項的來源與套用（REQ-316 FR-316-10～12、16、25；SA-355 c-2a）。
//!
//! 只有一般的權限詢問（`NeedsPrompt`）才可能有第 2 項；其他來源（hook、分類器、`always_ask`、子代理）傳 `Offers::default()`。
//! 效果檢查：把規則加進設定後，以同一份同步判定（[`AgenticLoop::gate_sync`]）重跑，結果必須是放行才提供；
//! 所以 ask、deny、受保護路徑、fail-closed、plan 模式等都自動排除（FR-316-11）。

use super::prompt_answer::PromptAnswer;
use super::tool_permission::{GateCtx, SyncOutcome, ToolPermission};
use super::AgenticLoop;
use crate::approval_prompt::dialog::{Answer, Offers, SaveRule};
use crate::tool::file_access::FileTarget;
use crate::session_rules::with_allow;
use oh_my_moda_config::local_rules::{self, SaveOutcome};
use oh_my_moda_config::permission_rules::web_fetch::host_of;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// 工具的「不再詢問」規則文字（WebFetch 主機、MCP 工具）。與選項文字使用同一個來源，避免畫面與存檔不一致。
pub(super) fn save_rule_text(tool_name: &str, args: &Value) -> Option<SaveRule> {
    if tool_name.eq_ignore_ascii_case("webfetch") {
        let host = host_of(args.get("url")?.as_str()?)?;
        return Some(SaveRule {
            label: format!("Yes, and don't ask again for {host}"),
            rule: format!("WebFetch(domain:{host})"),
        });
    }
    tool_name.starts_with("mcp__").then(|| SaveRule {
        label: "Yes, and don't ask again for this tool in this project".to_string(),
        rule: tool_name.to_string(),
    })
}

/// 讀取目錄的會話規則（`Read(//<目錄>/**)`，絕對路徑）。
pub(super) fn read_dir_rule(dir: &Path) -> String {
    format!("Read(/{}/**)", dir.display())
}

/// `offers` 的「不再詢問」規則必須與實際執行的參數一致；不一致就不提供（SA-355 c-2a 審查第 5 點）。
/// 畫面上的參數（與 `shown_target`，同一份）必須與判定時相同：規則、寫入目標、讀取目錄（審查第 2 點）。
pub(super) fn consistent_with(offers: Offers, tool_name: &str, shown_args: &Value, shown_target: Option<&FileTarget>) -> Offers {
    let shown_path = shown_target.map(|t| t.access().path.to_path_buf());
    let rule_same = offers.save_rule.as_ref().is_none_or(|offered| save_rule_text(tool_name, shown_args).is_some_and(|now| now.rule == offered.rule));
    let accept_same = offers.accept_edits.as_ref().is_none_or(|offered| shown_path.as_ref() == Some(offered));
    let read_same = offers.read_dir.as_ref().is_none_or(|dir| shown_path.as_deref().and_then(Path::parent) == Some(dir.as_path()));
    Offers {
        save_rule: offers.save_rule.filter(|_| rule_same),
        accept_edits: offers.accept_edits.filter(|_| accept_same),
        read_dir: offers.read_dir.filter(|_| read_same),
        ..offers
    }
}

impl AgenticLoop {
    /// 一般詢問的第 2 項。`settings`、`mode`、`prompts` 與閘門判定時相同。
    pub(super) fn offers_for(&self, ctx: &GateCtx, settings: &Settings, mode: PermissionMode, prompts: PermissionPrompts) -> Offers {
        if self.is_subagent {
            return Offers::default();
        }
        let allows = |rules: &[String]| {
            let with = with_allow(settings, rules);
            matches!(self.gate_sync(ctx, &with, mode, prompts), SyncOutcome::Ready(ToolPermission::Allow))
        };
        // 沙箱鎖定時 WebFetch 的規則會被 FR-073-09 移除，不提供（c-2a 審查：重構時掉了這個檢查）。
        let locked_webfetch = settings.sandbox_locked && ctx.tool_name.eq_ignore_ascii_case("webfetch");
        let save_rule = if locked_webfetch { None } else { save_rule_text(ctx.tool_name, &ctx.tool_args).filter(|rule| allows(std::slice::from_ref(&rule.rule))) };
        let accept_edits = self.accept_edits_offered(ctx, settings, mode, prompts);
        let read_dir = self.read_dir_offered(ctx, settings, mode, prompts);
        Offers { save_rule, accept_edits, read_dir }
    }

    /// 寫入（write、edit、notebook_edit）切換為 accept edits。只在 Manual 模式提供；效果檢查以 AcceptEdits 判定（c-2b）。
    /// 回傳判定過的寫入目標，讓套用與畫面核對（審查第 2 點）。
    fn accept_edits_offered(&self, ctx: &GateCtx, settings: &Settings, mode: PermissionMode, prompts: PermissionPrompts) -> Option<PathBuf> {
        let file_write = matches!(ctx.tool_name, "write" | "edit" | "notebook_edit");
        let target = ctx.target.filter(|_| file_write && mode == PermissionMode::Manual)?;
        let allowed = matches!(self.gate_sync(ctx, settings, PermissionMode::AcceptEdits, prompts), SyncOutcome::Ready(ToolPermission::Allow));
        allowed.then(|| target.access().path.to_path_buf())
    }

    /// 讀取工作目錄外的檔案：提供本次會話允許讀取該檔案所在的目錄（不存檔）。
    fn read_dir_offered(&self, ctx: &GateCtx, settings: &Settings, mode: PermissionMode, prompts: PermissionPrompts) -> Option<PathBuf> {
        if ctx.tool_name != "read" {
            return None;
        }
        let dir = ctx.target?.access().path.parent()?.to_path_buf();
        // 規則語法的特殊字元、根目錄、家目錄本身與工作目錄內的路徑都不提供（c-2b 審查條件）。
        let text = dir.to_str()?;
        // 家目錄與它的任何上層都不提供（開放上層等於開放家目錄）；控制字元與規則語法的特殊字元不提供，空白允許。
        let home_or_above = ctx.home.as_deref().is_some_and(|home| home.starts_with(&dir));
        if dir.starts_with(&ctx.cwd) || home_or_above || text.chars().any(|c| c.is_control() || "()*?[]{},!$\\".contains(c)) {
            return None;
        }
        let with = with_allow(settings, &[read_dir_rule(&dir)]);
        matches!(self.gate_sync(ctx, &with, mode, prompts), SyncOutcome::Ready(ToolPermission::Allow)).then_some(dir)
    }

    /// 把選定的意義換成回答：accept edits 切換本次會話的模式；讀取目錄加入會話規則；兩者都不寫檔。
    pub(super) fn apply_answer(&self, answer: Answer, denied: &dyn Fn() -> PromptAnswer) -> PromptAnswer {
        match answer {
            Answer::Yes => PromptAnswer::Allow(None),
            Answer::SaveRule(rule) => {
                self.remember_rule(&rule);
                PromptAnswer::Allow(None)
            }
            Answer::AcceptEdits => {
                self.plan_mode.set(PermissionMode::AcceptEdits);
                PromptAnswer::Allow(None)
            }
            Answer::ReadDir(dir) => {
                self.session_rules.add(&read_dir_rule(&dir));
                PromptAnswer::Allow(None)
            }
            Answer::No => denied(),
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

#[cfg(test)]
mod tests;
