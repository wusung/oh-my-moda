//! 「不再詢問」類選項的來源與套用（REQ-316 FR-316-10～12、16、25；SA-355 c-2a）。
//!
//! 只有一般的權限詢問（`NeedsPrompt`）才可能有第 2 項；其他來源（hook、分類器、`always_ask`、子代理）傳 `Offers::default()`。
//! 效果檢查：把規則加進設定後，以同一份同步判定（[`AgenticLoop::gate_sync`]）重跑，結果必須是放行才提供；
//! 所以 ask、deny、受保護路徑、fail-closed、plan 模式等都自動排除（FR-316-11）。

use super::prompt_answer::{PromptAnswer, with_said};
use super::tool_permission::{GateCtx, SyncOutcome, ToolPermission};
use super::{file_gate, rule_decision, AgenticLoop};
use crate::approval_prompt::dialog::{Answer, Offers, SaveRule};
use crate::tool::file_access::FileTarget;
use crate::session_rules::with_allow;
use oh_my_moda_config::local_rules::{self, SaveOutcome};
use oh_my_moda_config::permission_rules::bash::suggest;
use oh_my_moda_config::permission_rules::web_fetch::host_of;
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// 工具的「不再詢問」規則文字（WebFetch 主機、MCP 工具）。與選項文字使用同一個來源，避免畫面與存檔不一致。
/// Bash 的規則由 [`suggest::suggest`] 產生，不經這裡。
pub(super) fn save_rule_text(tool_name: &str, args: &Value) -> Option<SaveRule> {
    if tool_name.eq_ignore_ascii_case("webfetch") {
        let host = host_of(args.get("url")?.as_str()?)?;
        return Some(SaveRule {
            label: format!("Yes, and don't ask again for {host}"),
            rules: vec![format!("WebFetch(domain:{host})")],
        });
    }
    tool_name.starts_with("mcp__").then(|| SaveRule {
        label: "Yes, and don't ask again for this tool in this project".to_string(),
        rules: vec![tool_name.to_string()],
    })
}

/// Bash 選項文字：規則去掉 `Bash(` 與 `)`，多條以 `, ` 分隔全部列出；`Read` 規則照原文（SA-355 裁決 6）。
fn bash_label(rules: &[String]) -> String {
    let shown: Vec<&str> = rules.iter().map(|r| r.strip_prefix("Bash(").and_then(|s| s.strip_suffix(')')).unwrap_or(r.as_str())).collect();
    format!("Yes, and don't ask again for: {}", shown.join(", "))
}

/// 讀取目錄的會話規則（`Read(//<目錄>/**)`，絕對路徑）。
pub(super) fn read_dir_rule(dir: &Path) -> String {
    suggest::read_rule(dir)
}

/// 畫面上 Bash 命令的候選規則（與判定時同一個 cwd、home；[`file_gate::cwd_and_home`]）；不是 Bash 或無法提供時 `None`。
fn shown_bash_candidates(shown_args: &Value) -> Option<Vec<String>> {
    let command = shown_args.get("command").and_then(Value::as_str)?;
    let (cwd, home) = file_gate::cwd_and_home();
    suggest::candidates(command, oh_my_moda_config::shell::current().kind(), &cwd, home.as_deref())
}

/// 選項存的規則是否與畫面上的命令一致：Bash 須全部出自畫面命令的候選規則；其他工具與 [`save_rule_text`] 相同。
fn same_rules(tool_name: &str, shown_args: &Value, offered: &[String]) -> bool {
    if tool_name == "bash" {
        return shown_bash_candidates(shown_args).is_some_and(|all| offered.iter().all(|rule| all.contains(rule)));
    }
    save_rule_text(tool_name, shown_args).is_some_and(|now| now.rules == offered)
}

/// `offers` 的「不再詢問」規則必須與實際執行的參數一致；不一致就不提供（SA-355 c-2a 審查第 5 點）。
/// 畫面上的參數（與 `shown_target`，同一份）必須與判定時相同：規則、寫入目標、讀取目錄（審查第 2 點）。
pub(super) fn consistent_with(offers: Offers, tool_name: &str, shown_args: &Value, shown_target: Option<&FileTarget>) -> Offers {
    let shown_path = shown_target.map(|t| t.access().path.to_path_buf());
    let rule_same = offers.save_rule.as_ref().is_none_or(|offered| same_rules(tool_name, shown_args, &offered.rules));
    let accept_same = offers.accept_edits.as_ref().is_none_or(|offered| shown_path.as_ref() == Some(offered));
    let read_same = offers.read_dir.as_ref().is_none_or(|dir| shown_path.as_deref().and_then(Path::parent) == Some(dir.as_path()));
    Offers {
        save_rule: offers.save_rule.filter(|_| rule_same),
        accept_edits: offers.accept_edits.filter(|_| accept_same),
        read_dir: offers.read_dir.filter(|_| read_same),
        // 切換 auto 也要求畫面上的命令仍是可判斷的 Bash 命令（FR-316-11；畫面與判定不一致時不提供）。
        auto: offers.auto && (tool_name != "bash" || shown_bash_candidates(shown_args).is_some()),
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
        let save_rule = if ctx.tool_name == "bash" {
            self.bash_save_rule(ctx, &allows)
        } else if locked_webfetch {
            None
        } else {
            save_rule_text(ctx.tool_name, &ctx.tool_args).filter(|rule| allows(&rule.rules))
        };
        let accept_edits = self.accept_edits_offered(ctx, settings, mode, prompts);
        let read_dir = self.read_dir_offered(ctx, settings, mode, prompts);
        let auto = self.auto_offered(ctx, settings, mode);
        Offers { save_rule, accept_edits, read_dir, auto }
    }

    /// Bash 的「不再詢問」：候選規則經效果檢查去除多餘者（SA-355 裁決 2、3）；不提供的情況見 [`suggest::suggest`]。
    fn bash_save_rule(&self, ctx: &GateCtx, allows: &dyn Fn(&[String]) -> bool) -> Option<SaveRule> {
        let command = file_gate::bash_command(ctx.tool_name, &ctx.tool_args)?;
        let shell = oh_my_moda_config::shell::current().kind();
        let rules = suggest::suggest(&command, shell, &ctx.cwd, ctx.home.as_deref(), allows)?;
        Some(SaveRule { label: bash_label(&rules), rules })
    }

    /// Bash 的「切換 auto 模式」（SA-355 裁決 7）：只在 Manual、AcceptEdits 模式；auto 未停用（沿用 `disable_auto_gate` 的狀態，不自讀設定）；
    /// `ask` 規則命中不提供；命令含無法判斷的部分或會寫入檔案時不提供（FR-316-11）。子代理與分類器、hook 的詢問不會走到這裡。
    fn auto_offered(&self, ctx: &GateCtx, settings: &Settings, mode: PermissionMode) -> bool {
        if settings.permissions_fail_closed
            || ctx.tool_name != "bash"
            || self.is_subagent
            || !matches!(mode, PermissionMode::Manual | PermissionMode::AcceptEdits)
            || settings.disable_auto_gate.enabled
        {
            return false;
        }
        let asked = rule_decision::evaluate(ctx.tool_name, &ctx.tool_args, settings, self.tools.get(ctx.tool_name), mode, ctx.arg.as_deref(), ctx.target);
        let Some(command) = file_gate::bash_command(ctx.tool_name, &ctx.tool_args) else { return false };
        let shell = oh_my_moda_config::shell::current().kind();
        !matches!(asked, RuleDecision::Ask(_)) && suggest::candidates(&command, shell, &ctx.cwd, ctx.home.as_deref()).is_some()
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
        // 條件與 Bash 的「讀取目錄」共用（SA-355 裁決 5）。
        if !suggest::readable_dir_ok(&dir, &ctx.cwd, ctx.home.as_deref()) {
            return None;
        }
        let with = with_allow(settings, &[read_dir_rule(&dir)]);
        matches!(self.gate_sync(ctx, &with, mode, prompts), SyncOutcome::Ready(ToolPermission::Allow)).then_some(dir)
    }

    /// 把選定的意義換成回答：accept edits 切換本次會話的模式；讀取目錄加入會話規則；兩者都不寫檔。
    /// `No` 帶附加說明時，將說明接在拒絕訊息之後（`\nThe user said: <文字>`），不中斷回合（SA-355 commit 2）。
    pub(super) fn apply_answer(&self, answer: Answer, text: Option<String>, denied: &dyn Fn() -> PromptAnswer) -> PromptAnswer {
        match answer {
            Answer::Yes => PromptAnswer::Allow(None),
            Answer::SaveRule(rules) => {
                self.remember_rules(&rules);
                PromptAnswer::Allow(None)
            }
            Answer::AutoMode => {
                self.plan_mode.set(PermissionMode::Auto);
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
            Answer::No => {
                if let Some(t) = &text {
                    match denied() {
                        PromptAnswer::Deny(msg) => PromptAnswer::Deny(with_said(msg, Some(t.clone()))),
                        other => other,
                    }
                } else {
                    denied()
                }
            }
        }
    }

    /// 先加入本次會話的規則（一定生效），再一次寫入 `.claude/settings.local.json`（要嘛全部存入，要嘛都沒存）；寫入失敗只顯示警告（FR-316-16）。
    fn remember_rules(&self, rules: &[String]) {
        for rule in rules {
            self.session_rules.add(rule);
        }
        let cwd = std::env::current_dir().unwrap_or_default();
        let path = local_rules::settings_path(&cwd);
        match local_rules::add_allows(&path, rules) {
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
