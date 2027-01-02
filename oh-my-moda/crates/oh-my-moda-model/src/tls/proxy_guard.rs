//! SA-376（REQ-327 FR-327-07～10）：代理選擇由 ommd 一律做出，不分端點的協定。
//!
//! 任何情況都不得讓該經過代理的請求默默改為直接連線。代理網址無效或協定不支援時，
//! 回報變數名與原因，不重試、`NO_PROXY` 涵蓋端點時才直接連線。
//!
//! `InvalidProxy` 記錄兩種原因：`Url`（網址無法解析）與 `Protocol`（協定不支援，
//!（例如 `socks5://`）。`SCHEMES` 僅保留 `http`、`https`，因此 `SOCKS5://`
//! 等大寫協定也會被判定為不支援。
//!
//! 六個變數（STARTUP_PROXY_VARS 與 ALL_VARS）都沒有值時原樣回傳 builder，保留
//! macOS／Windows 系統代理；`Direct` 呼叫 `no_proxy()`（不可省，否則 `reqwest`
//! 會自行讀 ALL_PROXY）；`Use`／`Blocked` 安裝 `Resolver` 與 `Proxy::all`。

use http::Uri;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::{ClientBuilder, NoProxy, Proxy, Url};
use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::sync::Arc;

/// 無法解析時啟動就結束的變數，依 FR-327-07 的優先序。
pub const STARTUP_PROXY_VARS: [&str; 4] = ["https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY"];
/// 只影響要經過它的請求；兩者都設時使用小寫（照 Claude Code），小寫無法使用才看大寫。
const ALL_VARS: [&str; 2] = ["all_proxy", "ALL_PROXY"];
/// `reqwest` 會嘗試連線的協定；其他協定（socks* 等）由這裡回報不支援。
const SCHEMES: [&str; 2] = ["http", "https"];

/// 代理變數的網址無法使用或協定不支援。訊息不含變數的值，因為可能有帳號密碼。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reason {
    Url,
    Protocol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidProxy {
    name: &'static str,
    reason: Reason,
}

impl std::fmt::Display for InvalidProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.reason {
            Reason::Url => write!(
                f,
                "{} is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)",
                self.name
            ),
            Reason::Protocol => write!(
                f,
                "{} uses an unsupported proxy protocol; only http:// and https:// proxies are supported (no request was sent)",
                self.name
            ),
        }
    }
}

impl Error for InvalidProxy {}

/// `value` 是否為無法解析的代理網址；空值與只有空白視為沒有設定。
fn is_invalid_proxy_url(value: impl AsRef<OsStr>) -> bool {
    matches!(parse(Some(value.as_ref())), Value::Invalid)
}

/// 四個代理變數中第一個無法解析的；有的話不得送出任何請求。`env` 查詢變數的值。
pub fn invalid_startup_proxy(env: impl Fn(&str) -> Option<OsString>) -> Option<&'static str> {
    STARTUP_PROXY_VARS
        .into_iter()
        .find(|name| env(name).is_some_and(is_invalid_proxy_url))
}

/// 第一個因協定不支援而略過的 `all_proxy`／`ALL_PROXY` 變數名。
pub fn skipped_all_proxy(env: impl Fn(&str) -> Option<OsString>) -> Option<&'static str> {
    for name in ALL_VARS {
        match parse(env(name).as_deref()) {
            Value::Usable(url) if !SCHEMES.contains(&url.scheme()) => return Some(name),
            _ => continue,
        }
    }
    None
}

/// 請求失敗是因為代理網址無效時，回傳原因。這類失敗不應重試。
///
/// `InvalidProxy` 可能置於 `reqwest::Error` 本身（`Kind::Custom`），也可能置於其
/// `source()` 鏈中；兩者都要檢查，否則會漏掉，導致錯誤被包成可重試的
/// `TransportError`，且訊息不含代理變數名（D-245 K5）。
pub fn invalid_proxy(error: &reqwest::Error) -> Option<InvalidProxy> {
    if let Some(invalid) = (error as &dyn std::error::Error).downcast_ref::<InvalidProxy>() {
        return Some(*invalid);
    }
    let mut source = error.source();
    while let Some(cause) = source {
        if let Some(invalid) = cause.downcast_ref::<InvalidProxy>() {
            return Some(*invalid);
        }
        source = cause.source();
    }
    None
}

/// 顯示用的錯誤文字：代理網址無效時只說明原因，其他錯誤維持 `reqwest` 的訊息；
/// 憑證驗證失敗（UnknownIssuer）時加上 CA 提示；用戶端憑證問題直接接 `: `。
pub fn describe_error(error: &reqwest::Error) -> String {
    let base = invalid_proxy(error).map_or_else(|| error.to_string(), |invalid| invalid.to_string());
    if let Some(hint) = super::ca_hint::ca_hint(error) {
        format!("{base}: invalid peer certificate: UnknownIssuer; {hint}")
    } else if let Some(hint) = super::connection_hint(error) {
        format!("{base}: {hint}")
    } else {
        base
    }
}

/// 代理網址無效時回 [`InvalidProxy`]（可 downcast），其他錯誤原樣轉換；
/// 憑證驗證失敗時保留可 downcast 的原錯誤並加上 CA 提示。
pub fn request_error(error: reqwest::Error) -> anyhow::Error {
    if let Some(invalid) = invalid_proxy(&error) {
        return anyhow::Error::new(invalid);
    }
    if super::connection_hint(&error).is_some() {
        let desc = describe_error(&error);
        return anyhow::Error::new(error).context(desc);
    }
    error.into()
}

#[derive(Debug, PartialEq)]
enum Value {
    Unset,
    Usable(Url),
    Invalid,
}

/// 沒有協定的 `主機:連接埠` 視為 `http://`；不是 UTF-8 的值視為無法解析。
fn parse(value: Option<&OsStr>) -> Value {
    let Some(value) = value else { return Value::Unset };
    let Some(value) = value.to_str().map(str::trim) else { return Value::Invalid };
    if value.is_empty() {
        return Value::Unset;
    }
    let url = match value {
        v if v.contains("://") => Url::parse(v),
        // `http:/p:8080` 少了一條斜線；補上協定會變成名為 `http` 的主機。
        v if v.contains(":/") => return Value::Invalid,
        v => Url::parse(&format!("http://{v}")),
    };
    match url {
        // 正規化後的網址也必須是 `reqwest` 讀得懂的。
        Ok(url) if url.has_host() && has_authority(url.as_str()) => Value::Usable(url),
        _ => Value::Invalid,
    }
}

fn has_authority(url: &str) -> bool {
    url.parse::<Uri>().is_ok_and(|uri| uri.authority().is_some())
}

/// 要用的代理。
#[derive(Debug, PartialEq)]
enum Choice {
    Direct,
    Use(Url, &'static str),
    Blocked(InvalidProxy),
}

/// 代理一律由 ommd 選擇，不分端點的協定。
pub(super) fn apply(builder: ClientBuilder) -> ClientBuilder {
    apply_with(builder, &|name: &str| std::env::var_os(name))
}

fn apply_with(builder: ClientBuilder, env: &impl Fn(&str) -> Option<OsString>) -> ClientBuilder {
    // `reqwest` 在 CGI 環境完全不使用代理變數，因為 `HTTP_PROXY` 可能來自請求標頭。
    if env("REQUEST_METHOD").is_some() {
        return builder;
    }
    // 六個變數都沒有值（空白視為沒有）→ 原樣回傳 builder，保留 macOS／Windows 系統代理。
    let all_unset = STARTUP_PROXY_VARS
        .into_iter()
        .chain(ALL_VARS)
        .all(|name| matches!(parse(env(name).as_deref()), Value::Unset));
    if all_unset {
        return builder;
    }

    let no_proxy = no_proxy(env).unwrap_or_default();
    let hosts = NoProxy::from_string(&no_proxy);
    let choice = choose(env);
    let selected = match &choice {
        Choice::Use(url, name) => url.host_str().map(|host| (host.to_string(), *name)),
        _ => None,
    };
    let Some(proxy) = choice.proxy(Proxy::all) else {
        // `Direct`：呼叫 no_proxy() 不可省，否則 reqwest 會自行讀 ALL_PROXY。
        return builder.no_proxy();
    };
    builder.dns_resolver(Arc::new(Resolver { selected })).proxy(proxy.no_proxy(hosts))
}

/// 不經過代理的主機：小寫優先，內容以逗號或任何空白分隔，去掉空項目後以 `,` 重組。
/// loopback 沒有例外。`no_proxy` 為空白時，改看 `NO_PROXY`。
fn no_proxy(env: &impl Fn(&str) -> Option<OsString>) -> Option<String> {
    let joined = |name| {
        let value = env(name)?.to_string_lossy().into_owned();
        let hosts: Vec<_> = value.split(|c: char| c == ',' || c.is_whitespace()).filter(|h| !h.is_empty()).collect();
        (!hosts.is_empty()).then(|| hosts.join(","))
    };
    joined("no_proxy").or_else(|| joined("NO_PROXY"))
}

/// 依 FR-327-07 的順序選擇代理，不再分端點協定。
fn choose(env: &impl Fn(&str) -> Option<OsString>) -> Choice {
    // 1. STARTUP_PROXY_VARS 有值就只看它。
    if let Some((name, value)) = first_set(STARTUP_PROXY_VARS, env) {
        return match value {
            Value::Invalid => Choice::Blocked(InvalidProxy { name, reason: Reason::Url }),
            Value::Usable(url) => {
                if SCHEMES.contains(&url.scheme()) {
                    Choice::Use(url, name)
                } else {
                    Choice::Blocked(InvalidProxy { name, reason: Reason::Protocol })
                }
            }
            Value::Unset => unreachable!(), // first_set 跳過 Unset
        };
    }

    // 2. 都沒有值時看 all_proxy、ALL_PROXY（小寫在前）。
    let mut invalid_all: Option<&'static str> = None;
    for name in ALL_VARS {
        match parse(env(name).as_deref()) {
            Value::Unset => continue,
            Value::Invalid => {
                if invalid_all.is_none() {
                    invalid_all = Some(name);
                }
                continue;
            }
            Value::Usable(url) => {
                if SCHEMES.contains(&url.scheme()) {
                    return Choice::Use(url, name);
                }
                // 協定不支援的略過（視同沒有設定）。
                continue;
            }
        }
    }

    if let Some(name) = invalid_all {
        return Choice::Blocked(InvalidProxy { name, reason: Reason::Url });
    }

    // 3. 其餘 → Direct。
    Choice::Direct
}

fn first_set<const N: usize>(
    names: [&'static str; N],
    env: &impl Fn(&str) -> Option<OsString>,
) -> Option<(&'static str, Value)> {
    names
        .into_iter()
        .map(|name| (name, parse(env(name).as_deref())))
        .find(|(_, value)| *value != Value::Unset)
}

impl Choice {
    fn proxy(self, build: fn(String) -> reqwest::Result<Proxy>) -> Option<Proxy> {
        let url = match self {
            Choice::Direct => return None,
            Choice::Use(url, _) => url.into(),
            Choice::Blocked(invalid) => format!("http://{}", invalid.host()),
        };
        // 網址都已解析過。錯誤內容可能含帳號密碼，不放進訊息。
        Some(build(url).unwrap_or_else(|_| panic!("parsed proxy URL should be accepted")))
    }
}

impl InvalidProxy {
    /// 代表這個變數的主機名稱；`.invalid` 保證不是真實的主機。
    /// `Reason::Protocol` 在 `-upper`／`-lower` 之後加 `-protocol`。
    fn host(self) -> String {
        let case = if self.name.starts_with(|c: char| c.is_ascii_uppercase()) {
            "upper"
        } else {
            "lower"
        };
        let suffix = if self.reason == Reason::Protocol { "-protocol" } else { "" };
        format!(
            "{}-{case}{suffix}.ommd-invalid-proxy.invalid",
            self.name.to_ascii_lowercase().replace('_', "-")
        )
    }
}

/// 代理變數的主機名稱與變數名，供 `Resolver` 比對合成主機。
fn all_invalid_proxies() -> impl Iterator<Item = InvalidProxy> {
    STARTUP_PROXY_VARS
        .into_iter()
        .chain(ALL_VARS)
        .flat_map(|name| [Reason::Url, Reason::Protocol].into_iter().map(move |reason| InvalidProxy { name, reason }))
}

/// 代表無效變數的主機回報錯誤；代理變數的主機無法解析時回報該變數的 [`InvalidProxy`]（不重試）。
/// 其他主機照常由系統解析。
#[derive(Default)]
struct Resolver {
    /// 被選用代理的（主機，變數名）。DNS 失敗時一律回 `Reason::Url`；
    /// 被封鎖的代理主機在 `all_invalid_proxies` 迴圈已先處理。
    selected: Option<(String, &'static str)>,
}

impl Resolve for Resolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_ascii_lowercase();

        // 被封鎖代理的合成主機：立即回報 InvalidProxy，不查 DNS。
        for invalid in all_invalid_proxies() {
            if invalid.host() == host {
                return Box::pin(async move { Err(invalid.into()) });
            }
        }

        // 被選用的代理主機：DNS 失敗時回報 InvalidProxy（原因為 Url）。
        if let Some((ref proxy_host, var)) = self.selected {
            if proxy_host == &host {
                return Box::pin(async move {
                    match tokio::net::lookup_host((host, 0)).await {
                        Ok(found) => Ok(Box::new(found.collect::<Vec<_>>().into_iter()) as Addrs),
                        Err(_) => Err(InvalidProxy { name: var, reason: Reason::Url }.into()),
                    }
                });
            }
        }

        Box::pin(async move {
            match tokio::net::lookup_host((host, 0)).await {
                Ok(found) => Ok(Box::new(found.collect::<Vec<_>>().into_iter()) as Addrs),
                Err(error) => Err(error.into()),
            }
        })
    }
}

#[cfg(test)]
mod tests;
