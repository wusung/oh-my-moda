//! `WebFetch(domain:<主機>)` 規則（REQ-316 FR-316-17、SA-355 c-2a）。
//!
//! 網址取出主機後比對：`domain:x.com` 只符合 `x.com`；`domain:*.x.com` 只符合子網域（不含 `x.com` 本身）。
//! 主機轉小寫、去掉結尾的 `.`，不看連接埠與使用者資訊（`https://trusted@evil/` 的主機是 `evil`）。

use url::{Host, Url};

/// 網址的主機（小寫、無結尾 `.`）。無法解析、沒有主機（例：`file:` 或 `data:`）時為 `None`。
pub fn host_of(url: &str) -> Option<String> {
    let parsed = Url::parse(url.trim()).ok()?;
    let host = match parsed.host()? {
        Host::Domain(domain) => domain.to_ascii_lowercase(),
        Host::Ipv4(ip) => ip.to_string(),
        Host::Ipv6(ip) => ip.to_string(),
    };
    let host = host.trim_end_matches('.');
    (!host.is_empty()).then(|| host.to_string())
}

/// 規則的主機樣式（`domain:` 之後的文字，已正規化）；不是網域規則時為 `None`。
pub fn domain_pattern(pattern: &str) -> Option<String> {
    let domain = pattern.strip_prefix("domain:")?.trim().trim_end_matches('.').to_ascii_lowercase();
    (!domain.is_empty()).then_some(domain)
}

/// 主機 `host`（已由 [`host_of`] 正規化）是否符合規則樣式 `pattern`（已由 [`domain_pattern`] 正規化）。
pub fn matches(pattern: &str, host: &str) -> bool {
    match pattern.strip_prefix("*.") {
        Some(base) => host.len() > base.len() && host.ends_with(base) && host.as_bytes()[host.len() - base.len() - 1] == b'.',
        None => host == pattern,
    }
}

#[cfg(test)]
mod tests;
