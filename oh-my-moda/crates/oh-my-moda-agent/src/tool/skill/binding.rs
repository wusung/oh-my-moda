//! 把技能目錄接到 agent：每次執行前載入目錄，並讓 subagent 沿用父 agent 的外掛技能。

use super::{SkillTool, SKILL_TOOL_NAME};
use crate::agent::Agent;
use crate::skill_catalog::{SkillCatalog, SkillRoots};
use crate::tool::{AgentTool, Tool};
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

impl Agent {
    /// 載入此 agent 可用的技能目錄（`Skill` 工具與技能清單共用）。
    pub fn load_skill_catalog(&self) -> SkillCatalog {
        let configured = &self.settings.skills;
        let roots = SkillRoots {
            home: dirs::home_dir(),
            cwd: crate::exec_cwd::current().unwrap_or_default(),
            configured: configured.paths.iter().filter(|_| configured.auto_load).map(PathBuf::from).collect(),
            plugins: self.loaded_plugins.iter().map(|p| p.skill_dirs()).collect(),
        };
        SkillCatalog::load(&roots, &self.settings.skill_overrides)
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
                catalog.warnings().iter().for_each(|w| eprintln!("[debug] skills: {w}"));
            }
            tool.set_catalog(Arc::new(catalog));
        }
        let inherited = skill.is_some().then(|| self.loaded_plugins.clone());
        if let Some(agent_tool) = tools.get("Agent").and_then(|t| t.as_any().downcast_ref::<AgentTool>()) {
            agent_tool.set_parent_plugins(inherited);
            agent_tool.set_parent_mcp(self.mcp.clone()); // D-292
        }
        tools
    }

    /// 建立 subagent 時沿用父 agent 的外掛技能；父 agent 沒有 `Skill`（`None`）則 subagent 也沒有。
    pub(crate) fn inherit_skills(&mut self, parent_plugins: Option<Vec<crate::plugin::LoadedPluginSet>>) {
        match parent_plugins {
            Some(plugins) => self.loaded_plugins = plugins,
            None => {
                self.tools.remove(SKILL_TOOL_NAME);
            }
        }
    }
}
