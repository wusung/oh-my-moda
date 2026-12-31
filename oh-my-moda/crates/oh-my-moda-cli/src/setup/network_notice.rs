//! SA-376（REQ-327 FR-327-07～10、OQ-1）：啟動時的代理與 TLS 提示。
//!
//! 每則一行印到 stderr，並寫到 debug log。代理的訊息不含變數的值（可能有帳號密碼）；CA 的訊息含檔案路徑。

use std::ffi::OsString;

/// 回傳啟動提示（每行已含 `ommd: warning: ` 前綴）。
pub(crate) fn notices(env: impl Fn(&str) -> Option<OsString>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(name) = oh_my_moda_model::tls::skipped_all_proxy(&env) {
        lines.push(format!(
            "ommd: warning: {name} uses an unsupported proxy protocol and is ignored; only http:// and https:// proxies are supported"
        ));
    }
    if env("NODE_TLS_REJECT_UNAUTHORIZED")
        .as_deref()
        .and_then(|v| v.to_str())
        .map_or(false, |v| v.trim() == "0")
    {
        lines.push(
            "ommd: warning: NODE_TLS_REJECT_UNAUTHORIZED=0 is not supported; certificates are still verified. \
             To trust a private CA, set NODE_EXTRA_CA_CERTS to its PEM file"
                .to_string(),
        );
    }
    for warning in oh_my_moda_model::tls::root_warnings() {
        lines.push(format!("ommd: warning: {warning}"));
    }
    for line in oh_my_moda_model::tls::root_summary().iter().chain(&lines) {
        oh_my_moda_config::debug::log("network", line);
    }
    for line in oh_my_moda_model::tls::client_identity_summary() {
        oh_my_moda_config::debug::log("network", line);
    }
    oh_my_moda_model::tls::set_client_identity_logger(|line| {
        oh_my_moda_config::debug::log("network", line);
    });
    lines
}

#[cfg(test)]
mod tests;
