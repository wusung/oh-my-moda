//! `type: "http"` 的 hook（SA-341；REQ-305，對標 Claude Code）。
//!
//! 一次執行的順序固定，前一步沒通過就沒有任何網路動作（含 DNS 查詢）：
//! 設定檢查（通訊協定、標頭）→ `allowedHttpHookUrls` → 位址檢查 → 連線並送出一個 POST。
//! 連線自行建立而不用 `reqwest`：檢查與連線必須是同一個位址，且 `http://` 經 proxy 時也要用 CONNECT。
//! 沒有連線重用，也不跟隨轉址。
//!
//! 失敗一律以 [`HookOutcome::Failed`]／[`HookOutcome::TimedOut`] 回報，放行或阻擋由呼叫端依 `onFailure` 決定。
//! 訊息與日誌只用 [`label`]（不含帳號密碼與查詢字串）；伺服器回傳的文字先經 [`text::Secrets::clean`]。

mod address;
mod allowlist;
mod client;
mod headers;
mod proxy;
mod response;
#[cfg(test)]
mod test_support;
mod text;

use crate::hook::{HEARTBEAT_INTERVAL, HookOutcome, effective_timeout, send_heartbeat};
use oh_my_moda_config::settings::{HookCommand, HttpHookLimits};
use serde_json::Value;
use std::sync::Arc;
use tokio_rustls::rustls::ClientConfig;
use url::Url;

/// 執行所需的外部環境；測試以此注入名稱解析、proxy、變數與信任的 CA。
struct Net<R> {
    resolver: R,
    proxies: proxy::ProxyEnv,
    vars: fn(&str) -> Option<String>,
    /// `None`＝系統憑證庫。
    tls: Option<Arc<ClientConfig>>,
}

/// 要執行的 hook 與其輸入。
struct Call<'a> {
    event: &'a str,
    hook: &'a HookCommand,
    limits: &'a HttpHookLimits,
    context: &'a Value,
    heartbeat: bool,
}

/// 執行一個 HTTP hook；future 被丟棄（turn 中斷）時連線隨即關閉。
pub(crate) async fn run(
    event: &str,
    hook: &HookCommand,
    limits: &HttpHookLimits,
    context: &Value,
    heartbeat: bool,
) -> HookOutcome {
    let vars = |name: &str| std::env::var(name).ok();
    let net = Net { resolver: client::SystemResolver, proxies: proxy::ProxyEnv::from_vars(vars), vars, tls: None };
    run_with(&net, Call { event, hook, limits, context, heartbeat }).await
}

async fn run_with<R: client::Resolver>(net: &Net<R>, call: Call<'_>) -> HookOutcome {
    let label = label(call.hook);
    let limit = effective_timeout(call.event, call.hook);
    let result = tokio::select! {
        result = tokio::time::timeout(limit, execute(net, &call)) => result,
        _ = beat(&label, call.heartbeat) => unreachable!("心跳不會結束"),
    };
    let (outcome, status) = match result {
        Ok(Ok(stdout)) => (HookOutcome::Success { stdout }, "succeeded"),
        Ok(Err(stderr)) => (HookOutcome::Failed { code: None, stderr }, "failed"),
        Err(_) => (HookOutcome::TimedOut(limit), "timed out"),
    };
    oh_my_moda_config::debug::log_with("hooks", || format!("http hook {label:?} {status}"));
    outcome
}

/// REQ-129：等待期間每 30 秒一次進度心跳；不啟用時只是永遠等待。
async fn beat(label: &str, enabled: bool) {
    loop {
        tokio::time::sleep(HEARTBEAT_INTERVAL).await;
        if enabled {
            send_heartbeat(label);
        }
    }
}

/// 成功時回傳要當作 hook stdout 的內容（空字串或 JSON 物件），失敗時回傳細節。
async fn execute<R: client::Resolver>(net: &Net<R>, call: &Call<'_>) -> Result<String, String> {
    let fields = &call.hook.http;
    let url = Url::parse(&fields.url).map_err(|_| "Invalid URL".to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(format!("Unsupported protocol {}:", url.scheme()));
    }
    let (headers, secrets) = headers::build(&url, fields, call.limits, net.vars)?;
    if !allowlist::permits(call.limits.urls.as_deref(), &url) {
        return Err(format!(
            "HTTP hook blocked: {} does not match any pattern in allowedHttpHookUrls",
            text::display_url(&url)
        ));
    }
    address::check_literal(&url)?;
    let route = proxy::route(&url, &net.proxies)?;
    let stream = client::open(net, &url, &route).await?;
    let payload = serde_json::to_vec(call.context).map_err(|e| e.to_string())?;
    let body = client::post(stream, &url, headers, payload).await?;
    response::interpret(&body, &secrets)
}

/// 訊息與日誌中代表這個 hook 的文字。
pub(crate) fn label(hook: &HookCommand) -> String {
    Url::parse(&hook.http.url).map_or_else(|_| hook.kind.clone(), |url| text::display_url(&url))
}

/// 同一事件中欄位完全相同的 HTTP handler 只留第一個（FR-305-12）；其他類型不變。
pub(crate) fn dedup(hooks: Vec<HookCommand>) -> Vec<HookCommand> {
    let mut out: Vec<HookCommand> = Vec::with_capacity(hooks.len());
    for hook in hooks {
        if hook.kind != "http" || !out.contains(&hook) {
            out.push(hook);
        }
    }
    out
}

#[cfg(test)]
mod tests;
