//! 直接連線或經 proxy 的選擇（FR-305-15，照 Claude Code 實測 P1～P8）。
use hyper::Uri;
use hyper::header::HeaderValue;
use hyper_util::client::proxy::matcher::Matcher;
use url::{Host, Url};

/// proxy 相關的環境變數；小寫優先，同 ommd 的其他連線（照 Claude Code）。
#[derive(Default)]
pub(super) struct ProxyEnv {
    http: Option<String>,
    https: Option<String>,
    no_proxy: String,
}

impl ProxyEnv {
    pub(super) fn from_vars(vars: impl Fn(&str) -> Option<String>) -> Self {
        let get = |upper: &str| {
            [upper.to_ascii_lowercase(), upper.to_string()].iter().find_map(|n| vars(n).filter(|v| !v.trim().is_empty()))
        };
        Self { http: get("HTTP_PROXY"), https: get("HTTPS_PROXY"), no_proxy: get("NO_PROXY").unwrap_or_default() }
    }
}

pub(super) enum Route {
    Direct,
    /// `http` 或 `https` 的 proxy 網址；帳號密碼以 [`basic_auth`] 取得，不得顯示。
    Proxy(Url),
}

/// proxy 設定無效時回傳錯誤，不改為直接連線；訊息不含設定值。
pub(super) fn route(url: &Url, env: &ProxyEnv) -> Result<Route, String> {
    let proxy = match url.scheme() {
        "https" => env.https.as_ref().or(env.http.as_ref()),
        _ => env.http.as_ref(),
    };
    let Some(proxy) = proxy else { return Ok(Route::Direct) };
    if is_loopback(url) || bypasses(url, &env.no_proxy) {
        return Ok(Route::Direct);
    }
    let proxy = proxy.trim();
    let proxy = if proxy.contains("://") { proxy.to_string() } else { format!("http://{proxy}") };
    let proxy = Url::parse(&proxy).map_err(|_| "invalid proxy URL in HTTP_PROXY or HTTPS_PROXY".to_string())?;
    match proxy.scheme() {
        "http" | "https" => Ok(Route::Proxy(proxy)),
        other => Err(format!("unsupported proxy protocol {other}:")),
    }
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(name)) => name.strip_suffix('.').unwrap_or(name).eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.to_canonical().is_loopback(),
        None => false,
    }
}

/// 是否列在 `NO_PROXY`；規則與 ommd 其他連線使用同一份實作（網域含子網域、IP、CIDR、`*`）。
fn bypasses(url: &Url, no_proxy: &str) -> bool {
    let host = url.host_str().unwrap_or_default();
    let Ok(uri) = format!("http://{}/", host.strip_suffix('.').unwrap_or(host)).parse::<Uri>() else { return false };
    Matcher::builder().all("http://proxy.invalid").no(no_proxy).build().intercept(&uri).is_none()
}

/// 網址中帳號密碼的 `Basic` 標頭值；沒有帳號密碼時為 `None`。
/// 借用 `Matcher` 的解碼與 base64，不為此直接相依另一個套件。
pub(super) fn basic_auth(url: &Url) -> Option<HeaderValue> {
    if url.username().is_empty() && url.password().is_none() {
        return None;
    }
    let source = format!("http://{}:{}@auth.invalid", url.username(), url.password().unwrap_or_default());
    let any = Uri::from_static("http://any.invalid/");
    Matcher::builder().all(source).build().intercept(&any)?.basic_auth().cloned()
}

#[cfg(test)]
mod tests;
