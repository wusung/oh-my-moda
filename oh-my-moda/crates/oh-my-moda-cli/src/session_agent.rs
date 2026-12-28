//! `--agent` / 設定 `agent` 套用到主會話（`-p` 與互動模式共用，NFR-035-04）。
//! 提供 `apply_agent_to_session`：解析代理、套用模型與代理名，回傳
//! `(Option<SessionAgent>, 最終模型名稱，initialPrompt)`。
//! 工具過濾（`apply_to_agent`）由呼叫方在 MCP 與外掛工具全部登記後呼叫（A.2）。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::subagent::session_agent;
use oh_my_moda_config::settings::Settings;

/// 將 `--agent` / 設定 `agent` 套用到主會話的 `Agent` 上（`-p` 與互動模式共用）。
/// 回傳 `(代理, 最終模型名稱, initialPrompt)`；初始訊息的前置由呼叫方負責。
/// 錯誤（`--agent` 代理不存在）回傳 `Err`，呼叫方以 1 結束且不送任何模型請求。
pub async fn apply_agent_to_session(
    agent: &mut Agent,
    settings: &Settings,
    cli_agent: &Option<String>,
    args_model: &Option<String>,
    stored_agent: &Option<String>,
) -> Result<(Option<session_agent::SessionAgent>, Option<String>, Option<String>), String> {
    // OQ-6：--agent 優先（找不到則 exit 1），其次是設定 `agent`（找不到靜默忽略），
    // 最後是會話紀錄中存留的代理（找不到印警告，繼續使用預設）。
    let sa = if let Some(name) = cli_agent {
        // --agent：找不到代理時 exit 1（錯誤由 resolve 傳回）。
        session_agent::resolve(&Some(name.clone()), &None, &agent.subagent_manager)?
    } else if let Some(name) = &settings.agent {
        // 設定 `agent`：找不到靜默忽略（resolve 回 Ok(None)）。
        session_agent::resolve(&None, &Some(name.clone()), &agent.subagent_manager)?
    } else if let Some(name) = stored_agent {
        // 會話紀錄存留的代理：找不到時印警告，繼續使用預設。
        match session_agent::resolve(&None, &Some(name.clone()), &agent.subagent_manager)? {
            Some(sa) => Some(sa),
            None => {
                eprintln!("ommd: this session was running agent '{name}', which is no longer available (no agent by that name in {}). Continuing with the default tools and system prompt — the agent's tool restrictions no longer apply. To restore it, re-create the agent, or resume with an explicit --agent <name>.", std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default());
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
                    // OQ-2：model 為 "inherit" 時沿用主會話模型，不覆寫 agent.model，
                    // final_model 維持 args_model（None → 之後由 settings.model_name() 解析）。
                } else {
                    // 先解析 ommd 既有別名（opus/sonnet/haiku）。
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
    let initial_prompt = sa.as_ref().and_then(|s| s.initial_prompt.clone());
    Ok((sa, final_model, initial_prompt))
}
