//! `--agent` / 設定 `agent` 套用到主會話（`-p` 與互動模式共用，NFR-035-04）。
//! 提供 `apply_agent_to_session`：解析代理、套用模型與代理名，回傳
//! `(Option<SessionAgent>, 最終模型名稱，initialPrompt)`。
//! 工具過濾（`apply_to_agent`）由呼叫方在 MCP 與外掛工具全部登記後呼叫（A.2）。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::subagent::session_agent;
use oh_my_moda_config::settings::Settings;
use uuid::Uuid;

/// 將 `--agent` / 設定 `agent` 套用到主會話的 `Agent` 上（`-p` 與互動模式共用）。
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
    is_resume: bool,
) -> Result<(Option<session_agent::SessionAgent>, Option<String>, Option<String>, bool), String> {
    // OQ-6：--agent 優先（找不到則 exit 1），其次是設定 `agent`（找不到靜默忽略），
    // 最後是會話紀錄中存留的代理（找不到印警告，繼續使用預設）。
    let sa = if let Some(name) = cli_agent {
        session_agent::resolve(&Some(name.clone()), &None, &agent.subagent_manager)?
    } else if let Some(name) = &settings.agent {
        session_agent::resolve(&None, &Some(name.clone()), &agent.subagent_manager)?
    } else if let Some(name) = stored_agent {
        match session_agent::resolve(&None, &Some(name.clone()), &agent.subagent_manager)? {
            Some(sa) => Some(sa),
            None => {
                // B.5：原代理不在時，系統提示與模型沿用該會話原本的值；只有工具退回預設。
                if let Some(prompt) = stored_agent_prompt {
                    agent.system_prompt_append = Some(prompt.to_string());
                }
                if let Some(model) = stored_agent_model {
                    if !model.is_empty() {
                        agent.model = std::sync::Arc::new(crate::setup::build_model(settings, Some(model)));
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
    let mut final_model = args_model.clone();
    if let Some(ref sa) = sa {
        if args_model.is_none() {
            if let Some(model) = &sa.model {
                if model == "inherit" {
                    // OQ-2：inherit 時沿用主會話模型，final_model 維持 args_model。
                } else if !sa.is_builtin {
                    // 內建代理不換模型（FR-035-06）；先解析 ommd 別名。
                    let resolved = oh_my_moda_config::model_policy::resolve_alias_str(model);
                    // 對不到模型時 exit 1 並列出可用模型（只在代理被使用、且沒給 --model 時檢查）。
                    let probe = crate::setup::build_model(settings, Some(&resolved));
                    match probe.list_models().await {
                        Ok(models) => {
                            if !models.iter().any(|m| m == &resolved) {
                                eprintln!(
                                    "ommd: model '{resolved}' is not available at this endpoint. Available models:"
                                );
                                if models.is_empty() {
                                    eprintln!("  (the endpoint returned an empty model list)");
                                } else {
                                    for m in &models {
                                        if settings.model_allowed(m) {
                                            eprintln!("  {m}");
                                        }
                                    }
                                }
                                std::process::exit(1);
                            }
                            // 端點有該模型，但被 availableModels／deniedModels 擋下時也要 exit 1。
                            if !settings.model_allowed(&resolved) {
                                eprintln!(
                                    "ommd: model '{resolved}' is not available at this endpoint. Available models:"
                                );
                                let visible: Vec<&String> = models.iter().filter(|m| settings.model_allowed(m)).collect();
                                if visible.is_empty() {
                                    eprintln!("  (no allowed models at this endpoint)");
                                } else {
                                    for m in &visible {
                                        eprintln!("  {m}");
                                    }
                                }
                                std::process::exit(1);
                            }
                        }
                        Err(_) => {
                            // 端點無法聯繫，無法判定模型是否存在，繼續使用該模型名稱。
                        }
                    }
                    agent.model = std::sync::Arc::new(crate::setup::build_model(settings, Some(&resolved)));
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
    Ok((sa.clone(), final_model, initial_prompt, sa.is_some()))
}

/// `--agent` / 設定 `agent` 套用到主會話的完整流程（`-p` 與互動模式共用，NFR-035-04）。
/// 包含：讀會話紀錄的存留代理、套用代理、錯誤時以 1 結束、寫回會話紀錄、
/// 決定最終模型名稱。兩個入口各只需 1–3 行呼叫。
/// 回傳 `(代理, 最終模型名稱, initialPrompt, 是否有代理)`。
pub async fn apply_session_agent(
    agent: &mut Agent,
    settings: &Settings,
    cli_agent: &Option<String>,
    args_model: &Option<String>,
    active_session: &Option<Uuid>,
    is_resume: bool,
    safe_mode: bool,
) -> Result<
    (
        Option<session_agent::SessionAgent>,
        String,
        Option<String>,
        bool,
    ),
    String,
> {
    if safe_mode {
        let model_name = args_model
            .clone()
            .or_else(|| settings.resolved_model())
            .unwrap_or_default();
        return Ok((None, model_name, None, false));
    }
    // OQ-6：--agent 未給且會話紀錄中有存留代理名稱，則自動沿用。
    let (stored_agent, stored_agent_prompt, stored_agent_model) = if cli_agent.is_some() {
        (None, None, None)
    } else {
        active_session.and_then(|id| {
            let store = SessionStore::default_dir();
            let store = SessionStore::new(store);
            store.load_existing(&id).ok().flatten().map(|r| {
                (r.agent, r.agent_prompt.as_deref().map(|s| s.to_string()), r.agent_model.as_deref().map(|s| s.to_string()))
            })
        }).unwrap_or_default()
    };
    let (sa, final_model, initial_prompt, sa_is_some) = apply_agent_to_session(
        agent,
        settings,
        cli_agent,
        args_model,
        &stored_agent,
        stored_agent_prompt.as_deref(),
        stored_agent_model.as_deref(),
        is_resume,
    )
    .await?;
    // OQ-6：會話紀錄存留代理名稱、提示與模型。
    if let Some(ref sa) = sa {
        if let Some(id) = active_session {
            let store = SessionStore::default_dir();
            let store = SessionStore::new(store);
            if let Err(e) = crate::session_helpers::persist_session_agent(
                &store, &id, &sa.name, Some(sa.prompt.as_str()), sa.model.as_deref(),
            ) {
                eprintln!("Warning: could not persist session agent: {e}");
            }
        }
    }
    // 最終模型名稱：--model ＞ 代理 model ＞ 設定 model_name（D-064）。
    let model_name = final_model
        .or_else(|| args_model.clone())
        .or_else(|| settings.resolved_model())
        .unwrap_or_default();
    Ok((sa, model_name, initial_prompt, sa_is_some))
}
