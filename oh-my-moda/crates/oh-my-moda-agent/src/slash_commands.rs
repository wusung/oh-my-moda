use crate::agent::Agent;
use crate::code_review::background::BackgroundReviews;
use crate::code_review::git::ReviewEnv;
use crate::skills::{self, SkillDefinition};
use crate::subagent::{IsolationMode, SubagentManager};
use oh_my_moda_config::permission_rules::writable_settings_path;
use oh_my_moda_config::settings::{inspect_permission_rules, PermissionMode, Settings};
use oh_my_moda_config::settings::statusline;
use oh_my_moda_config::output_style::DEFAULT_STYLE;
use oh_my_moda_config::permission_rules::{self, AddOutcome, RuleList};
use std::collections::HashMap;
use std::borrow::Borrow;
use std::fmt::Write;
use std::path::PathBuf;
use uuid::Uuid;
use anyhow::Result;
use std::sync::{Arc, Mutex};
use oh_my_moda_model::Model;

pub mod login;
pub mod logout;
pub mod mcp;
pub mod output_style;
pub mod permission_mode;
pub mod registry;
pub mod tasks;
mod top_level_skill;
pub use top_level_skill::{run_skill_shell, skill_prompt, skill_refusal, ShellSkill, SkillPrompt, is_user_defined};

/// 清除畫面並把游標移到左上角（`/clear`）。
pub const CLEAR_SCREEN: &str = "\x1b[2J\x1b[1;1H";

/// A skill that has been loaded (validated) in this session.
struct LoadedSkill {
    definition: SkillDefinition,
}

/// Manages the lifecycle of skills for an agent and handles slash commands.
pub struct SkillManager {
    /// The set of loaded skills, keyed by skill name.
    loaded_skills: HashMap<String, LoadedSkill>,
    /// 外掛中已通過檢查的技能（D-131）。只以這份登記查找，不搜尋外掛目錄，
    /// 否則載入時略過的技能（例：符號連結離開外掛）仍會被找到。
    plugin_skills: Vec<SkillDefinition>,
    /// Configuration for skill loading.
    pub config: oh_my_moda_config::settings::SkillsSettings,
    /// 頂層 `/<名稱>` 是否查使用者與專案的技能、命令；`--disable-slash-commands` 與 safe mode 為 false（D-320）。
    pub discover: bool,
    /// 背景執行中的 `/code-review`／`/review` 與完成通知。
    pub background_reviews: BackgroundReviews,
}

/// `/statusline` 參數解析（純函數，不觸及檔案系統）：
/// - 無參數 → `Show`（顯示目前設定）
/// - 單一的 delete/clear/remove → `Remove`（移除 statusLine）
/// - 其餘 → `Set(描述)`，描述為 `parts[1..]` 以空白連接的完整文字（多字描述皆寫入）
#[derive(Debug, Clone, PartialEq, Eq)]
enum StatusLineAction {
    Show,
    Remove,
    Set(String),
}

fn parse_statusline_args(parts: &[&str]) -> StatusLineAction {
    match parts.get(1).copied() {
        None => StatusLineAction::Show,
        Some(desc) if matches!(desc, "delete" | "clear" | "remove") && parts.len() == 2 => {
            StatusLineAction::Remove
        }
        _ => StatusLineAction::Set(parts[1..].join(" ")),
    }
}

impl SkillManager {
    /// Create a new SkillManager with the given configuration.
    pub fn new(config: oh_my_moda_config::settings::SkillsSettings) -> Self {
        Self {
            loaded_skills: HashMap::new(),
            plugin_skills: Vec::new(),
            config,
            discover: true,
            background_reviews: BackgroundReviews::default(),
        }
    }

    fn search_paths(&self) -> Vec<PathBuf> {
        self.config.paths.iter().map(PathBuf::from).collect()
    }

    /// 依名稱找技能：先找設定的搜尋路徑，再找外掛登記的技能（技能名稱優先，其次目錄名稱）。
    fn find_skill(&self, name: &str) -> anyhow::Result<SkillDefinition> {
        skills::find_skill(&self.search_paths(), name).or_else(|e| {
            let by_name = self.plugin_skills.iter().find(|s| s.name == name);
            let by_dir = || self.plugin_skills.iter().find(|s| s.dir.file_name().is_some_and(|d| d == name));
            by_name.or_else(by_dir).cloned().ok_or(e)
        })
    }

    /// 依名稱解析技能定義：已載入者優先，其次搜尋路徑與外掛登記（與 `/skill <名稱>` 同一路徑）。
    pub fn resolve_skill(&self, name: &str) -> Option<SkillDefinition> {
        self.loaded_skills.get(name).map(|l| l.definition.clone()).or_else(|| self.find_skill(name).ok())
    }

    /// Load a skill from a directory.
    pub async fn load_skill(&mut self, skill_dir: &std::path::Path, _agent: &mut Agent) -> anyhow::Result<()> {
        let definition = skills::load_skill_from_dir(skill_dir)?;
        let skill_name = definition.name.clone();

        if self.loaded_skills.contains_key(&skill_name) {
            anyhow::bail!("Skill '{}' is already loaded", skill_name);
        }
        self.loaded_skills.insert(skill_name, LoadedSkill { definition });
        Ok(())
    }

    /// Register an already-validated skill definition (e.g. loaded from a
    /// plugin bundle) as available in this session.
    pub fn register_loaded_skill(&mut self, definition: SkillDefinition) -> anyhow::Result<()> {
        if self.loaded_skills.contains_key(&definition.name) {
            anyhow::bail!("Skill '{}' is already loaded", definition.name);
        }
        self.loaded_skills
            .insert(definition.name.clone(), LoadedSkill { definition });
        Ok(())
    }

    /// 登記外掛中已通過檢查的技能：本會話可用，`/skill remove` 後也能再載入。
    /// 裸名 `<技能>` 作為 `loaded_skills` 鍵，由先登記者擁有（REQ-291 AC-291-16b、
    /// REQ-311 FR-311-03）；同一裸名再次登記時保留第一份定義，不覆寫也不失敗。
    /// 跨外掛的同名技能在目錄層以 `<外掛>:<技能>` 並存（見 skill_catalog），Skill 工具
    /// 以全名載入各自，裸名與 `/名稱` 皆指向第一個載入者。同名衝突的去重與警告
    /// 由 [`Agent::load_plugin_inner`] 負責。
    pub fn register_plugin_skill(&mut self, definition: SkillDefinition, _plugin_name: &str) -> anyhow::Result<()> {
        if !self.loaded_skills.contains_key(&definition.name) {
            self.loaded_skills
                .insert(definition.name.clone(), LoadedSkill { definition: definition.clone() });
        }
        self.plugin_skills.push(definition);
        Ok(())
    }

    /// Unload a skill by name.
    pub async fn unload_skill(&mut self, skill_name: &str, _agent: &mut Agent) -> anyhow::Result<()> {
        self.loaded_skills
            .remove(skill_name)
            .ok_or_else(|| anyhow::anyhow!("Skill '{}' is not loaded", skill_name))?;
        Ok(())
    }

    /// List all loaded skills.
    pub fn list_loaded_skills(&self) -> Vec<String> {
        let mut names: Vec<String> = self.loaded_skills.keys().cloned().collect();
        names.sort();
        names
    }

    /// Attempt to load a skill by name from the configured skill paths or the loaded plugins.
    pub async fn load_skill_by_name(&mut self, skill_name: &str, _agent: &mut Agent) -> anyhow::Result<()> {
        let skill = self.find_skill(skill_name)?;
        self.register_loaded_skill(skill)
    }

    /// Execute a skill by name with the given arguments (FR-007-01/03, AC-007-01/02/03).
    pub async fn execute_skill_by_name(&self, skill_name: &str, args: &[String]) -> String {
        // Skills registered in this session (e.g. loaded via --plugin-dir) take
        // precedence; they may live in directories whose name does not match
        // the skill name.
        let skill = if let Some(loaded) = self.loaded_skills.get(skill_name) {
            loaded.definition.clone()
        } else {
            match self.find_skill(skill_name) {
                Ok(s) => s,
                Err(e) => return format!("Failed to load skill '{skill_name}': {e}"),
            }
        };
        match skills::execute_skill(&skill, args).await {
            Ok(output) => output,
            Err(e) => format!("Skill '{skill_name}' failed: {e}"),
        }
    }

    /// List all installed (on-disk) skills across the configured paths and loaded plugins (AC-007-04).
    pub fn list_installed_skills(&self) -> (Vec<SkillDefinition>, Vec<String>) {
        let (mut installed, warnings) = skills::list_installed_skills(&self.search_paths());
        for skill in &self.plugin_skills {
            if !installed.iter().any(|s| s.name == skill.name) {
                installed.push(skill.clone());
            }
        }
        installed.sort_by(|a, b| a.name.cmp(&b.name));
        (installed, warnings)
    }

    /// Automatically load skills from configured paths if auto_load is enabled.
    pub async fn auto_load_skills(&mut self, _agent: &mut Agent) -> anyhow::Result<()> {
        if !self.config.auto_load {
            return Ok(());
        }
        let paths = self.search_paths();
        let (installed, _warnings) = skills::list_installed_skills(&paths);
        for skill in installed {
            self.loaded_skills
                .entry(skill.name.clone())
                .or_insert(LoadedSkill { definition: skill });
        }
        Ok(())
    }

    /// Handle a slash command.
    /// Returns Some(response) if the command was recognized, None otherwise.
    pub async fn handle_slash_command(&mut self, command: &str, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() || !parts[0].starts_with('/') {
            return Ok(None);
        }

        // 名稱以判定表為準（REQ-296 NFR-296-02）：不在表內的落入 `Unknown command`。
        match registry::find(parts[0]).map_or("", |c| c.name) {
            "/skill" => self.handle_skill_subcommand(parts, agent).await,
            "/agent" => self.handle_agent_subcommand(parts, agent).await,
            "/help" => Ok(Some(self.get_help())),
            "/exit" | "/quit" => Ok(Some("Goodbye!".to_string())),
            "/config" => {
                // Just show the config
                Ok(Some(format!("{:#?}", agent.settings)))
            }
            "/context" => Ok(Some(crate::context_command::agent_context_output(agent, parts.get(1) == Some(&"all")))),
            "/keybindings" => Ok(Some(oh_my_moda_config::settings::keybindings::keybindings_command_output())),
            "/login" => match login::handle(&parts) {
                login::Outcome::Done(text) => Ok(Some(text)),
                login::Outcome::ChatGpt => Ok(Some(
                    "請在終端機執行：ommd auth login --provider chatgpt".to_string(),
                )),
            },
            "/mcp" => Ok(Some(mcp::handle(agent))),
            "/logout" => Ok(Some(logout::handle(&parts))),
            "/output-style" => self.handle_output_style(parts, agent).await,
            "/permission-mode" => permission_mode::handle_permission_mode(parts, agent).await,
            "/plan" => self.handle_plan(parts, agent).await,
            "/permissions" => self.handle_permissions(parts, agent).await,
            // 互動模式由 CLI 的 session_switch 先處理（切換會話）；這裡只有清畫面。
            "/clear" | "/new" | "/reset" => Ok(Some(CLEAR_SCREEN.to_string())),
            "/code-review" => self.background_reviews.start(&parts, agent.model.clone(), ReviewEnv::from_cwd()).map(Some),
            "/copy" => crate::copy_command::handle_copy_command(parts, agent).await,
            "/debug" => Ok(Some(oh_my_moda_config::debug::status().trim_end().to_string())), // REQ-016 FR-016-06
            "/review" => self.background_reviews.start(&parts, agent.model.clone(), ReviewEnv::from_cwd()).map(Some),
            "/run" => self.handle_run(parts, agent).await,
            "/skill-doctor" => Ok(Some(self.handle_skill_doctor())),
            "/statusline" => self.handle_statusline(parts, agent).await,
            "/tasks" => Ok(Some(tasks::run().await)),
            "/teleport" => self.handle_teleport_subcommand(parts, agent).await,
            _ => Ok(Some(self.run_top_level_skill_or_unknown(&parts).await)),
        }
    }

    /// 頂層 `/<名稱>`（不在判定表內）：與 `/skill <名稱>` 共用 [`Self::execute_skill_by_name`] 的查找路徑；
    /// 找不到技能時回 `Unknown command`。
    async fn run_top_level_skill_or_unknown(&self, parts: &[&str]) -> String {
        let name = parts[0].strip_prefix('/').unwrap_or(parts[0]);
        if self.loaded_skills.contains_key(name) || self.find_skill(name).is_ok() {
            let args: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();
            return self.execute_skill_by_name(name, &args).await;
        }
        format!("Unknown command: {}", parts[0])
    }

    /// Handle skill subcommands (load, list, remove, available, help) and
    /// `/skill <name> [args...]` to execute a skill (AC-007-01).
    async fn handle_skill_subcommand(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        match parts.get(1) {
            Some(&"load") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /skill load <skill_name>".to_string()));
                }
                let skill_name = parts[2];
                match self.load_skill_by_name(skill_name, agent).await {
                    Ok(_) => Ok(Some(format!("Skill '{}' loaded successfully", skill_name))),
                    Err(e) => Ok(Some(format!("Failed to load skill '{}': {}", skill_name, e))),
                }
            }
            Some(&"list") => {
                let loaded = self.list_loaded_skills();
                if loaded.is_empty() {
                    Ok(Some("No skills loaded".to_string()))
                } else {
                    Ok(Some(format!("Loaded skills: {}", loaded.join(", "))))
                }
            }
            Some(&"available") | Some(&"installed") => {
                let (installed, warnings) = self.list_installed_skills();
                if installed.is_empty() && warnings.is_empty() {
                    return Ok(Some(format!(
                        "No skills installed (searched: {})",
                        self.search_paths()
                            .iter()
                            .map(|p| p.display().to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )));
                }
                let mut out = String::from("Installed skills:\n");
                for skill in &installed {
                    let kind = if skill.is_executable() { "script" } else { "prompt" };
                    out.push_str(&format!("  {} - {} [{}] ({})\n", skill.name, skill.description, kind, skill.dir.display()));
                }
                for w in &warnings {
                    out.push_str(&format!("  warning: skipped {w}\n"));
                }
                Ok(Some(out.trim_end().to_string()))
            }
            Some(&"remove") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /skill remove <skill_name>".to_string()));
                }
                let skill_name = parts[2];
                match self.unload_skill(skill_name, agent).await {
                    Ok(_) => Ok(Some(format!("Skill '{}' unloaded successfully", skill_name))),
                    Err(e) => Ok(Some(format!("Failed to unload skill '{}': {}", skill_name, e))),
                }
            }
            Some(&"help") => Ok(Some(
                "Skill commands:\n\
                /skill <name> [args...] - Execute a skill (or print its prompt if it has no script)\n\
                /skill load <skill_name> - Load (validate) a skill from the configured skill paths\n\
                /skill list - List all loaded skills\n\
                /skill available - List all installed skills found in the configured paths\n\
                /skill remove <skill_name> - Unload a skill\n\
                /skill help - Show this help message"
                    .to_string(),
            )),
            // `/skill <name> [args...]` — execute the skill (AC-007-01/02/03).
            Some(name) if !name.starts_with('/') => {
                let args: Vec<String> = parts[2..].iter().map(|s| s.to_string()).collect();
                Ok(Some(self.execute_skill_by_name(name, &args).await))
            }
            _ => Ok(Some(
                "Unknown skill subcommand. Use /skill help for usage information.".to_string(),
            )),
        }
    }

    /// Handle the /output-style command (REQ-075 / FR-075-02).
    /// No args: list available styles, marking the current one.
    /// With arg: switch style (case-insensitive), persist to .claude/settings.local.json.
    async fn handle_output_style(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() == 1 {
            let current = agent.settings.output_style.as_deref().unwrap_or(DEFAULT_STYLE);
            return Ok(Some(output_style::list_output_styles(&agent.output_styles, current)));
        }
        let name = match output_style::resolve_output_style(&agent.output_styles, parts[1]) {
            Ok(name) => name,
            Err(msg) => return Ok(Some(msg)),
        };
        agent.set_output_style(Some(name.clone()));
        if let Err(e) = output_style::write_output_style_local_settings(&name) {
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: failed to persist output style to .claude/settings.local.json: {e}"));
        }
        Ok(Some(format!(
            "Output style switched to {}. Takes effect on the next message.",
            name
        )))
    }

    /// Handle the /plan command.
    async fn handle_plan(&self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() == 1 {
            // Toggle plan mode via shared PlanModeState (FR-203-05).
            if agent.plan_mode.get() == PermissionMode::Plan {
                agent.plan_mode.set(PermissionMode::Manual);
                Ok(Some("Exited plan mode. Switched to manual mode.".to_string()))
            } else {
                agent.plan_mode.set(PermissionMode::Plan);
                Ok(Some("Enabled plan mode. Read-only tools run normally; use ExitPlanMode to submit your plan for approval.".to_string()))
            }
        } else {
            Ok(Some("Usage: /plan - Toggle plan mode".to_string()))
        }
    }

    /// Handle the /permissions command (SA-125 / REQ-116): list permission
    /// rules with validation status, or add/remove a rule in the writable
    /// settings file. Invalid rules are refused with an actionable reason and
    /// are never written to any settings layer (FR-116-01..04).
    async fn handle_permissions(&self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        match parts.get(1).copied() {
            None | Some("list") => {
                let inspection = inspect_permission_rules();
                let mut out = oh_my_moda_config::tool_rules::render_tool_rules(&agent.settings); // REQ-013 FR-013-05
                out.push_str(&oh_my_moda_config::add_dir::render()); // REQ-015 FR-015-05
                out.push_str(&permission_rules::render_inspection(&inspection));
                // REQ-173：追加閘門狀態行（啟用時含來源；未啟用時明示未啟用）。
                let st = &agent.settings;
                out.push_str(&oh_my_moda_config::permission_gate::render_gate_lines(&st.disable_bypass_gate, &st.disable_auto_gate));
                Ok(Some(out))
            }
            Some("add") | Some("remove") => {
                let adding = parts[1] == "add";
                let list = match parts.get(2).map(|s| s.to_ascii_lowercase()) {
                    Some(l) if l == "allow" => RuleList::Allow,
                    Some(l) if l == "deny" => RuleList::Deny,
                    _ => {
                        return Ok(Some(
                            "用法：/permissions add|remove <allow|deny> <rule>\n例：/permissions add deny Bash(rm -rf *)".to_string(),
                        ))
                    }
                };
                let rule = parts.get(3..).map(|r| r.join(" ")).unwrap_or_default();
                let rule = rule.trim().to_string();
                if rule.is_empty() {
                    return Ok(Some(
                        "請提供規則，例：/permissions add deny Bash(rm -rf *)".to_string(),
                    ));
                }
                let target = permission_rules::writable_settings_path();
                if adding {
                    // 先驗證再寫入；無效規則一律拒絕（FR-116-01/04）。
                    match permission_rules::add_rule_to_file(&target, list, &rule) {
                        Ok(AddOutcome::Added) => Ok(Some(format!(
                            "已新增 {} 規則 '{}' 至 {}（下次啟動生效）",
                            list,
                            rule,
                            target.display()
                        ))),
                        Ok(AddOutcome::AlreadyPresent) => Ok(Some(format!(
                            "規則 '{}' 已存在於 {}，未重複新增",
                            rule,
                            target.display()
                        ))),
                        Err(e) => Ok(Some(format!("拒絕：{e}\n未寫入任何 settings 檔案。"))),
                    }
                } else {
                    // 允許移除無效規則（使用者需要清理過時設定）。
                    match permission_rules::remove_rule_from_file(&target, list, &rule) {
                        Ok(true) => Ok(Some(format!(
                            "已從 {} 移除 {} 規則 '{}'",
                            target.display(),
                            list,
                            rule
                        ))),
                        Ok(false) => Ok(Some(format!(
                            "{} 的 {} 清單中找不到規則 '{}'",
                            target.display(),
                            list,
                            rule
                        ))),
                        Err(e) => Ok(Some(format!("移除失敗：{e}"))),
                    }
                }
            }
            Some("help") | Some("-h") | Some("--help") => Ok(Some(
                "Permissions commands:\n\
                /permissions [list] - 列出所有規則（無效規則標示「將被略過」）\n\
                /permissions add <allow|deny> <rule> - 新增規則（先驗證，無效則拒絕）\n\
                /permissions remove <allow|deny> <rule> - 移除規則\n\
                規則語法：Bash(rm -rf *)、Read(~/src/**) 等 Tool(pattern)；裸工具名（如 Bash）亦可"
                    .to_string(),
            )),
            Some(other) => Ok(Some(format!(
                "未知的 /permissions 子指令：{other}（可用：list、add、remove、help）"
            ))),
        }
    }

    /// Handle agent subcommands (list, create, terminate, send).
    async fn handle_agent_subcommand(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        match parts.get(1) {
            Some(&"list") => {
                let subagents = agent.subagent_manager.list_subagents();
                if subagents.is_empty() {
                    Ok(Some("No subagents running".to_string()))
                } else {
                    let mut output = String::from("Running subagents:\n");
                    for subagent in subagents {
                        output.push_str(&format!(
                            "  ID: {}, Type: {}, Isolation: {:?}, Status: {:?}\n",
                            subagent.id, subagent.agent_type, subagent.isolation, subagent.status
                        ));
                    }
                    Ok(Some(output))
                }
            }
            Some(&"create") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /agent create <agent_type> [isolation]".to_string()));
                }
                let agent_type = parts[2];
                let isolation = match parts.get(3) {
                    Some(&"worktree") => Some(IsolationMode::Worktree),
                    Some(&"remote") => Some(IsolationMode::Remote),
                    Some(&"none") => Some(IsolationMode::None),
                    _ => None,
                };
                match agent.subagent_manager.create_subagent(agent_type, isolation) {
                    Ok(id) => Ok(Some(format!("Created subagent with ID: {}", id))),
                    Err(e) => Ok(Some(format!("Failed to create subagent: {}", e))),
                }
            }
            Some(&"terminate") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /agent terminate <uuid>".to_string()));
                }
                let id_str = parts[2];
                let id = Uuid::parse_str(id_str)
                    .map_err(|_| anyhow::anyhow!("Invalid UUID format: {}", id_str))?;
                match agent.subagent_manager.terminate_subagent(&id) {
                    Ok(_) => Ok(Some(format!("Terminated subagent: {}", id))),
                    Err(e) => Ok(Some(format!("Failed to terminate subagent: {}", e))),
                }
            }
            Some(&"send") => {
                if parts.len() < 4 {
                    return Ok(Some("Usage: /agent send <uuid> <message>".to_string()));
                }
                let id_str = parts[2];
                let id = Uuid::parse_str(id_str)
                    .map_err(|_| anyhow::anyhow!("Invalid UUID format: {}", id_str))?;
                let refusal = crate::tool::sendmessage::refusal(&agent.subagent_manager, &id);
                Ok(Some(format!("Failed to send message: {refusal}")))
            }
            Some(&"types") => {
                let types = agent.subagent_manager.list_agent_types();
                if types.is_empty() {
                    Ok(Some("No agent types registered".to_string()))
                } else {
                    let mut output = String::from("Available agent types:\n");
                    for agent_type in types {
                        output.push_str(&format!(
                            "  {}: {}\n",
                            agent_type.name, agent_type.description
                        ));
                    }
                    Ok(Some(output))
                }
            }
            Some(&"help") => Ok(Some(
                "Agent management commands:\n\
                /agent list - List all running subagents\n\
                /agent create <agent_type> [isolation] - Create a new subagent\n\
                /agent terminate <uuid> - Terminate a subagent\n\
                /agent send <uuid> <message> - Send a message to a subagent\n\
                /agent types - List available agent types\n\
                /agent help - Show this help message"
                    .to_string(),
            )),
            _ => Ok(Some(
                "Unknown agent subcommand. Use /agent help for usage information.".to_string(),
            )),
        }
    }

    /// Handle the /teleport command.
    async fn handle_teleport_subcommand(&self, parts: Vec<&str>, _agent: &mut Agent) -> anyhow::Result<Option<String>> {
        // For now, just return a placeholder response
        Ok(Some(format!("Teleport command invoked with args: {:?}", &parts[1..])))
    }

    /// Handle the /run command.
    /// Executes the given command using the BashTool.
    async fn handle_run(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() < 2 {
            return Ok(Some("Usage: /run <command>".to_string()));
        }
        let command = parts[1..].join(" ");
        // Get the BashTool from the agent's tools
        if let Some(tool) = agent.tools.borrow().get("bash") {
            let args = serde_json::json!({ "command": command });
            match tool.invoke(args).await {
                Ok(result) => {
                    let stdout = result.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
                    let stderr = result.get("stderr").and_then(|v| v.as_str()).unwrap_or("");
                    let status = result.get("status").and_then(|v| v.as_i64()).unwrap_or(-1);
                    let output = format!("Exit status: {}\nSTDOUT:\n{}\nSTDERR:\n{}", status, stdout, stderr);
                    Ok(Some(output))
                }
                Err(e) => Ok(Some(format!("Failed to execute command: {}", e))),
            }
        } else {
            Ok(Some("BashTool not available".to_string()))
        }
    }

    /// Handle the /skill-doctor command.
    /// Returns detailed information about loaded skills.
    fn handle_skill_doctor(&self) -> String {
        let loaded = self.list_loaded_skills();
        if loaded.is_empty() {
            return "No skills loaded.".to_string();
        }
        let mut output = String::from("Loaded skills:\n");
        for skill_name in loaded {
            if let Some(loaded_skill) = self.loaded_skills.get(&skill_name) {
                let d = &loaded_skill.definition;
                output.push_str(&format!("- {}:\n", d.name));
                output.push_str(&format!("  Description: {}\n", d.description));
                output.push_str(&format!("  Path: {}\n", d.dir.display()));
                match &d.script_path {
                    Some(s) => output.push_str(&format!("  Script: {}\n", s.display())),
                    None => output.push_str("  Script: <none, prompt-only>\n"),
                }
                output.push_str("  Tools: <none>\n");
            }
        }
        output
    }

    /// Handle the /statusline command (REQ-076 / FR-076-05)。
    /// `/statusline <描述>` 產生狀態列腳本並寫入 `statusLine` 設定；
    /// `/statusline delete|clear|remove` 移除 `statusLine` 設定；
    /// 不帶參數時顯示目前設定。
    async fn handle_statusline(&self, parts: Vec<&str>, _agent: &mut Agent) -> anyhow::Result<Option<String>> {
        let path = writable_settings_path();
        let response = match parse_statusline_args(&parts) {
            StatusLineAction::Show => match statusline::read_settings_object(&path) {
                Ok(root) => match root.get("statusLine") {
                    Some(sl) => format!("statusLine：{}", serde_json::to_string(sl)?),
                    None => "目前未設定 statusLine。".to_string(),
                },
                Err(e) => format!("讀取 settings 失敗：{e}"),
            },
            StatusLineAction::Remove => match statusline::remove_status_line(&path) {
                Ok(true) => "statusLine 已從設定中移除。".to_string(),
                Ok(false) => "設定中原本無 statusLine，無須移除。".to_string(),
                Err(e) => format!("移除 statusLine 失敗：{e}"),
            },
            StatusLineAction::Set(desc) => match statusline::write_status_line(&path, &desc) {
                Ok(_) => format!("statusLine 已設定：{desc}"),
                Err(e) => format!("寫入 statusLine 失敗：{e}"),
            },
        };
        Ok(Some(response))
    }

    /// Get help text for slash commands.
    fn get_help(&self) -> String {
        let mut help = String::from("Available slash commands:\n");
        help.push_str("  /help - Show this help message\n");
        help.push_str("  /exit, /quit - Exit the agent\n");
        help.push_str("  /autocompact [<tokens>|<N>%|0|auto] - Show/set the auto-compact window (REQ-094)\n");
        help.push_str("  /clear [name] - Start a new conversation with empty context; name labels the previous one (use /resume to return); aliases /reset, /new\n");
        help.push_str("  /code-review [low|medium|high|xhigh|max] [target] [flags] - Review changes for bugs; alias /review (REQ-276)\n");
        help.push_str("  /copy [N] - Copy the last (or Nth-latest) assistant response to clipboard (REQ-095)\n");
        help.push_str("  /cost - 顯示 session 預估花費（與 /usage 相同，REQ-081）\n");
        help.push_str("  /debug - Show debug mode status, category filter and output (REQ-016)\n");
        help.push_str("  /goal [<condition>|clear] - Set/show/clear a session completion-condition loop (REQ-091)\n");
        help.push_str("  /compact [instructions] - Free up context by summarizing the conversation so far\n");
        help.push_str("  /run <command> - Execute a bash command\n");
        help.push_str("  /config - Show current configuration\n");
        help.push_str("  /config sessionRecap [on|off] - Show or toggle automatic session recap (REQ-092)\n");
        help.push_str("  /context - Visualize context window usage as a colored grid (REQ-080)\n");
        help.push_str("  /keybindings - Create or open ~/.claude/keybindings.json and list validation warnings (REQ-078)\n");
        help.push_str("  /login [provider] - Log in: pick a provider and paste an API key (hidden; REQ-221)\n");
        help.push_str("  /logout [provider] - Log out: remove stored credentials (REQ-221)\n");
        help.push_str("  /mcp - 顯示 MCP 伺服器狀態摘要（REQ-066 / REQ-122）\n");
        help.push_str("  /permission-mode [mode] - Get or set permission mode\n");
        help.push_str("  /plan - Toggle plan mode (readonly explore, write via ExitPlanMode approval)\n");
        help.push_str("  /permissions [list|add|remove] - List permission rules (invalid rules are marked) or add/remove one\n");
        help.push_str("  /skill-doctor - Show diagnostic information about loaded skills\n");
        help.push_str("  /statusline <描述> - 設定狀態列腳本並寫入 statusLine（REQ-076）\n");
        help.push_str("  /stats - 顯示 session 用量統計（與 /usage 相同，REQ-081）\n");
        help.push_str("  /status - 顯示版本、模型、帳號與連線狀態\n");
        help.push_str("  /agent ... - Manage subagents (see '/agent help')\n");
        help.push_str("  /skill ... - Manage and run skills (see '/skill help')\n");
        help.push_str("  /usage - 顯示 session 用量與預估花費（REQ-081）\n");
        help
    }
}

#[derive(Clone)]
pub struct SlashCommandHandler {
    agent: Arc<Mutex<Agent>>,
    /// 背景審查與完成通知；互動迴圈由此取出並注入主對話。
    pub background_reviews: BackgroundReviews,
    /// Currently active interactive session (if any); the CLI reads it through
    /// [`Self::session_id`] to show that session's usage.
    session_id: Option<Uuid>,
    /// `--disable-slash-commands`（REQ-027）：`/` 開頭的輸入不當作命令或技能。
    pub commands_disabled: bool,
}
impl SlashCommandHandler {
    /// 目前會話；CLI 的 `/usage`、`/cost`、`/stats` 讀這個會話的歷史（REQ-081）。
    pub fn session_id(&self) -> Option<Uuid> {
        self.session_id
    }

    /// Create a new SlashCommandHandler.
    ///
    /// The `model`, `settings`, and `subagent_manager` are required by the CLI
    /// but are not used directly in this implementation; they are kept for
    /// compatibility with the CLI's constructor.
    /// `session_id` is the currently active interactive session (if any).
    pub fn new(
        _model: &dyn Model,
        _settings: Settings,
        _subagent_manager: Arc<SubagentManager>,
        agent: Arc<Mutex<Agent>>,
        session_id: Option<Uuid>,
    ) -> Self {
        SlashCommandHandler {
            agent,
            background_reviews: BackgroundReviews::default(),
            session_id,
            commands_disabled: false,
        }
    }

    /// D-124：切換目前會話；之後 `/usage`、`/cost` 讀新會話的歷史。
    pub fn set_session(&mut self, session_id: Option<Uuid>) {
        self.session_id = session_id;
    }

    /// Handle a slash command input.
    ///
    /// Returns the output string if the command was recognized, or an error
    /// if the command was unknown or execution failed.
    pub async fn handle_command(
        &self,
        input: &str,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Clone the Arc to avoid holding the lock across the await point
        let agent_clone = self.agent.clone();
        // Extract what we need from the agent while holding the lock
        let (model, settings, subagent_manager, loaded_plugins, history_recorder, plan_mode, session_rules) = {
            let agent_lock = agent_clone.lock().expect("Failed to lock agent");
            (
                agent_lock.model.clone(),
                agent_lock.settings.clone(),
                agent_lock.subagent_manager.clone(),
                agent_lock.loaded_plugins.clone(),
                agent_lock.history_recorder.clone(),
                agent_lock.plan_mode.clone(),
                agent_lock.session_rules.clone(),
            )
        }; // lock is dropped here

        // Create a temporary agent for handling the command
        let mut temp_agent = Agent::new(model, settings);
        temp_agent.subagent_manager = subagent_manager;
        temp_agent.loaded_plugins = loaded_plugins;
        temp_agent.history_recorder = history_recorder;
        temp_agent.session_rules = session_rules; // SA-355 c-2a：會話內的「不再詢問」規則跨 slash 命令保留
        temp_agent.plan_mode = plan_mode; // FR-203-05：/plan、/permission-mode 須改到本 session 的模式
        // 暫存 agent 用完即丟；背景審查要登記在本 handler 的佇列。
        temp_agent.skill_manager.background_reviews = self.background_reviews.clone();

        // D-102：同步主會話的 skill_manager（loaded_skills、plugin_skills、config.paths）到 temp agent，
        // 讓斜線命令能找到經 --plugin-dir / --plugin-url / registry 載入的外掛技能。
        // SlashCommandHandler 與 SkillManager 同模組，可存取私有欄位 loaded_skills。
        {
            let live_agent = agent_clone.lock().expect("Failed to lock agent");
            temp_agent.mcp = live_agent.mcp.clone(); // `/mcp` 列出本次會話缺少的環境變數（REQ-299）
            temp_agent.skill_manager.config.paths = live_agent.skill_manager.config.paths.clone();
            temp_agent.skill_manager.plugin_skills = live_agent.skill_manager.plugin_skills.clone();
            for (name, loaded_skill) in &live_agent.skill_manager.loaded_skills {
                temp_agent.skill_manager.loaded_skills.insert(
                    name.clone(),
                    LoadedSkill {
                        definition: loaded_skill.definition.clone(),
                    },
                );
            }
        }

        // Delegate to the temporary agent's handle_slash_command method.
        let style = temp_agent.settings.output_style.clone();
        let loaded = temp_agent.skill_manager.list_loaded_skills();
        let result = temp_agent.handle_slash_command(input).await;
        // D-318：`/skill load`、`/skill remove` 改的是暫存 agent，有變動時寫回主會話；命令失敗也一樣。
        if temp_agent.skill_manager.list_loaded_skills() != loaded {
            let mut live = agent_clone.lock().expect("Failed to lock agent");
            live.skill_manager.loaded_skills = std::mem::take(&mut temp_agent.skill_manager.loaded_skills);
        }
        let result = result?;
        // D-159：`/output-style` 改的是暫存 agent，選定的風格要寫回主會話；鎖不跨 await。
        if temp_agent.settings.output_style != style {
            let mut live = agent_clone.lock().expect("Failed to lock agent");
            live.set_output_style(temp_agent.settings.output_style.clone());
        }
        match result {
            Some(r) => Ok(r),
            None => Err(format!("Unknown slash command: {}", input).into()),
        }
    }
}

#[cfg(test)]
mod tests;
