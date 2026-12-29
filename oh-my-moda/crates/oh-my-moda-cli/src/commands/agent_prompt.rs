use crate::*;
use crate::commands::args::agent_prompt::AgentPromptArgs;

use oh_my_moda_agent::subagent::{AgentType, files};

/// Prompt an agent by name or label and print its response.
///
/// The response is produced by a throwaway agent (see `Agent::forward_subagent`),
/// so it is shown in the current invocation but is not appended to the main
/// session conversation history (FR-217-04 / AC-217-03).
pub(crate) async fn run(agent_prompt_args: AgentPromptArgs, args: Args, _mcp_config: McpConfig) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let bare = args.bare;
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let setting_sources = args.setting_sources.clone();
    let add_dirs = args.add_dir.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, args.autocompact.as_deref(), false);
    // Set permission mode to DontAsk to avoid prompts for agent-prompt
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let mut settings = crate::tools::with_tool_rules(settings, &args.allowed_tools, &args.disallowed_tools); // REQ-013：--allowed-tools／--disallowed-tools
    crate::tools::apply_tool_selection(&mut settings, &args); // SA-017：工具清單只在此決定一次
    let settings = Arc::new(settings);
    let model = Arc::new(model_access::moda(&settings));
    let mut agent = Agent::new(model, settings.clone());
    crate::tools::remove_denied_tools(&mut agent); // REQ-013／REQ-016 FR-016-06：裸名 deny 的內建工具不送往模型
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    agent.prompt_suggestions = args.prompt_suggestions;

    // Load custom agent types from --agents（REQ-035：safe mode 忽略；載入失敗時不提前
    // 結束，改由後續解析代理名時回報 `agent not found`，並以 1 結束，符合既有 sa217
    // 測試預期；`--agents-file` 使用時於 stderr 印一次 deprecation）。
    if !args.safe_mode {
        if let Some(agents_input) = &args.agents {
            match oh_my_moda_agent::subagent::definitions::load_agents(
                agents_input,
                args.agents_file,
                false,
            ) {
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Loaded(defs) => {
                    for def in defs {
                        agent.subagent_manager.register_agent_type(def);
                    }
                }
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Deprecated(defs) => {
                    for def in defs {
                        agent.subagent_manager.register_agent_type(def);
                    }
                    eprintln!("{}", oh_my_moda_agent::subagent::definitions::DEPRECATION_NOTICE);
                }
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Failed(e) => {
                    eprintln!("{}", e.render());
                    std::process::exit(1);
                }
            }
        }
    }
    // REQ-332：代理定義檔（`.claude/agents/*.md`）在 `--agents` 之後登記；--bare、--safe-mode 不載入。
    if !bare && !safe_mode {
        let sources = setting_sources.as_deref().unwrap_or("user,project,local");
        let has = |name: &str| sources.split(',').any(|s| s.trim() == name);
        let dirs = oh_my_moda_agent::subagent::files::AgentDirs {
            managed: Some(std::path::PathBuf::from(oh_my_moda_agent::subagent::files::MANAGED_AGENTS_DIR)),
            home: dirs::home_dir(),
            cwd: std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
            add_dirs: add_dirs,
            include_project: has("project"),
            include_user: has("user"),
        };
        for warning in files::register_into(&agent.subagent_manager, &dirs) {
            eprintln!("{warning}");
        }
    }

    if agent_prompt_args.json { run_agent_prompt_json(&agent); return; }
    let target = required_or_exit(agent_prompt_args.agent.as_deref(), "<AGENT>");
    let prompt = required_or_exit(agent_prompt_args.prompt.as_deref(), "<PROMPT>");
    endpoint_trust::exit_if_blocked(&settings);

    let agent_type = match resolve_agent(&agent.subagent_manager.list_agent_types(), target) {
        Ok(name) => name,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    let metadata = agent_prompt_args
        .metadata
        .as_ref()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    match agent
        .forward_subagent(
            &agent_type,
            prompt,
            agent_prompt_args.task_id.clone(),
            Some(metadata),
            None,
        )
        .await
    {
        Ok(result) => {
            if let Some(output) = result.get("output").and_then(|v| v.as_str()) {
                println!("{}", oh_my_moda_agent::terminal_text::for_stdout(output));
            } else {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
        }
        Err(e) => {
            eprintln!("Error: failed to prompt agent '{}': {}", agent_type, e);
            std::process::exit(1);
        }
    }
}

fn run_agent_prompt_json(agent: &Agent) {
    let types = agent.subagent_manager.list_agent_types();
    println!("{}", serde_json::to_string_pretty(&types).unwrap());
}

/// 空字串或只有空白的位置參數視為缺少參數（FR-217-03）；結束碼與 clap 的缺少參數相同。
fn required_or_exit<'a>(value: Option<&'a str>, name: &str) -> &'a str {
    match value {
        Some(v) if !v.trim().is_empty() => v,
        _ => {
            eprintln!("error: the following required argument was not provided or is empty: {name}");
            std::process::exit(2);
        }
    }
}

/// `resolve_agent` 找不到唯一代理的原因；名稱皆已排序。
#[derive(Debug, PartialEq)]
enum ResolveError {
    NotFound { target: String, registered: Vec<String> },
    Ambiguous { target: String, candidates: Vec<String> },
}

impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound { target, registered } => {
                write!(f, "agent not found: '{target}'. Registered agent types: {}", registered.join(", "))
            }
            Self::Ambiguous { target, candidates } => {
                write!(f, "agent name '{target}' is ambiguous. Matching agent types: {}", candidates.join(", "))
            }
        }
    }
}

/// Resolve an agent name or label to a registered agent type name (FR-217-03).
///
/// The first rule with any match decides:
/// 1. Exact case-sensitive name match.
/// 2. Case-insensitive name match.
/// 3. Case-insensitive substring (label) match.
///
/// Rules 2 and 3 must match exactly one name; otherwise every match is reported.
fn resolve_agent(agent_types: &[AgentType], target: &str) -> Result<String, ResolveError> {
    if agent_types.iter().any(|a| a.name == target) {
        return Ok(target.to_string());
    }

    let lower = target.to_lowercase();
    let mut matches = sorted_names(agent_types.iter().filter(|a| a.name.to_lowercase() == lower));
    if matches.is_empty() {
        matches = sorted_names(&filter_by_label(agent_types.to_vec(), target));
    }
    match matches.len() {
        0 => Err(ResolveError::NotFound { target: target.to_string(), registered: sorted_names(agent_types) }),
        1 => Ok(matches.remove(0)),
        _ => Err(ResolveError::Ambiguous { target: target.to_string(), candidates: matches }),
    }
}

fn sorted_names<'a>(agent_types: impl IntoIterator<Item = &'a AgentType>) -> Vec<String> {
    let mut names: Vec<String> = agent_types.into_iter().map(|a| a.name.clone()).collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests;
