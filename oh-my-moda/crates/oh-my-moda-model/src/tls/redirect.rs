//! D-115（REQ-292 FR-292-10）：帶模型金鑰的 client 與其重新導向政策。
//!
//! reqwest 跨主機重新導向時只移除 `Authorization` 等標準標頭，`x-api-key` 與 307／308
//! 的請求本文會照送到新主機。帶金鑰的請求一律用 [`model_client_builder`]／[`model_client`]：
//! 每一跳都與**原始請求**比較，不是同一來源就不跟隨並回 [`RedirectRefused`]。
//! 不帶金鑰的請求仍用 [`super::client_builder`]，行為不變。

use reqwest::Url;
use reqwest::redirect::{Action, Attempt, Policy};

/// 跟隨的跳數上限（與 reqwest 預設相同）。
const MAX_REDIRECTS: usize = 10;

/// 帶金鑰的請求遇到不可跟隨的重新導向。不可重試；只含主機與埠，不含路徑、查詢字串、金鑰。
///
/// 模型呼叫回傳的 `anyhow::Error` 可用 `downcast_ref::<RedirectRefused>()` 辨識。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RedirectRefused {
    /// 目標與原始請求不同主機、不同埠，或協定降級。
    CrossOrigin { from: String, to: String },
    /// 同來源但超過跳數上限。
    TooMany { host: String },
}

impl std::fmt::Display for RedirectRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CrossOrigin { from, to } => write!(
                f,
                "model endpoint {from} redirected to {to}; not followed, because the API key and request body would be sent there"
            ),
            Self::TooMany { host } => {
                write!(f, "model endpoint {host} redirected more than {MAX_REDIRECTS} times")
            }
        }
    }
}

impl std::error::Error for RedirectRefused {}

/// 原始請求 `origin` 可否帶著金鑰跟隨到 `next`：主機與埠相同且協定未降級，
/// 或同主機由 http:80 轉為 https:443。
fn may_follow(origin: &Url, next: &Url) -> bool {
    // Url 解析時已把主機名轉小寫，並把明寫的預設埠正規化。
    if origin.host_str().is_none() || origin.host_str() != next.host_str() {
        return false;
    }
    let ports = (origin.port_or_known_default(), next.port_or_known_default());
    match (origin.scheme(), next.scheme()) {
        ("http", "http") | ("https", "https") => ports.0 == ports.1,
        ("http", "https") => ports.0 == ports.1 || ports == (Some(80), Some(443)),
        _ => false,
    }
}

/// `scheme://host:port`，供錯誤訊息使用（不含帳密、路徑、查詢字串）。
fn origin_of(url: &Url) -> String {
    let host = url.host_str().unwrap_or("(no host)");
    match url.port_or_known_default() {
        Some(port) => format!("{}://{host}:{port}", url.scheme()),
        None => format!("{}://{host}", url.scheme()),
    }
}

/// `chain[0]` 為原始請求，其後為已跟隨的各跳。
fn check(chain: &[Url], next: &Url) -> Result<(), RedirectRefused> {
    let Some(origin) = chain.first() else {
        return Err(RedirectRefused::CrossOrigin { from: "(unknown)".into(), to: origin_of(next) });
    };
    if !may_follow(origin, next) {
        return Err(RedirectRefused::CrossOrigin { from: origin_of(origin), to: origin_of(next) });
    }
    if chain.len() > MAX_REDIRECTS {
        return Err(RedirectRefused::TooMany { host: origin_of(origin) });
    }
    Ok(())
}

fn decide(attempt: Attempt<'_>) -> Action {
    match check(attempt.previous(), attempt.url()) {
        Ok(()) => attempt.follow(),
        Err(refused) => attempt.error(refused),
    }
}

/// 帶模型金鑰的請求用的 `ClientBuilder`：[`super::client_builder`]＋同來源重新導向政策。
pub fn model_client_builder() -> reqwest::ClientBuilder {
    super::client_builder().redirect(Policy::custom(decide))
}

/// `model_client_builder().build()`。
pub fn model_client() -> reqwest::Client {
    model_client_builder()
        .build()
        .expect("reqwest client with redirect policy should build")
}

/// 取出 reqwest 錯誤內的 [`RedirectRefused`]。reqwest 自己的訊息會附完整目標 URL
/// （查詢字串可能含敏感值），所以顯示前要先換成這個型別。
pub fn redirect_refused(err: &reqwest::Error) -> Option<RedirectRefused> {
    let mut source = std::error::Error::source(err);
    while let Some(e) = source {
        if let Some(refused) = e.downcast_ref::<RedirectRefused>() {
            return Some(refused.clone());
        }
        source = e.source();
    }
    None
}

#[cfg(test)]
mod tests;
