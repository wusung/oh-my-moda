//! D-064：未設定模型（無 `--model`、settings `model.name`、`OMMD_MODEL`）時的守門。
//!
//! 不自動挑模型（`/v1/models` 順序不保證）。改為呼叫端點 `GET /v1/models`
//! 列出可用模型並提示設定方式；不送出任何 messages 請求。
//! - `-p`：[`require_print_model`] 印出訊息後以 exit 1 結束。
//! - 互動模式：[`block_unset_turn`] 印出訊息、不送請求，session 繼續（可 `/model <id>`）。

use crate::*;
use oh_my_moda_config::settings::Settings;

/// 設定方式提示（`-p` 與互動共用）。
const HINT: &str = "Set a model with OMMD_MODEL, settings model.name, or --model.";

/// 組出「未設定模型」訊息：列出端點 `/v1/models` 回報的模型（註明不保證每個都可用）（套用 availableModels／deniedModels 過濾），
/// 或在 `/v1/models` 失敗／逾時時說明無法取得清單與原因。訊息不含憑證。
pub(crate) async fn unset_model_message(settings: &Settings) -> String {
    let probe = AnthropicModel::new(
        settings.model_endpoint_or_default(),
        settings
            .model_api_key()
            .or_else(crate::commands::setup_token::load_setup_token),
        String::new(),
    );
    match probe.list_models().await {
        Ok(models) => {
            let visible: Vec<&String> = models.iter().filter(|m| settings.model_allowed(m)).collect();
            let mut out = String::from("ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):");
            if visible.is_empty() {
                out.push_str("\n  (none)");
            }
            for m in visible {
                out.push_str(&format!("\n  {m}"));
            }
            out.push_str(&format!("\n{HINT}"));
            out
        }
        Err(e) => format!(
            "ommd: no model configured, and the list of available models could not be fetched ({e}).\n{HINT}"
        ),
    }
}

/// `-p`：回傳生效模型（`--model` ＞ settings `model.name` ＞ `OMMD_MODEL`）；
/// 未設定時印出 [`unset_model_message`] 並以 exit 1 結束，不送任何 messages 請求。
pub(crate) async fn require_print_model(settings: &Settings, cli_model: Option<&str>) -> String {
    if let Some(m) = cli_model.map(str::to_string).or_else(|| settings.resolved_model()) {
        return m;
    }
    eprintln!("{}", unset_model_message(settings).await);
    std::process::exit(1);
}

/// 互動模式：agent 目前模型為空（未設定）時印出 [`unset_model_message`] 並回傳 `true`
/// （呼叫端略過本回合、回到提示，session 不結束）。
pub(crate) async fn block_unset_turn(agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> bool {
    let settings = {
        let a = agent.lock().unwrap();
        if a.model.model_name().is_some_and(|m| !m.is_empty()) {
            return false;
        }
        a.settings.clone()
    };
    eprintln!("{}", unset_model_message(&settings).await);
    true
}
