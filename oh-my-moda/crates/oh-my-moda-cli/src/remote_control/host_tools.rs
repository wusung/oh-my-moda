//! 遠端會話使用的設定與工具（REQ-047 FR-047-05～11）。

use crate::args::Args;
use crate::session_plugins::load_installed_plugins;
use crate::setup::apply_permission_mode;
use crate::tools::{select_tools, with_tool_rules};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings, SettingsReport};
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use oh_my_moda_model::traits::Model;
use std::collections::HashMap;
use std::sync::Arc;

/// 遠端可用的工具（內部名稱），依字母序。其他工具各自詢問終端機、啟動子代理或共用整個行程的狀態，尚未支援。
const AVAILABLE: [&str; 6] = ["bash", "edit", "glob", "grep", "read", "write"];

/// 伺服器啟動時與工具、權限有關的旗標。
pub struct HostTools {
    permission_mode: Option<PermissionMode>,
    permission_prompts: Option<PermissionPrompts>,
    allowed: Vec<String>,
    disallowed: Vec<String>,
    tools: Vec<String>,
    restricted: bool,
    safe_mode: bool,
    bare: bool,
}

impl HostTools {
    pub(crate) fn from_args(args: &Args) -> Self {
        Self {
            permission_mode: args.permission_mode,
            permission_prompts: args.permission_prompts,
            allowed: args.allowed_tools.clone(),
            disallowed: args.disallowed_tools.clone(),
            tools: args.tools.clone(),
            restricted: args.restricted,
            safe_mode: args.safe_mode,
            bare: args.bare,
        }
    }

    /// 載入設定；每條連線一次。
    pub(super) fn load(&self) -> SettingsReport {
        let mut report = Settings::load_with_report_bare(self.safe_mode, self.bare);
        if let Some(prompts) = self.permission_prompts {
            report.settings.permissions.prompts = prompts;
        }
        apply_permission_mode(&mut report.settings, self.permission_mode);
        report.settings = with_tool_rules(report.settings, &self.allowed, &self.disallowed);
        select_tools(&mut report.settings, &self.tools, self.restricted);
        only_ask(&mut report.settings);
        report
    }

    /// 開放工具時使用的工具與外掛 hook。
    pub(super) fn toolbox(&self, model: Arc<dyn Model>, settings: &Settings) -> Toolbox {
        // `bare` 的 Bash 不能在背景執行，逾時就停止：背景命令的結果屬於整個行程，會送到別的連線。
        let mut agent = Agent::new(model, Arc::new(Settings { bare: true, ..settings.clone() }));
        load_installed_plugins(&mut agent, self.safe_mode, self.bare);
        let hooks = agent.plugin_hooks();
        agent.tools.retain(|name, _| AVAILABLE.contains(&name.as_str()) && !builtin_fully_denied(settings, name));
        Toolbox { tools: agent.tools, hooks }
    }
}

/// 只保留能收緊權限的設定。能自動核准的設定在遠端會話一律無效（FR-047-07、FR-047-11）；
/// deny 與 ask 規則、沙箱、hook、`plan` 與 `dontAsk` 照常生效。
fn only_ask(settings: &mut Settings) {
    let permissions = &mut settings.permissions;
    permissions.allow.clear();
    permissions.headless = false;
    permissions.remote = true;
    permissions.prompt_tool = None;
    permissions.mode = match permissions.mode {
        PermissionMode::Plan => PermissionMode::Plan,
        PermissionMode::DontAsk => {
            // 沒有預先核准的工具，也不詢問：全部拒絕。
            permissions.prompts = PermissionPrompts::Deny;
            PermissionMode::DontAsk
        }
        _ => PermissionMode::Manual,
    };
    if permissions.prompts == PermissionPrompts::Auto {
        permissions.prompts = PermissionPrompts::User;
    }
}

pub(super) struct Toolbox {
    tools: HashMap<String, Arc<dyn Tool>>,
    hooks: Vec<oh_my_moda_hooks::PluginHooks>,
}

impl Toolbox {
    /// 交給 `agentic_loop` 使用。
    pub(super) fn give_to(&self, agentic_loop: &mut AgenticLoop) {
        agentic_loop.tools = self.tools.clone();
        agentic_loop.set_plugin_hooks(self.hooks.clone());
    }
}

#[cfg(test)]
mod tests;
