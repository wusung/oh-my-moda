//! D-245（REQ-327 FR-327-09）：代理網址無法解析時，要經過它的請求失敗，不改為直接連線。
//!
//! `reqwest` 會略過它讀不懂的代理變數而直接連線。變數都讀得懂時，代理設定仍由 `reqwest` 讀取，這裡只替換名稱解析
//! （代理主機無法解析時回報變數名，見 [`Resolver`]）；否則由 [`choose`] 選擇代理。要經過無效代理的請求改送到
//! 不存在的代理主機，由 [`Resolver`] 直接回報 [`InvalidProxy`]，不查詢 DNS。`NO_PROXY` 涵蓋的主機照常直接連線。

use http::Uri;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::{ClientBuilder, NoProxy, Proxy, Url};
use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::sync::Arc;

/// 無法解析時啟動就結束的變數，依 FR-327-07 的優先序。
pub const STARTUP_PROXY_VARS: [&str; 4] = ["https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY"];
/// 只影響要經過它的請求；兩者都設時使用小寫（照 Claude Code），小寫無法使用才看大寫。
const ALL_VARS: [&str; 2] = ["ALL_PROXY", "all_proxy"];
/// `reqwest` 會嘗試連線的協定；`socks*` 由它回報不支援。其他協定會被略過而直接連線。
const SCHEMES: [&str; 6] = ["http", "https", "socks4", "socks4a", "socks5", "socks5h"];

/// 代理變數的網址無法使用。訊息不含變數的值，因為可能有帳號密碼。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidProxy(&'static str);

impl std::fmt::Display for InvalidProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)", self.0)
    }
}

impl Error for InvalidProxy {}

/// 四個代理變數中第一個無法解析的；有的話不得送出任何請求。`env` 查詢變數的值。
pub fn invalid_startup_proxy(env: impl Fn(&str) -> Option<OsString>) -> Option<&'static str> {
    STARTUP_PROXY_VARS.into_iter().find(|name| env(name).is_some_and(is_invalid_proxy_url))
}

/// `value` 是否為無法解析的代理網址；空值與只有空白視為沒有設定。
fn is_invalid_proxy_url(value: impl AsRef<OsStr>) -> bool {
    matches!(parse(Some(value.as_ref())), Value::Invalid)
}

/// 請求失敗是因為代理網址無效時，回傳原因。這類失敗不應重試。
pub fn invalid_proxy(error: &reqwest::Error) -> Option<InvalidProxy> {
    let mut source = error.source();
    while let Some(cause) = source {
        if let Some(invalid) = cause.downcast_ref::<InvalidProxy>() {
            return Some(*invalid);
        }
        source = cause.source();
    }
    None
}

/// 顯示用的錯誤文字：代理網址無效時只說明原因，其他錯誤維持 `reqwest` 的訊息。
pub fn describe_error(error: &reqwest::Error) -> String {
    invalid_proxy(error).map_or_else(|| error.to_string(), |invalid| invalid.to_string())
}

/// 代理網址無效時回 [`InvalidProxy`]（可 downcast），其他錯誤原樣轉換。
pub fn request_error(error: reqwest::Error) -> anyhow::Error {
    invalid_proxy(&error).map_or_else(|| error.into(), anyhow::Error::new)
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

/// 某個協定的請求要用的代理。
#[derive(Debug, PartialEq)]
enum Choice {
    Direct,
    Use(Url),
    Blocked(InvalidProxy),
}

/// 變數都讀得懂，而且大小寫沒有不同的值時，代理設定由 `reqwest` 自己讀取；這裡只安裝 [`Resolver`]。
pub(super) fn apply(builder: ClientBuilder) -> ClientBuilder {
    apply_with(builder, &|name: &str| std::env::var_os(name))
}

fn apply_with(builder: ClientBuilder, env: &impl Fn(&str) -> Option<OsString>) -> ClientBuilder {
    // `reqwest` 在 CGI 環境完全不使用代理變數，因為 `HTTP_PROXY` 可能來自請求標頭。
    if env("REQUEST_METHOD").is_some() {
        return builder;
    }
    // 代理主機無法解析時回報變數名（`InvalidProxy`），不進入重試（D-290）。
    let proxy_hosts = proxy_hosts(env);
    if reqwest_reads_all(env) {
        return if proxy_hosts.is_empty() { builder } else { builder.dns_resolver(Arc::new(Resolver { proxy_hosts })) };
    }
    let http = choose(["http_proxy", "HTTP_PROXY"], env);
    let https = choose(["https_proxy", "HTTPS_PROXY"], env);
    let builder = builder.dns_resolver(Arc::new(Resolver { proxy_hosts }));
    let proxies = [http.proxy(Proxy::http), https.proxy(Proxy::https)];
    let no_proxy = no_proxy(env).unwrap_or_default();
    proxies.into_iter().flatten().fold(builder, |b, proxy| b.proxy(proxy.no_proxy(NoProxy::from_string(&no_proxy))))
}

/// 不經過代理的主機：小寫優先，空白視為未設定。
fn no_proxy(env: &impl Fn(&str) -> Option<OsString>) -> Option<String> {
    let set = |name| env(name).map(|v| v.to_string_lossy().into_owned()).filter(|v| !v.trim().is_empty());
    set("no_proxy").or_else(|| set("NO_PROXY"))
}

/// `reqwest` 讀到的結果是否與這裡的選擇一致。只要設了大寫，它就不看小寫，即使大寫是空值。
fn reqwest_reads_all(env: &impl Fn(&str) -> Option<OsString>) -> bool {
    let pairs = [["HTTP_PROXY", "http_proxy"], ["HTTPS_PROXY", "https_proxy"], ALL_VARS];
    let proxies = pairs.iter().all(|[upper, lower]| {
        let (upper, lower) = (env(upper), env(lower));
        let hidden = upper.is_some() && upper != lower && parse(lower.as_deref()) != Value::Unset;
        !hidden && [upper, lower].iter().flatten().all(|value| reqwest_reads(value))
    });
    let upper = env("NO_PROXY");
    proxies && (upper.is_none() || no_proxy(env).is_none_or(|used| upper.is_some_and(|v| v.to_string_lossy() == used)))
}

fn reqwest_reads(value: &OsStr) -> bool {
    let url = match parse(Some(value)) {
        Value::Unset => return true,
        Value::Invalid => return false,
        Value::Usable(url) => url,
    };
    // 帳號密碼中未編碼的 `@` 會使兩邊切出不同的主機。
    SCHEMES.contains(&url.scheme()) && value.to_str().is_some_and(|v| has_authority(v) && v.matches('@').count() <= 1)
}

/// 該協定的變數優先，其次是 `ALL_PROXY`，與 `reqwest` 相同。`ALL_PROXY` 無法解析時，
/// 改依 FR-327-07 的順序使用其他變數，不分端點的協定；都沒有設定才失敗。
fn choose(own: [&'static str; 2], env: &impl Fn(&str) -> Option<OsString>) -> Choice {
    let lower = ("all_proxy", parse(env("all_proxy").as_deref()));
    let all = if matches!(lower.1, Value::Usable(_)) { Some(lower) } else { first_set(ALL_VARS, env) };
    let chosen = match all {
        Some((_, Value::Invalid)) => first_set(STARTUP_PROXY_VARS, env).or(all),
        _ => first_set(own, env).or(all),
    };
    match chosen {
        None => Choice::Direct,
        Some((_, Value::Usable(url))) if SCHEMES.contains(&url.scheme()) => Choice::Use(url),
        Some((name, _)) => Choice::Blocked(InvalidProxy(name)),
    }
}

fn first_set<const N: usize>(
    names: [&'static str; N],
    env: &impl Fn(&str) -> Option<OsString>,
) -> Option<(&'static str, Value)> {
    names.into_iter().map(|name| (name, parse(env(name).as_deref()))).find(|(_, value)| *value != Value::Unset)
}

impl Choice {
    fn proxy(self, build: fn(String) -> reqwest::Result<Proxy>) -> Option<Proxy> {
        let url = match self {
            Choice::Direct => return None,
            Choice::Use(url) => url.into(),
            Choice::Blocked(invalid) => format!("http://{}", invalid.host()),
        };
        // 網址都已解析過。錯誤內容可能含帳號密碼，不放進訊息。
        Some(build(url).unwrap_or_else(|_| panic!("parsed proxy URL should be accepted")))
    }
}

impl InvalidProxy {
    /// 代表這個變數的主機名稱；`.invalid` 保證不是真實的主機。
    fn host(self) -> String {
        let case = if self.0.starts_with(|c: char| c.is_ascii_uppercase()) { "upper" } else { "lower" };
        format!("{}-{case}.ommd-invalid-proxy.invalid", self.0.to_ascii_lowercase().replace('_', "-"))
    }
}

/// 代理變數的主機名稱與變數名，依 `ALL_VARS`、`STARTUP_PROXY_VARS` 順序（同一主機時取先出現的）。
fn proxy_hosts(env: &impl Fn(&str) -> Option<OsString>) -> Vec<(String, &'static str)> {
    ALL_VARS
        .into_iter()
        .chain(STARTUP_PROXY_VARS)
        .filter_map(|name| match parse(env(name).as_deref()) {
            Value::Usable(url) => url.host_str().map(|host| (host.to_string(), name)),
            _ => None,
        })
        .collect()
}

/// 代表無效變數的主機回報錯誤；代理變數的主機無法解析時回報該變數的 [`InvalidProxy`]（不重試）。
/// 其他主機照常由系統解析。
#[derive(Default)]
struct Resolver {
    proxy_hosts: Vec<(String, &'static str)>,
}

impl Resolve for Resolver {
    fn resolve(&self, name: Name) -> Resolving {
        // `proxy_hosts` 經 `Url` 正規化為小寫，reqwest 傳入的主機名稱保留原大小寫；比對前統一小寫（D-290）。
        let host = name.as_str().to_ascii_lowercase();
        let proxy = self.proxy_hosts.iter().find(|(h, _)| *h == host).map(|(_, var)| *var);
        Box::pin(async move {
            let mut names = STARTUP_PROXY_VARS.into_iter().chain(ALL_VARS).map(InvalidProxy);
            if let Some(invalid) = names.find(|v| v.host() == host) {
                return Err(invalid.into());
            }
            match tokio::net::lookup_host((host, 0)).await {
                Ok(found) => Ok(Box::new(found.collect::<Vec<_>>().into_iter()) as Addrs),
                Err(error) => match proxy {
                    Some(var) => Err(InvalidProxy(var).into()),
                    None => Err(error.into()),
                },
            }
        })
    }
}

#[cfg(test)]
mod tests;
