//! 互動模式的 /model：列出模型，或切換工作階段的模型與供應商（REQ-175、REQ-323 FR-323-16）。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::model_access;
use oh_my_moda_agent::model_access::{models, destination_notice, Route};
use oh_my_moda_agent::terminal_text::{for_stdout, for_stderr};
use oh_my_moda_config::settings::{ProviderRef, Settings};
use std::sync::Arc;
use crate::setup::{build_model, print_override_note};

mod overrides;

/// `/model`：列出端點模型（標示目前者），或切換工作階段模型（REQ-175，BOOT-1b）。
/// 策略拒絕或端點上找不到時維持 current_model、印出訊息，會話繼續。
pub(super) async fn run(
    input: &str,
    settings: &Settings,
    current_model: &mut String,
    agent: &Arc<std::sync::Mutex<Agent>>,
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
            switch_to_custom(&target, settings, current_model, agent).await;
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
                apply(requested, settings, current_model, agent);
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
) {
    if let Err(reason) = model_access::check(settings, target).await {
        eprintln!("ommd: {}", for_stderr(&reason));
        return;
    }
    let name = format!("{}/{}", target.provider, target.model);
    apply(&name, settings, current_model, agent);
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
