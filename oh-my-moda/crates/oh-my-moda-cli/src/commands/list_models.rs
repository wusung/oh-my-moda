//! `--list-models`：列出 moda 與各自訂供應商的模型清單（REQ-323 FR-323-11、40）。
//!
//! 沒有自訂供應商時，行為與輸出和現在相同（包含 `exit_if_blocked`）。
//! 有自訂供應商時：先列 moda，再依 id 排序列出各供應商，都套用 `model_allowed`。
//! 某一個失敗就在 stderr 寫一行 `ommd: <id>: <原因>`，其餘照常列出；全部失敗才以 1 結束。

use oh_my_moda_agent::model_access;
use oh_my_moda_model::traits::Model;

const DEFAULT_PROVIDER: &str = "moda";

/// 列出模型並結束程序。
pub(crate) async fn run(settings: &oh_my_moda_config::settings::Settings) {
    // 沒有自訂供應商：行為與輸出和現在相同，包含 exit_if_blocked。
    if !settings.has_custom_provider() {
        crate::setup::endpoint_trust::exit_if_blocked(settings);
        let client = model_access::anthropic_or_setup_token(settings, settings.model_name());
        match client.list_models().await {
            Ok(models) => {
                for m in models {
                    println!(
                        "{}",
                        oh_my_moda_agent::terminal_text::for_stdout(&m)
                    );
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!(
                    "ommd: {}",
                    oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())
                );
                std::process::exit(1);
            }
        }
    }

    let mut any_ok = false;

    // 先列 moda：沒有金鑰或被 model_access_or_setup_token 拒絕時不送請求，
    // 在 stderr 說明，繼續列出自訂供應商。
    match settings.model_access_or_setup_token() {
        Ok(access) if access.api_key.is_some() => {
            let client = model_access::anthropic_or_setup_token(settings, settings.model_name());
            match client.list_models().await {
                Ok(models) => {
                    for m in models {
                        if settings.model_allowed(&m) {
                            println!(
                                "{}",
                                oh_my_moda_agent::terminal_text::for_stdout(&m)
                            );
                        }
                    }
                    any_ok = true;
                }
                Err(e) => {
                    eprintln!(
                        "ommd: moda: {}",
                        oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())
                    );
                }
            }
        }
        Ok(_) => {
            eprintln!("ommd: moda: no API key configured, skipping");
        }
        Err(e) => {
            eprintln!(
                "ommd: moda: {}",
                oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())
            );
        }
    }

    // 再依 id 排序列出各自訂供應商。
    let mut ids: Vec<&String> = settings
        .providers
        .keys()
        .filter(|id| **id != DEFAULT_PROVIDER)
        .collect();
    ids.sort();
    for id in ids {
        let (list, reason) = model_access::models(settings, id).await;
        if let Some(r) = &reason {
            eprintln!("ommd: {id}: {r}");
        } else {
            any_ok = true;
        }
        for full in &list {
            if settings.model_allowed(full) {
                println!("{}", oh_my_moda_agent::terminal_text::for_stdout(full));
            }
        }
    }

    if !any_ok {
        std::process::exit(1);
    }
    std::process::exit(0);
}
