//! `--agent` / 設定 `agent` 套用到主會話（`-p` 與互動模式共用，NFR-035-04）。
//! 提供 `apply_agent_to_session`：解析代理、套用模型與代理名，回傳
//! `(Option<SessionAgent>, 最終模型名稱, initialPrompt)`。
//! 工具過濾（`apply_to_agent`）由呼叫方在 MCP 與外掛工具全部登記後呼叫（A.2）。
//! `--agents` 載入（`load_agent_types`）合併 `-p` 與互動模式的重複邏輯。
//! `apply_cli_session_agent` 依序執行 `is_resumed` → `load_agent_types` → `apply_session_agent`，
//! 兩個入口各只需一個呼叫。

use crate::Args;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::model_access;
use oh_my_moda_agent::cli_session_store::{SessionRecord, SessionStore};
use oh_my_moda_agent::subagent::definitions;
use oh_my_moda_agent::subagent::files::{self, AgentDirs};
use oh_my_moda_agent::subagent::mcp_servers::{gate, Policy};
use oh_my_moda_agent::subagent::session_agent;
use oh_my_moda_config::credentials::DEFAULT_PROVIDER;
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use oh_my_moda_config::settings::{resolve_provider, Settings};
use serde_json::Value;
use std::path::PathBuf;
use uuid::Uuid;

/// 將 `--agent` / 設定 `agent` 套用到主會話的結果。
pub struct ApplyResult {
    pub agent: Option<session_agent::SessionAgent>,
    pub model_name: String,
    pub initial_prompt: Option<String>,
}

/// 判斷 `active_session` 是否為接回既有會話：歷史檔存在且不是空的。
pub fn is_resumed(active_session: Option<Uuid>) -> bool {
    let Some(id) = active_session else { return false };
    let store = SessionStore::default_dir();
    let path = SessionStore::new(store).messages_path(&id);
    let Ok(raw) = std::fs::read_to_string(&path) else { return false };
    !raw.trim().is_empty()
}

/// `--agents`／`--agents-file` 載入（合併 `-p` 與互動模式，NFR-035-04）。
/// 行內無效（JSON 壞掉或欄位錯）：接回時視為沒給、不印驗證錯誤（OQ-6）；
/// 全新會話時回傳錯誤（呼叫方 exit 1）。檔案無效始終回傳錯誤。
/// `interactive` 為 true 時（互動模式），非 JSON 值會被 `load_agents` 視為錯誤。
pub fn load_agent_types(
    agent: &mut Agent,
    agents: &Option<String>,
    agents_file: bool,
    interactive: bool,
    is_resume: bool,
) -> Result<(), String> {
    let Some(agents_input) = agents else { return Ok(()) };
    let inline = definitions::is_inline(agents_input, agents_file);
    match definitions::load_agents(agents_input, agents_file, interactive) {
        definitions::AgentsLoad::Loaded(defs) => {
            for def in defs {
                agent.subagent_manager.register_agent_type(def);
            }
            if agents_file {
                eprintln!("{}", definitions::DEPRECATION_NOTICE);
            }
            Ok(())
        }
        definitions::AgentsLoad::Deprecated(defs) => {
            for def in defs {
                agent.subagent_manager.register_agent_type(def);
            }
            eprintln!("{}", definitions::DEPRECATION_NOTICE);
            Ok(())
        }
        definitions::AgentsLoad::Failed(e) => {
            if inline && is_resume {
                // 行內無效且為接回會話：視為沒給，不印驗證錯誤（OQ-6）。
                Ok(())
            } else {
                Err(e.render())
            }
        }
    }
}

/// 代理的 `model` 與設定選用的模型是否屬於不同供應商。
fn changes_provider(settings: &Settings, model: &str) -> bool {
    settings.changes_provider(&oh_my_moda_config::model_policy::resolve_alias_str(model), &settings.model_name())
}

/// `--agent` / 設定 `agent` 套用到主會話的 `Agent` 上（`-p` 與互動模式共用）。
/// 回傳 `(代理, 最終模型名稱, initialPrompt)`；初始訊息的前置由呼叫方負責。
/// 錯誤（`--agent` 代理不存在）回傳 `Err`，呼叫方以 1 結束且不送任何模型請求。
pub async fn apply_agent_to_session(
    agent: &mut Agent,
    settings: &Settings,
    cli_agent: &Option<String>,
    args_model: &Option<String>,
    stored_agent: &Option<String>,
    stored_agent_prompt: Option<&str>,
    stored_agent_model: Option<&str>,
    stored_agent_provider: Option<&str>,
    is_resume: bool,
) -> Result<ApplyResult, String> {
    // OQ-6：--agent 優先（找不到則 exit 1），其次是設定 `agent`（找不到靜默忽略），
    // 最後是會話紀錄中存留的代理（找不到印警告，繼續使用預設）。
    let mut final_model = args_model.clone();
    let sa = if let Some(name) = cli_agent {
        session_agent::resolve(&Some(name.clone()), &None, &agent.subagent_manager)?
    } else if let Some(name) = &settings.agent {
        session_agent::resolve(&None, &Some(name.clone()), &agent.subagent_manager)?
    } else if let Some(name) = stored_agent {
        match session_agent::resolve(&None, &Some(name.clone()), &agent.subagent_manager)? {
            Some(sa) => Some(sa),
            None => {
                // OQ-6：原代理不在時，系統提示與模型沿用該會話原本的值；只有工具退回預設。
                // `--restricted`：紀錄中的提示可能取自專案代理檔，找不到定義就不套用（SA-050）。
                if !oh_my_moda_config::restricted::active() {
                    agent.session_prompt = stored_agent_prompt.map(|s| s.to_string());
                    if final_model.is_none() {
                        // FR-323-28：原代理所屬的自訂供應商已移除 → 報錯，請用 --model 指定。
                        if let Some(provider) = stored_agent_provider {
                            if !settings
                                .custom_provider_ids()
                                .iter()
                                .any(|id| id.as_str() == provider)
                            {
                                return Err(format!(
                                    "this session used model '{}', but provider '{}' is no longer defined; use --model to choose another model",
                                    oh_my_moda_agent::terminal_text::for_stderr(stored_agent_model.unwrap_or_default()),
                                    oh_my_moda_agent::terminal_text::for_stderr(provider)
                                ));
                            }
                        }
                        final_model = stored_agent_model.filter(|m| !m.is_empty()).map(str::to_string);
                    }
                }
                eprintln!("This session was running agent '{name}', which is no longer available (no agent by that name in {}). Continuing with the default tools and system prompt — the agent's tool restrictions no longer apply. To restore it, re-create the agent, or resume with an explicit --agent <name>.", std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default());
                None
            }
        }
    } else {
        None
    };
    // OQ-3：--model 優先於代理的 model；未給 --model 時才用代理的 model。
    if let Some(ref sa) = sa {
        if args_model.is_none() {
            if let Some(model) = &sa.model {
                if model == "inherit" {
                    // OQ-2：inherit 時沿用主會話模型，final_model 維持 args_model。
                } else if sa.from_repo && changes_provider(settings, model) {
                    // FR-323-09：repo 內的代理檔不能更換供應商，沿用主會話模型。
                    eprintln!("Agent model '{}' belongs to another provider; the project cannot change the provider, using the session model instead", model.escape_debug());
                } else if !sa.is_builtin {
                    // 內建代理不換模型（FR-035-06）；先解析 ommd 別名。
                    let resolved = oh_my_moda_config::model_policy::resolve_alias_str(model);
                    exit_if_unavailable(settings, &resolved).await;
                    agent.model = crate::setup::build_model(settings, Some(&resolved));
                    final_model = Some(resolved);
                }
            }
        }
        agent.set_default_agent_type(Some(sa.name.clone()));
    }
    let initial_prompt = if is_resume {
        // 接回既有會話時不再送 initialPrompt（OQ-6 point 9）。
        None
    } else {
        sa.as_ref().and_then(|s| s.initial_prompt.clone())
    };
    let model_name = final_model
        .or_else(|| settings.resolved_model())
        .unwrap_or_default();
    Ok(ApplyResult {
        agent: sa,
        model_name,
        initial_prompt,
    })
}

/// 「模型不可用」的單一錯誤訊息（模型不存在或被 deniedModels 擋下）。
/// 代理檔的模型不能使用時印出原因，以結束碼 1 結束（只在代理被使用、且沒給 `--model` 時檢查）。
async fn exit_if_unavailable(settings: &Settings, requested: &str) {
    let Some(name) = crate::setup::moda_name_or_exit(settings, requested) else {
        // 自訂供應商：不查 moda 的清單，只檢查 availableModels／deniedModels，
        // 並檢查模型是否在供應商的 models 清單內（否則查詢供應商）。
        if let Some(reason) = settings.model_reject_message(requested) {
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&reason));
            std::process::exit(1);
        }
        let target = match resolve_provider(settings, requested) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e));
                std::process::exit(1);
            }
        };
        if let Err(reason) = model_access::check(settings, &target).await {
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&reason));
            std::process::exit(1);
        }
        return;
    };
    // 端點無法聯繫時不能判定模型是否存在，繼續使用該名稱。
    let Ok(models) = model_access::anthropic_or_setup_token(settings, name.clone()).list_models().await else { return };
    if !models.iter().any(|m| m == settings.wire_model(&name)) || !settings.model_allowed(&name) {
        model_unavailable(&name, &models, settings);
        crate::setup::print_override_note(settings, &name);
        std::process::exit(1);
    }
}

fn model_unavailable(model: &str, models: &[String], settings: &Settings) {
    eprintln!("ommd: model '{}' is not available at this endpoint. Available models:", oh_my_moda_agent::terminal_text::for_stderr(model));
    if models.is_empty() {
        eprintln!("  (the endpoint returned an empty model list)");
    } else {
        for m in models {
            if settings.model_allowed(m) {
                eprintln!("  {}", oh_my_moda_agent::terminal_text::for_stderr(m));
            }
        }
    }
    if model.contains('/') {
        if let Some(line) = crate::setup::defined_providers_line(settings) {
            eprintln!("{}", line);
        }
    }
}

/// `--agent` / 設定 `agent` 套用到主會話的完整流程（`-p` 與互動模式共用，NFR-035-04）。
/// 包含：讀會話紀錄的存留代理、套用代理、錯誤時以 1 結束、寫回會話紀錄、
/// 決定最終模型名稱。兩個入口各只需 1–3 行呼叫。
/// 回傳 `(代理, 最終模型名稱, initialPrompt)`。
pub async fn apply_cli_session_agent(
    agent: &mut Agent,
    settings: &Settings,
    args: &Args,
    active_session: &Option<Uuid>,
    interactive: bool,
) -> ApplyResult {
    // A1：safe mode 不套用任何代理，提前返回。
    if args.safe_mode {
        return ApplyResult {
            agent: None,
            model_name: args
                .model
                .clone()
                .or_else(|| settings.resolved_model())
                .unwrap_or_default(),
            initial_prompt: None,
        };
    }
    let is_resume = is_resumed(*active_session);
    if let Err(e) = load_agent_types(
        agent,
        &args.agents,
        args.agents_file,
        interactive,
        is_resume,
    ) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    register_agent_files(agent, agent_file_dirs(args));
    apply_mcp_policy(agent, args);
    // OQ-6：--agent 未給且會話紀錄中有存留代理名稱，則自動沿用。
    let (stored_agent, stored_agent_prompt, stored_agent_model, stored_agent_provider) = if args.agent.is_some() {
        (None, None, None, None)
    } else {
        active_session.and_then(|id| {
            let store = SessionStore::default_dir();
            let store = SessionStore::new(store);
            // 唯讀讀取：啟動流程已對此會話計一次 runs，不可再累計（否則 runs 多算）。
            store.read_existing(&id).ok().flatten().map(|r| {
                (
                    r.agent,
                    r.agent_prompt.as_deref().map(|s| s.to_string()),
                    r.agent_model.as_deref().map(|s| s.to_string()),
                    r.agent_provider.as_deref().map(|s| s.to_string()),
                )
            })
        }).unwrap_or_default()
    };
    match apply_agent_to_session(
        agent,
        settings,
        &args.agent,
        &args.model,
        &stored_agent,
        stored_agent_prompt.as_deref(),
        stored_agent_model.as_deref(),
        stored_agent_provider.as_deref(),
        is_resume,
    )
    .await
    {
        Ok(result) => {
            // OQ-6：會話紀錄存留代理名稱、提示與最終模型名稱。
            if let Some(ref sa) = result.agent {
                if let Some(id) = active_session {
                    let store = SessionStore::default_dir();
                    let store = SessionStore::new(store);
                    let provider_id = resolve_provider(settings, &result.model_name)
                        .ok()
                        .filter(|t| t.provider.as_str() != DEFAULT_PROVIDER)
                        .map(|t| t.provider.clone());
                    if let Err(e) = crate::session_helpers::persist_session_agent(
                        &store,
                        &id,
                        &sa.name,
                        Some(sa.prompt.as_str()),
                        Some(&result.model_name),
                        provider_id,
                    ) {
                        eprintln!("Warning: could not persist session agent: {e}");
                    }
                }
            }
            result
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

/// 代理定義內嵌的 MCP 伺服器：移除這個會話不能啟動的，警告印到 stderr。
fn apply_mcp_policy(agent: &Agent, args: &Args) {
    let policy = Policy {
        strict: args.strict_mcp_config,
        bare: args.bare,
        restricted: args.restricted,
        denied: DeniedMcpServers::load().ok(),
    };
    for w in gate(&agent.subagent_manager, &policy) {
        eprintln!("{w}");
    }
}

/// REQ-332 來源目錄：managed 固定位置；`--setting-sources` 未含 `user`／`project` 時不載入該層（A10）。
/// `--bare`、`--safe-mode` 不載入代理檔，回傳 `None`（FR-332-04）。
pub(crate) fn agent_file_dirs(args: &Args) -> Option<AgentDirs> {
    if args.bare || args.safe_mode {
        return None;
    }
    let sources = args.setting_sources.as_deref().unwrap_or("user,project,local");
    let has = |name: &str| sources.split(',').any(|s| s.trim() == name);
    Some(AgentDirs {
        managed: Some(PathBuf::from(files::MANAGED_AGENTS_DIR)),
        home: dirs::home_dir(),
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        add_dirs: args.add_dir.clone(),
        include_project: has("project"),
        include_user: has("user"),
    })
}

/// REQ-332：登記代理定義檔（`.claude/agents/*.md`），警告印到 stderr。須在 `--agents` 登記之後呼叫。
/// 主會話、`agent-prompt`、`subagent` 共用。
pub(crate) fn register_agent_files(agent: &Agent, dirs: Option<AgentDirs>) {
    let Some(dirs) = dirs else { return };
    for warning in files::register_into(&agent.subagent_manager, &dirs) {
        eprintln!("{warning}");
    }
}
