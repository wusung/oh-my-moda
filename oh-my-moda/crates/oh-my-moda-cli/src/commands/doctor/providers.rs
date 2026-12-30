//! `ommd doctor` 自訂供應商區塊（REQ-323 FR-323-40、41）。
//!
//! API connectivity 一節後面，每個自訂供應商一行：`- <id>: <主機>, key: <來源>`。
//! 沒有金鑰寫 `none`，停用寫 `disabled — <原因>`；只列名稱，不列標頭值與金鑰，也不連線。

use std::fmt::Write;

use oh_my_moda_agent::model_access::key_label;
use oh_my_moda_model::error::endpoint_host;

const DEFAULT_PROVIDER: &str = "moda";

pub(crate) fn providers_section(settings: &oh_my_moda_config::settings::Settings) -> String {
    let mut out = String::new();
    let mut ids: Vec<&String> = settings
        .providers
        .keys()
        .filter(|id| **id != DEFAULT_PROVIDER)
        .collect();
    ids.sort();
    for id in ids {
        let provider = &settings.providers[id];
        let host = endpoint_host(&provider.base_url);
        if let Some(reason) = settings.disabled_reason(id) {
            writeln!(out, "- {id}: disabled — {reason}").unwrap();
            continue;
        }
        let key = match settings.provider_key(id) {
            Ok(Some((_, source))) => key_label(id, &source),
            Ok(None) | Err(_) => "none".to_string(),
        };
        writeln!(out, "- {id}: {host}, key: {key}").unwrap();
    }
    out
}
