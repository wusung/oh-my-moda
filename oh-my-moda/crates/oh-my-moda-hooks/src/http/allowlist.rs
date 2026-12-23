//! `allowedHttpHookUrls` 的比對（FR-305-08）。
//!
//! 樣式與網址都先拆成通訊協定、主機、port、路徑再逐項比對，`*` 不會跨越各部分，因此
//! `http://127.0.0.1:*` 不符合 `http://127.0.0.1:1@other/`。規則：
//! - `*` 符合任意長度的字元；單獨一個 `*` 符合所有網址。
//! - 主機不分大小寫，忽略結尾的一個 `.`；樣式中的 IP 與國際化名稱換成標準寫法。
//! - 沒寫 port 時只符合該通訊協定的預設 port。
//! - 沒寫路徑時只符合 `/`；但樣式以 `*` 結尾時不限路徑（`http://localhost:*`），結尾是主機時也不限 port。
//! - 路徑連同查詢字串比對，區分大小寫；片段與帳號密碼不參與。
use super::text::percent_decode;
use url::{Host, Url};

/// `patterns` 為 `None`（未設定）時不限制；空清單全部不符合。
pub(super) fn permits(patterns: Option<&[String]>, url: &Url) -> bool {
    patterns.is_none_or(|list| list.iter().any(|p| p.trim() == "*" || Pattern::parse(p).is_some_and(|p| p.matches(url))))
}

struct Pattern {
    scheme: String,
    host: String,
    /// `None`＝預設 port。
    port: Option<String>,
    /// `None`＝不限。
    path: Option<String>,
}

impl Pattern {
    /// 沒有 `://` 或主機的樣式無效，不符合任何網址。
    fn parse(pattern: &str) -> Option<Self> {
        let (scheme, rest) = pattern.trim().split_once("://")?;
        let rest = rest.split('#').next().unwrap_or_default();
        let (authority, path) = match rest.find(['/', '\\', '?']) {
            Some(at) => (&rest[..at], Some(&rest[at..])),
            None => (rest, None),
        };
        let authority = authority.rsplit('@').next().unwrap_or_default();
        // IPv6 的冒號在中括號內，不是 port 的分隔。
        let port_at = authority.rfind(':').filter(|at| *at > authority.rfind(']').unwrap_or(0));
        let (host, port) = match port_at {
            Some(at) => (&authority[..at], Some(&authority[at + 1..])),
            None => (authority, None),
        };
        if host.is_empty() {
            return None;
        }
        let open_ended = path.is_none() && authority.ends_with('*');
        Some(Self {
            scheme: scheme.to_ascii_lowercase(),
            host: normalize_host(host),
            port: port.map(str::to_string).or_else(|| open_ended.then(|| "*".to_string())),
            path: (!open_ended).then(|| match path {
                None => "/".to_string(),
                Some(query) if query.starts_with('?') => format!("/{query}"),
                Some(path) => path.replacen('\\', "/", 1),
            }),
        })
    }

    fn matches(&self, url: &Url) -> bool {
        let Some(host) = url.host_str() else { return false };
        let port = url.port_or_known_default();
        let port_matches = match &self.port {
            Some(pattern) => port.is_some_and(|p| glob(pattern, &p.to_string())),
            None => url.port().is_none(), // `url` 會省略預設 port
        };
        let path_matches = self.path.as_ref().is_none_or(|pattern| {
            let path = &url[url::Position::BeforePath..url::Position::AfterQuery];
            !hides_parent_dir(url.path()) && glob(pattern, path)
        });
        glob(&self.scheme, url.scheme()) && glob(&self.host, &normalize_host(host)) && port_matches && path_matches
    }
}

/// 小寫並去掉結尾的一個 `.`；沒有 `*` 時再換成標準寫法（例：`127.1` → `127.0.0.1`）。
fn normalize_host(host: &str) -> String {
    let host = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
    if host.contains('*') { host } else { Host::parse(&host).map_or(host, |h| h.to_string()) }
}

/// 路徑解碼後是否含 `..`（例：`/hooks/..%2fadmin`）。`url` 只處理一般寫法與 `%2e%2e`，
/// 伺服器可能再解碼，實際路徑就會離開樣式允許的範圍。
fn hides_parent_dir(path: &str) -> bool {
    let mut path = path.to_string();
    // 每次解碼都會變短，因此一定會停。
    loop {
        if path.split(['/', '\\']).any(|part| part == "..") {
            return true;
        }
        let decoded = percent_decode(&path);
        if decoded.len() >= path.len() {
            return false;
        }
        path = decoded;
    }
}

/// `*` 符合任意長度的字元，其餘逐字比對整個字串。
fn glob(pattern: &str, text: &str) -> bool {
    let Some((first, rest)) = pattern.split_once('*') else { return pattern == text };
    let Some(mut text) = text.strip_prefix(first) else { return false };
    let Some((middle, last)) = rest.rsplit_once('*') else { return text.ends_with(rest) };
    for part in middle.split('*') {
        let Some(at) = text.find(part) else { return false };
        text = &text[at + part.len()..];
    }
    text.ends_with(last)
}

#[cfg(test)]
mod tests;
