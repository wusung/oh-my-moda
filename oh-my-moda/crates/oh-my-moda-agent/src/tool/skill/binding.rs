//! 把技能目錄接到 agent：每次執行前載入目錄，並讓 subagent 沿用父 agent 的外掛技能。

use super::{SkillTool, SKILL_TOOL_NAME};
use crate::agent::Agent;
use crate::skill_catalog::{SkillCatalog, SkillRoots};
use crate::tool::{AgentTool, Tool};
use oh_my_moda_config::path_rules::Roots;
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl Agent {
    /// 載入此 agent 可用的技能目錄（`Skill` 工具與技能清單共用）。
    pub fn load_skill_catalog(&self) -> SkillCatalog {
        // FR-051-10：safe mode 不載入使用者、專案、外掛的技能與自訂命令（ommd 目前沒有內建技能）。
        if oh_my_moda_config::safe_mode::active() {
            return SkillCatalog::default();
        }
        let configured = &self.settings.skills;
        let cwd = crate::exec_cwd::current().unwrap_or_default();
        let variables = self.skill_variables(&cwd);
        let roots = SkillRoots {
            home: dirs::home_dir(),
            cwd,
            configured: configured.paths.iter().filter(|_| configured.auto_load).map(PathBuf::from).collect(),
            plugins: self.loaded_plugins.iter().map(|p| p.skill_dirs()).collect(),
            variables,
        };
        SkillCatalog::load(&roots, &self.settings.skill_overrides)
    }

    /// 所有技能內文共用的 `${名稱}`。
    pub(crate) fn skill_variables(&self, cwd: &Path) -> Vec<(&'static str, String)> {
        // 會話起始目錄，同 hook 的 `CLAUDE_PROJECT_DIR`：執行中切換 worktree 不改變。
        let project = Roots::current(cwd, None).start.to_string_lossy().into_owned();
        let mut variables = vec![("CLAUDE_PROJECT_DIR", project)];
        variables.extend(self.skill_session().map(|id| ("CLAUDE_SESSION_ID", id)));
        variables
    }

    fn skill_tool(&self) -> Option<&SkillTool> {
        self.tools.get(SKILL_TOOL_NAME).and_then(|t| t.as_any().downcast_ref())
    }

    /// 會話 id；子代理用主會話的。
    fn skill_session(&self) -> Option<String> {
        let inherited = || self.skill_tool().and_then(|t| t.parent_session.lock().unwrap().clone());
        self.session_id.map(|id| id.to_string()).or_else(inherited)
    }

    /// 本次執行的工具表：`Skill` 已帶入最新目錄；被 deny `Skill` 時移除。
    pub(crate) fn tools_for_run(&self) -> HashMap<String, Arc<dyn Tool>> {
        let mut tools = self.tools.clone();
        if builtin_fully_denied(&self.settings, SKILL_TOOL_NAME) {
            tools.remove(SKILL_TOOL_NAME);
        }
        let skill = tools.get(SKILL_TOOL_NAME).and_then(|t| t.as_any().downcast_ref::<SkillTool>());
        if let Some(tool) = skill {
            let catalog = self.load_skill_catalog();
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                catalog.warnings().iter().for_each(|w| oh_my_moda_config::terminal_output::print(|| eprintln!("[debug] skills: {w}")));
            }
            tool.set_catalog(Arc::new(catalog));
        }
        if let Some(agent_tool) = tools.get("Agent").and_then(|t| t.as_any().downcast_ref::<AgentTool>()) {
            // 外掛 hook 不依賴 `Skill`：外掛一律沿用；`Skill` 只決定 subagent 是否有技能工具。
            agent_tool.set_parent_plugins(self.loaded_plugins.clone(), skill.is_some());
            agent_tool.set_parent_mcp(self.mcp.clone()); // D-292
        }
        tools
    }

    /// 建立 subagent 時沿用父 agent 的外掛（hook 與技能）與會話 id；父 agent 沒有 `Skill` 則 subagent 也沒有技能工具。
    pub(crate) fn inherit_skills(
        &mut self,
        parent_plugins: Vec<crate::plugin::LoadedPluginSet>,
        parent_has_skill: bool,
        parent_session: Option<String>,
    ) {
        self.loaded_plugins = parent_plugins;
        if !parent_has_skill {
            self.tools.remove(SKILL_TOOL_NAME);
        }
        if let Some(tool) = self.skill_tool() {
            *tool.parent_session.lock().unwrap() = parent_session;
        }
    }
}
