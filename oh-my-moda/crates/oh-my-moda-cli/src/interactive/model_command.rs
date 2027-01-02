//! 互動模式的 /model：列出模型，或切換工作階段的模型與供應商（REQ-175、REQ-323 FR-323-16）。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::model_access;
use oh_my_moda_agent::model_access::{models, destination_notice, Route};
use oh_my_moda_agent::terminal_text::{for_stdout, for_stderr};
use oh_my_moda_config::settings::{ProviderRef, Settings};
use oh_my_moda_hooks::{Hooks, PreModelSwitchDecision, PreModelSwitchInput, PostModelSwitchInput, PostModelSwitchOutcome, PromptContext};
use std::io::{self, Write};
use std::sync::Arc;
use uuid::Uuid;
use crate::setup::{build_model, print_override_note};

mod overrides;

/// `/model`：列出端點模型（標示目前者），或切換工作階段模型（REQ-175，BOOT-1b）。
/// 策略拒絕或端點上找不到時維持 current_model、印出訊息，會話繼續。
pub(super) async fn run(
    input: &str,
    settings: &Settings,
    current_model: &mut String,
    agent: &Arc<std::sync::Mutex<Agent>>,
    active_session: Option<&Uuid>,
) {
    let requested = input["/model".len()..].trim();
    if !requested.is_empty() && !settings.model_allowed(requested) {
        if let Some(msg) = settings.model_reject_message(requested) {
            eprintln!("ommd: {}", for_stderr(&msg));
        }
        return;
    }
    // 沒有參數且有自訂供應商：列出 moda 與各供應商的模型（FR-323-10）。
    if requested.is_empty() && settings.has_custom_provider() {
        list_all(settings, current_model).await;
        return;
    }
    // 自訂供應商或名稱錯誤時不查 moda 的清單，維持原模型（FR-323-10）。
    let name = match model_access::route(settings, requested) {
        Ok(Route::Moda(name)) => name,
        Ok(Route::Custom(target)) => {
            switch_to_custom(&target, settings, current_model, agent, active_session).await;
            return;
        }
        Ok(Route::Unavailable(model)) => {
            eprintln!("ommd: {}", for_stderr(&model.to_string()));
            return;
        }
        Err(e) => {
            eprintln!("ommd: {}", for_stderr(&e));
            return;
        }
    };
    let probe = model_access::anthropic(settings, current_model.clone());
    match probe.list_models().await {
        Ok(models) => {
            if requested.is_empty() {
                if models.is_empty() {
                    println!("The endpoint returned an empty model list.");
                } else {
                    let visible = moda_names(settings, models);
                    if visible.is_empty() {
                        println!(
                            "No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels)."
                        );
                    } else {
                        println!("Available models (* = current):");
                        print_models(settings, &visible, current_model);
                    }
                }
            } else if overrides::usable(settings, &models, &name) {
                let from_model = current_model.clone();
                switch_model_with_hooks(requested, &from_model, Some(requested), current_model, agent, active_session).await;
            } else {
                // requested passed the policy gate above, so the
                // failure is "not at this endpoint", not a policy deny.
                eprintln!(
                    "ommd: model '{}' is not available at this endpoint. Available models:",
                    for_stderr(requested)
                );
                let visible: Vec<&String> = models
                    .iter()
                    .filter(|m| settings.model_allowed(m))
                    .collect();
                if visible.is_empty() {
                    eprintln!("  (no allowed models at this endpoint)");
                } else {
                    for m in visible {
                        eprintln!("  {}", for_stderr(m));
                    }
                }
                print_override_note(settings, &name);
            }
        }
        Err(e) => eprintln!("ommd: {}", for_stderr(&e.to_string())),
    }
}

/// 列出所有供應商（moda 與自訂）的模型；有自訂供應商時由 `run` 呼叫。
async fn list_all(settings: &Settings, current: &str) {
    let mut all: Vec<String> = Vec::new();
    // moda：有金鑰時才查詢 /models（名稱不加前綴，與 `--model` 列出的同樣）。
    match settings.model_access() {
        Ok(access) if access.api_key.is_some() => {
            match model_access::anthropic(settings, String::new()).list_models().await {
                Ok(models) => all.extend(moda_names(settings, models)),
                Err(e) => eprintln!("ommd: moda: {}", for_stderr(&e.to_string())),
            }
        }
        Ok(_) => eprintln!("ommd: moda: no API key configured"),
        Err(e) => eprintln!("ommd: moda: {}", for_stderr(&e.to_string())),
    }
    // 各自訂供應商。
    for id in settings.custom_provider_ids() {
        let (list, reason) = models(settings, &id).await;
        if let Some(reason) = reason {
            eprintln!("ommd: {id}: {}", for_stderr(&reason.to_string()));
        }
        all.extend(list);
    }
    let visible: Vec<String> = all.into_iter().filter(|m| settings.model_allowed(m)).collect();
    if visible.is_empty() {
        println!(
            "No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels)."
        );
    } else {
        println!("Available models (* = current):");
        print_models(settings, &visible, current);
    }
}

/// moda 可選的名稱：端點清單，再加上 `modelOverrides` 的名稱；都依模型政策過濾。
fn moda_names(settings: &Settings, models: Vec<String>) -> Vec<String> {
    let mapped = overrides::selectable(settings, &models);
    let listed = models.iter().filter(|m| settings.model_allowed(m) && overrides::usable(settings, &models, m));
    listed.cloned().chain(mapped).collect()
}

/// 列出模型清單，目前者前面印 `* `，其餘印兩個空白。
fn print_models(settings: &Settings, models: &[String], current: &str) {
    for m in models {
        if m.as_str() == current {
            println!("* {}", overrides::label(settings, m));
        } else {
            println!("  {}", overrides::label(settings, m));
        }
    }
}

/// 換到自訂供應商：先確認模型可用，失敗時維持原模型。
async fn switch_to_custom(
    target: &ProviderRef,
    settings: &Settings,
    current_model: &mut String,
    agent: &Arc<std::sync::Mutex<Agent>>,
    active_session: Option<&Uuid>,
) {
    if let Err(reason) = model_access::check(settings, target).await {
        eprintln!("ommd: {}", for_stderr(&reason));
        return;
    }
    let name = format!("{}/{}", target.provider, target.model);
    let from_model = current_model.clone();
    switch_model_with_hooks(&name, &from_model, Some(&name), current_model, agent, active_session).await;
}

/// 換模型並說明去向（換了供應商時）。這裡不得 `await`：持有 agent 鎖。
/// `destination_notice` 一定要在改 `current_model` 之前算。
fn apply(
    name: &str,
    settings: &Settings,
    current_model: &mut String,
    agent: &Arc<std::sync::Mutex<Agent>>,
) {
    let notice = destination_notice(settings, current_model, name);
    agent.lock().unwrap().model = build_model(settings, Some(name));
    *current_model = name.to_string();
    println!("Model switched to {}", overrides::label(settings, name));
    if let Some(notice) = notice {
        println!("{}", for_stdout(&notice));
    }
}

/// 帶 PreModelSwitch／PostModelSwitch hook 的模型切換（REQ-141）。
/// Pre 阻擋時不切換並說明原因；`ask` 互動確認、拒絕或無回應不切換；
/// 切換生效後才跑 Post，顯示 systemMessage、收集 additionalContext、回報失敗。
async fn switch_model_with_hooks(
    name: &str,
    from_model: &str,
    requested_model: Option<&str>,
    current_model: &mut String,
    agent: &Arc<std::sync::Mutex<Agent>>,
    active_session: Option<&Uuid>,
) {
    // 以 agent 的設定與外掛 hook 建立 Hooks：在鎖內組好再放鎖，await 時不持鎖
    //（與 prompt_hook.rs 的做法一致）。這樣外掛提供的 PreModelSwitch
    // 阻擋會參與合併並真正阻擋切換（FR-141-01／02）。
    let (hooks, settings, agent_session_id) = {
        let a = agent.lock().unwrap();
        (
            Hooks::new((*a.settings).clone())
                .with_plugins(a.plugin_hooks())
                .with_agent(a.agent_hooks()), // 代理定義的 hook 與設定檔／外掛 hook 同一執行端（SA-392）
            (*a.settings).clone(),
            a.session_id_string(),
        )
    };
    // session_id 以互動會話代號為準，否則退回 agent 已綁定的會話代號；兩者皆無時產生一個
    // 會話代號，這樣 hook payload 的 session_id 不會是空字串（REQ-141 NFR-141-07）。
    let session_id = active_session
        .map(|id| id.to_string())
        .or_else(|| {
            if agent_session_id.is_empty() {
                None
            } else {
                Some(agent_session_id)
            }
        })
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let cwd = std::env::current_dir()
        .ok()
        .and_then(|p| p.to_str().map(String::from))
        .unwrap_or_default();

    // 切到目前同一模型：不觸發 Pre/PostModelSwitch，不視為切換（REQ-141 實測節）。
    if name == from_model {
        return;
    }

    if !run_pre_model_switch(
        &hooks,
        &session_id,
        &cwd,
        from_model,
        name,
        requested_model,
    )
    .await
    {
        return;
    }

    // 切換模型
    apply(name, &settings, current_model, agent);

    // PostModelSwitch：切換生效後觸發，顯示 systemMessage／失敗訊息，additionalContext 進入下一個請求，不回滾
    let post_outcome = run_post_model_switch(
        &hooks,
        &session_id,
        &cwd,
        from_model,
        name,
        requested_model,
    )
    .await;
    for text in &post_outcome.system_messages {
        println!("{}", for_stdout(text));
    }
    for text in &post_outcome.failures {
        eprintln!("ommd: {}", for_stderr(text));
    }
    if !post_outcome.contexts.is_empty() {
        agent
            .lock()
            .unwrap()
            .hold_prompt_contexts(post_outcome.contexts.into_iter().map(|text| PromptContext { plain: false, text }).collect());
    }
}

/// PreModelSwitch：切換前觸發。回傳 true 表示可繼續切換，false 表示被阻擋或使用者取消。
async fn run_pre_model_switch(
    hooks: &Hooks,
    session_id: &str,
    cwd: &str,
    from_model: &str,
    to_model: &str,
    requested_model: Option<&str>,
) -> bool {
    let pre_input = PreModelSwitchInput {
        session_id,
        cwd,
        from_model,
        to_model,
        requested_model,
        source: "command",
        context_tokens: None,
        prompt_cache_warm: None,
        cache_ttl: None,
        estimated_cache_write_usd: None,
        pricing: None,
    };
    let pre_outcome = hooks.run_pre_model_switch(pre_input).await;
    match pre_outcome.decision {
        PreModelSwitchDecision::Block(reason) => {
            for text in &pre_outcome.system_messages {
                println!("{}", for_stdout(text));
            }
            for text in &pre_outcome.failures {
                eprintln!("ommd: {}", for_stderr(text));
            }
            eprintln!("ommd: {}", for_stderr(&reason));
            false
        }
        PreModelSwitchDecision::Ask(reason) => {
            for text in &pre_outcome.system_messages {
                println!("{}", for_stdout(text));
            }
            for text in &pre_outcome.failures {
                eprintln!("ommd: {}", for_stderr(text));
            }
            print!("ommd: {} (y/n) ", for_stdout(&reason));
            let _ = io::stdout().flush();
            let mut line = String::new();
            match io::stdin().read_line(&mut line) {
                Ok(_) if line.trim().eq_ignore_ascii_case("y") => true,
                _ => {
                    eprintln!("ommd: 模型切換已取消");
                    false
                }
            }
        }
        PreModelSwitchDecision::Unset | PreModelSwitchDecision::Allow => {
            for text in &pre_outcome.system_messages {
                println!("{}", for_stdout(text));
            }
            for text in &pre_outcome.failures {
                eprintln!("ommd: {}", for_stderr(text));
            }
            true
        }
    }
}

/// PostModelSwitch：切換生效後觸發，顯示 systemMessage、回報失敗，不回滾切換。
async fn run_post_model_switch(
    hooks: &Hooks,
    session_id: &str,
    cwd: &str,
    from_model: &str,
    to_model: &str,
    requested_model: Option<&str>,
) -> PostModelSwitchOutcome {
    let post_input = PostModelSwitchInput {
        session_id,
        cwd,
        from_model,
        to_model,
        requested_model,
        source: "command",
        context_tokens: None,
        prompt_cache_warm: None,
        cache_ttl: None,
        estimated_cache_write_usd: None,
        pricing: None,
    };
    let post_outcome = hooks.run_post_model_switch(post_input).await;
    post_outcome
}
