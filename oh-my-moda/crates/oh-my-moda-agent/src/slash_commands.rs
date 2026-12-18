use crate::agent::Agent;
use crate::cli_session_store::SessionStore;
use crate::history::{entry_tokens, estimate_tokens, read_history, HistoryEntry};
use crate::skills::{self, SkillDefinition};
use crate::subagent::{IsolationMode, SubagentManager};
use oh_my_moda_config::settings::{inspect_permission_rules, PermissionMode, Settings};
use oh_my_moda_config::output_style::{OutputStyleSet, DEFAULT_STYLE};
use oh_my_moda_config::permission_rules::{self, AddOutcome, RuleList};
use std::cmp::min;
use std::collections::HashMap;
use std::borrow::Borrow;
use std::fmt::Write;
use std::path::PathBuf;
use uuid::Uuid;
use anyhow::Result;
use std::sync::{Arc, Mutex};
use oh_my_moda_model::Model;
use serde_json::{Map, Value};

/// A skill that has been loaded (validated) in this session.
struct LoadedSkill {
    definition: SkillDefinition,
}

/// Manages the lifecycle of skills for an agent and handles slash commands.
pub struct SkillManager {
    /// The set of loaded skills, keyed by skill name.
    loaded_skills: HashMap<String, LoadedSkill>,
    /// Configuration for skill loading.
    pub config: oh_my_moda_config::settings::SkillsSettings,
}

impl SkillManager {
    /// Create a new SkillManager with the given configuration.
    pub fn new(config: oh_my_moda_config::settings::SkillsSettings) -> Self {
        Self {
            loaded_skills: HashMap::new(),
            config,
        }
    }

    fn search_paths(&self) -> Vec<PathBuf> {
        self.config.paths.iter().map(PathBuf::from).collect()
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

    /// Attempt to load a skill by name from the configured skill paths.
    pub async fn load_skill_by_name(&mut self, skill_name: &str, agent: &mut Agent) -> anyhow::Result<()> {
        let paths = self.search_paths();
        let skill = skills::find_skill(&paths, skill_name)?;
        if self.loaded_skills.contains_key(&skill.name) {
            anyhow::bail!("Skill '{}' is already loaded", skill.name);
        }
        // Validate (again) and store; `load_skill` does the bookkeeping.
        let dir = skill.dir.clone();
        self.load_skill(&dir, agent).await
    }

    /// Execute a skill by name with the given arguments (FR-007-01/03, AC-007-01/02/03).
    pub async fn execute_skill_by_name(&self, skill_name: &str, args: &[String]) -> String {
        // Skills registered in this session (e.g. loaded via --plugin-dir) take
        // precedence; they may live in directories whose name does not match
        // the skill name.
        let skill = if let Some(loaded) = self.loaded_skills.get(skill_name) {
            loaded.definition.clone()
        } else {
            let paths = self.search_paths();
            match skills::find_skill(&paths, skill_name) {
                Ok(s) => s,
                Err(e) => return format!("Failed to load skill '{skill_name}': {e}"),
            }
        };
        match skills::execute_skill(&skill, args).await {
            Ok(output) => output,
            Err(e) => format!("Skill '{skill_name}' failed: {e}"),
        }
    }

    /// List all installed (on-disk) skills across the configured paths (AC-007-04).
    pub fn list_installed_skills(&self) -> (Vec<SkillDefinition>, Vec<String>) {
        skills::list_installed_skills(&self.search_paths())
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

        match parts[0] {
            "/skill" => self.handle_skill_subcommand(parts, agent).await,
            "/agent" => self.handle_agent_subcommand(parts, agent).await,
            "/help" => Ok(Some(self.get_help())),
            "/exit" | "/quit" => Ok(Some("Goodbye!".to_string())),
            "/config" => {
                // Just show the config
                Ok(Some(format!("{:#?}", agent.settings)))
            }
            "/context" => self.handle_context_command(parts, agent).await,
            "/output-style" => self.handle_output_style(parts, agent).await,
            "/permission-mode" => self.handle_permission_mode(parts, agent).await,
            "/plan" => self.handle_plan(parts, agent).await,
            "/permissions" => self.handle_permissions(parts, agent).await,
            "/clear" => Ok(Some(self.handle_clear())),
            "/run" => self.handle_run(parts, agent).await,
            "/skill-doctor" => Ok(Some(self.handle_skill_doctor())),
            "/teleport" => self.handle_teleport_subcommand(parts, agent).await,
            _ => Ok(Some(format!("Unknown command: {}", parts[0]))),
        }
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

    /// Handle the /permission-mode command.
    async fn handle_permission_mode(&self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() == 1 {
            // Get current permission mode
            Ok(Some(format!("Current permission mode: {:?}", agent.settings.permissions.mode)))
        } else if parts.len() == 2 {
            // Set permission mode
            let new_mode = match parts[1].to_lowercase().as_str() {
                "manual" => PermissionMode::Manual,
                "plan" => PermissionMode::Plan,
                "accept" => PermissionMode::Accept,
                "auto" => PermissionMode::Auto,
                _ => return Err(anyhow::anyhow!("Invalid permission mode: {}", parts[1])),
            };
            agent.plan_mode.set(new_mode);
            Ok(Some(format!("Permission mode set to: {:?}", new_mode)))
        } else {
            Ok(Some("Too many arguments for /permission-mode".to_string()))
        }
    }

    /// Handle the /output-style command (REQ-075 / FR-075-02).
    /// No args: list available styles, marking the current one.
    /// With arg: switch style (case-insensitive), persist to .claude/settings.local.json.
    async fn handle_output_style(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() == 1 {
            let mut out = String::from("Output styles (* = current):\n");
            let current = agent.settings.output_style.as_deref().unwrap_or(DEFAULT_STYLE);
            for style in agent.output_styles.list() {
                let marker = if style.name == current { "* " } else { "  " };
                let desc = style.description.as_deref().map(|d| format!(" — {}", d)).unwrap_or_default();
                out.push_str(&format!("{}{}{}\n", marker, style.name, desc));
            }
            return Ok(Some(out));
        }
        let requested = parts[1];
        let name = match agent.output_styles.find(requested) {
            Some(style) => style.name.clone(),
            None => {
                return Ok(Some(format!(
                    "Unknown output style: {requested}. Run /output-style to list available styles."
                )))
            }
        };
        // `find` 的不可變借用在此已結束（name 只持有複製的字串）。
        let mut settings = (*agent.settings).clone();
        settings.output_style = Some(name.clone());
        agent.settings = Arc::new(settings);
        agent.output_styles.set_selected(Some(name.clone()));
        if let Err(e) = Self::write_output_style_local_settings(&name) {
            eprintln!("warning: failed to persist output style to .claude/settings.local.json: {e}");
        }
        Ok(Some(format!(
            "Output style switched to {}. Takes effect on the next message.",
            name
        )))
    }

    /// Persist `outputStyle` to `.claude/settings.local.json` (REQ-075 / AC-075-01).
    fn write_output_style_local_settings(value: &str) -> anyhow::Result<()> {
        let path = PathBuf::from(".claude/settings.local.json");
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let mut root = if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            serde_json::from_str::<Map<String, Value>>(&content).unwrap_or_default()
        } else {
            Map::new()
        };
        root.insert("outputStyle".to_string(), Value::String(value.to_string()));
        std::fs::write(&path, serde_json::to_string_pretty(&Value::Object(root))?)?;
        Ok(())
    }

    /// Handle the /plan command.
    async fn handle_plan(&self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() == 1 {
            // Toggle plan mode via shared PlanModeState (FR-203-05).
            if agent.plan_mode.get() == PermissionMode::Plan {
                agent.plan_mode.set(PermissionMode::Manual);
                Ok(Some("Plan mode disabled. Switched to manual mode.".to_string()))
            } else {
                agent.plan_mode.set(PermissionMode::Plan);
                Ok(Some("Plan mode enabled. You can now explore and create plans. Use ExitPlanMode to submit your plan for approval.".to_string()))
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
                let mut out = permission_rules::render_inspection(&inspection);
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
                let message = parts[3..].join(" ");
                match agent.subagent_manager.send_message(&id, &message) {
                    Ok(_) => Ok(Some(format!("Message sent to subagent: {}", id))),
                    Err(e) => Ok(Some(format!("Failed to send message: {}", e))),
                }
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

    /// Handle the /clear command.
    /// Returns the ANSI escape code to clear the screen.
    fn handle_clear(&self) -> String {
        "\x1b[2J\x1b[1;1H".to_string()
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

    /// Handle the /context command (REQ-080): visualize context window usage
    /// as a colored grid (default) or list (narrow terminals). `all` expands
    /// to a per-item breakdown. Local token counting only — no API requests.
    async fn handle_context_command(&self, _parts: Vec<&str>, _agent: &mut Agent) -> anyhow::Result<Option<String>> {
        let all = false; // slash command form defaults to compressed grid; `ommd context all` handles expansion in CLI
        let report = compute_context_report(all);
        let width = term_width();
        Ok(Some(render_context(&report, all, width)))
    }

    /// Get help text for slash commands.
    fn get_help(&self) -> String {
        let mut help = String::from("Available slash commands:\n");
        help.push_str("  /help - Show this help message\n");
        help.push_str("  /exit, /quit - Exit the agent\n");
        help.push_str("  /clear - Clear the terminal screen\n");
        help.push_str("  /run <command> - Execute a bash command\n");
        help.push_str("  /config - Show current configuration\n");
        help.push_str("  /context - Visualize context window usage as a colored grid (REQ-080)\n");
        help.push_str("  /permission-mode [mode] - Get or set permission mode\n");
        help.push_str("  /plan - Toggle plan mode (readonly explore, write via ExitPlanMode approval)\n");
        help.push_str("  /permissions [list|add|remove] - List permission rules (invalid rules are marked) or add/remove one\n");
        help.push_str("  /skill-doctor - Show diagnostic information about loaded skills\n");
        help.push_str("  /agent ... - Manage subagents (see '/agent help')\n");
        help.push_str("  /skill ... - Manage and run skills (see '/skill help')\n");
        help
    }
}

/// Assumed context window in tokens when no model-specific value is known
/// (same default as history injection, REQ-010).
const CONTEXT_WINDOW: u64 = 128_000;
/// Capacity warning threshold (percent).
const WARN_THRESHOLD: u64 = 80;
/// Terminal width (columns) below which output degrades to a list.
const NARROW_WIDTH: u16 = 60;
/// Estimated tokens for the system prompt + built-in tool schemas.
const SYSTEM_PROMPT_TOKENS: u64 = 2048;
/// Estimated per-turn overhead.
const OTHER_TOKENS: u64 = 128;
/// Memory/AGENTS.md file probed from the current directory.
const MEMORY_FILE: &str = "AGENTS.md";
/// Bar width (columns) used inside the grid.
const BAR_WIDTH: usize = 24;
/// ANSI reset.
const C_RESET: &str = "\x1b[0m";
/// ANSI bold.
const C_BOLD: &str = "\x1b[1m";

/// One category of context usage.
#[derive(Debug, Clone)]
struct UsageCategory {
    key: &'static str,
    label: &'static str,
    tokens: u64,
    color: &'static str,
}

/// Full context usage report.
#[derive(Debug, Clone, Default)]
struct ContextReport {
    window: u64,
    used: u64,
    categories: Vec<UsageCategory>,
    top_items: Vec<TopItem>,
    all_items: Vec<AllItem>,
}

/// One top consuming item.
#[derive(Debug, Clone)]
struct TopItem {
    name: String,
    tokens: u64,
    category: &'static str,
    suggestion: &'static str,
}

/// One per-item breakdown entry (for `all` mode).
#[derive(Debug, Clone)]
struct AllItem {
    name: String,
    tokens: u64,
    category: &'static str,
}

/// Compute context usage report from the most recent session history.
fn compute_context_report(all: bool) -> ContextReport {
    let entries = load_recent_history();
    let history_tokens: u64 = entries.iter().map(|e| entry_tokens(e)).sum();

    let system_tokens = SYSTEM_PROMPT_TOKENS;
    let memory_tokens = memory_tokens();

    let used = history_tokens
        .saturating_add(system_tokens)
        .saturating_add(memory_tokens)
        .saturating_add(OTHER_TOKENS);

    let mut categories = vec![
        UsageCategory {
            key: "system",
            label: "系統提示詞／工具",
            tokens: system_tokens,
            color: "\x1b[34m", // blue
        },
        UsageCategory {
            key: "memory",
            label: "記憶／AGENTS.md",
            tokens: memory_tokens,
            color: "\x1b[35m", // magenta
        },
        UsageCategory {
            key: "history",
            label: "對話歷史",
            tokens: history_tokens,
            color: "\x1b[32m", // green
        },
        UsageCategory {
            key: "other",
            label: "其他",
            tokens: OTHER_TOKENS,
            color: "\x1b[33m", // yellow
        },
    ];
    categories.sort_by(|a, b| b.tokens.cmp(&a.tokens));

    let mut top_items: Vec<TopItem> = categories
        .iter()
        .filter(|c| c.tokens > 0)
        .map(|c| TopItem {
            name: c.label.to_string(),
            tokens: c.tokens,
            category: c.key,
            suggestion: suggestion_for(c.key),
        })
        .collect();
    top_items.sort_by(|a, b| b.tokens.cmp(&a.tokens));
    top_items.truncate(5);

    let mut all_items: Vec<AllItem> = categories
        .iter()
        .map(|c| AllItem {
            name: c.label.to_string(),
            tokens: c.tokens,
            category: c.key,
        })
        .collect();

    if all {
        for (i, e) in entries.iter().enumerate().take(60) {
            let t = entry_tokens(e);
            if t == 0 {
                continue;
            }
            let name = match e {
                HistoryEntry::User { text } => {
                    format!("使用者訊息 #{}({} 字元)", i + 1, text.chars().count())
                }
                HistoryEntry::Assistant { .. } => format!("助手回覆 #{}", i + 1),
                HistoryEntry::ToolResult { .. } => format!("工具結果 #{}", i + 1),
            };
            all_items.push(AllItem {
                name,
                tokens: t,
                category: "history",
            });
        }
    }

    ContextReport {
        window: CONTEXT_WINDOW,
        used,
        categories,
        top_items,
        all_items,
    }
}

/// 讀取最近一個非預設佔位會話的歷史項目。
fn load_recent_history() -> Vec<HistoryEntry> {
    let store = SessionStore::with_default_dir();
    let sessions = store.list_sessions();
    let Some(rec) = sessions
        .into_iter()
        .find(|s| s.id != "00000000-0000-0000-0000-000000000001")
    else {
        return Vec::new();
    };
    let Ok(id) = uuid::Uuid::parse_str(&rec.id) else {
        return Vec::new();
    };
    let path = store.messages_path(&id);
    read_history(&path).unwrap_or_default()
}

/// 嘗試從目前目錄讀取 AGENTS.md，回傳其估算 token 數；讀不到則回 0。
fn memory_tokens() -> u64 {
    match std::fs::read_to_string(MEMORY_FILE) {
        Ok(content) => estimate_tokens(&content),
        Err(_) => 0,
    }
}

/// 終端寬度（欄）；非 TTY 或讀取失敗時回傳預設 80。
fn term_width() -> u16 {
    console::Term::stdout()
        .size()
        .1
        .max(20)
}

/// 渲染完整輸出；寬度不足時降級為列表（NFR-080-03）。
fn render_context(report: &ContextReport, all: bool, width: u16) -> String {
    if width < NARROW_WIDTH {
        return render_list(report, all);
    }
    render_grid(report, all)
}

/// 彩色網格渲染。
fn render_grid(report: &ContextReport, all: bool) -> String {
    let mut out = String::new();
    let pct = usage_pct(report.used, report.window);
    let remaining = report.window.saturating_sub(report.used);
    let warn = pct >= WARN_THRESHOLD;
    let over = pct >= 100;

    let _ = writeln!(out, "╔════════════════════════════════════════════════════════════╗");
    let _ = writeln!(
        out,
        "║{:^62}║",
        format!("{} /context — 視窗使用量 ({} tokens){}", C_BOLD, report.window, C_RESET)
    );
    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");

    for c in &report.categories {
        let c_pct = if report.window > 0 {
            c.tokens * 100 / report.window
        } else {
            0
        };
        let bar = usage_bar(c_pct);
        let _ = writeln!(
            out,
            "║ {}{:<20}{} │{} {:>7} ({:>2}%)║",
            c.color,
            c.label,
            C_RESET,
            bar,
            c.tokens,
            c_pct
        );
    }

    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");
    let status_color = if over { "\x1b[31m" } else if warn { "\x1b[33m" } else { "\x1b[32m" };
    let _ = writeln!(
        out,
        "║ 已用 {:>8} / {:<8} ({:>2}%)   剩餘 {:<8}║",
        report.used,
        report.window,
        pct,
        remaining
    );
    let status = if over {
        format!(
            "{}⚠ 已超過上線 {} tokens，建議執行 /compact 釋放空間{}",
            status_color,
            report.used.saturating_sub(report.window),
            C_RESET
        )
    } else if warn {
        format!(
            "{}⚠ 接近上限（≥ {}%），建議執行 /compact 或清理記憶{}",
            status_color, WARN_THRESHOLD, C_RESET
        )
    } else {
        "✓ 正常（低於 80% 警告閾值）".to_string()
    };
    let _ = writeln!(out, "║ 狀態：{:<48}║", status);
    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");

    let _ = writeln!(out, "║ 最佳化建議：                                                ║");
    for item in &report.top_items {
        let _ = writeln!(
            out,
            "║  • {}: {} tokens → {}║",
            item.name, item.tokens, item.suggestion
        );
    }
    if report.top_items.is_empty() {
        let _ = writeln!(out, "║  (尚無可釋放的項目)                                       ║");
    }

    if all && !report.all_items.is_empty() {
        let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");
        let _ = writeln!(out, "║ /context all — 逐項明細：                                   ║");
        for item in &report.all_items {
            let _ = writeln!(
                out,
                "║  {:<38} {:>7}║",
                item.name, item.tokens
            );
        }
    }

    let _ = writeln!(out, "╚════════════════════════════════════════════════════════════╝");
    out
}

/// 列表模式渲染（終端寬度 < 60 欄）。
fn render_list(report: &ContextReport, all: bool) -> String {
    let mut out = String::new();
    let pct = usage_pct(report.used, report.window);
    let remaining = report.window.saturating_sub(report.used);
    let warn = pct >= WARN_THRESHOLD;
    let over = pct >= 100;

    let _ = writeln!(out, "{} /context — 視窗使用量 ({} tokens){}", C_BOLD, report.window, C_RESET);
    for c in &report.categories {
        let c_pct = if report.window > 0 {
            c.tokens * 100 / report.window
        } else {
            0
        };
        let _ = writeln!(
            out,
            "  {}- {}: {} tokens ({}%){}",
            c.color, c.label, c.tokens, c_pct, C_RESET
        );
    }
    let _ = writeln!(
        out,
        "  已用 {} / {} ({}%)   剩餘 {}",
        report.used, report.window, pct, remaining
    );
    if over {
        let _ = writeln!(
            out,
            "  ⚠ 已超過上線 {} tokens，建議執行 /compact 釋放空間",
            report.used.saturating_sub(report.window)
        );
    } else if warn {
        let _ = writeln!(
            out,
            "  ⚠ 接近上限（≥ {}%），建議執行 /compact 或清理記憶",
            WARN_THRESHOLD
        );
    } else {
        let _ = writeln!(out, "  ✓ 正常（低於 80% 警告閾值）");
    }
    let _ = writeln!(out, "  最佳化建議：");
    for item in &report.top_items {
        let _ = writeln!(
            out,
            "  • {}: {} tokens → {}",
            item.name, item.tokens, item.suggestion
        );
    }
    if all {
        let _ = writeln!(out, "  /context all — 逐項明細：");
        for item in &report.all_items {
            let _ = writeln!(out, "    {}: {} tokens", item.name, item.tokens);
        }
    }
    out
}

/// 使用率百分比（整數）。
fn usage_pct(used: u64, window: u64) -> u64 {
    if window == 0 {
        0
    } else {
        used * 100 / window
    }
}

/// 長度固定的使用率條（█=已用，░=剩餘）。
fn usage_bar(pct: u64) -> String {
    let filled = min(BAR_WIDTH, (pct as usize) * BAR_WIDTH / 100);
    let mut s = String::with_capacity(BAR_WIDTH);
    for _ in 0..filled {
        s.push('█');
    }
    for _ in filled..BAR_WIDTH {
        s.push('░');
    }
    s
}

/// 各類別的最佳化建議。
fn suggestion_for(key: &str) -> &'static str {
    match key {
        "system" => "縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）",
        "memory" => "執行 /compact 或清理記憶檔案（REQ-008 memory）",
        "history" => "執行 /compact 將對話壓縮為摘要（REQ-009 context-compaction）",
        "other" => "檢查是否有大型工具輸出佔用空間",
        _ => "檢視各類佔用並釋放空間",
    }
}

#[derive(Clone)]
pub struct SlashCommandHandler {
    agent: Arc<Mutex<Agent>>,
}
impl SlashCommandHandler {
    /// Create a new SlashCommandHandler.
    ///
    /// The `model`, `settings`, and `subagent_manager` are required by the CLI
    /// but are not used directly in this implementation; they are kept for
    /// compatibility with the CLI's constructor.
    pub fn new(
        _model: &dyn Model,
        _settings: Settings,
        _subagent_manager: Arc<SubagentManager>,
        agent: Arc<Mutex<Agent>>,
    ) -> Self {
        SlashCommandHandler { agent }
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
        let (model, settings, subagent_manager, loaded_plugins) = {
            let agent_lock = agent_clone.lock().expect("Failed to lock agent");
            (
                agent_lock.model.clone(),
                agent_lock.settings.clone(),
                agent_lock.subagent_manager.clone(),
                agent_lock.loaded_plugins.clone(),
            )
        }; // lock is dropped here

        // Create a temporary agent for handling the command
        let mut temp_agent = Agent::new(model, settings);
        temp_agent.subagent_manager = subagent_manager;
        temp_agent.loaded_plugins = loaded_plugins;

        // Delegate to the temporary agent's handle_slash_command method.
        let result = temp_agent.handle_slash_command(input).await?;
        match result {
            Some(r) => Ok(r),
            None => Err(format!("Unknown slash command: {}", input).into()),
        }
    }
}
