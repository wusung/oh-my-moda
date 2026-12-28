//! `WebFetch(domain:<主機>)` 規則（REQ-316 FR-316-10、12；SA-355 c-2a）。
//!
//! 網址與規則都經 [`normalize_host`]（同一個 `url` 解析器）取得主機，因此國際化網域（punycode）、
//! IPv6 化簡、大小寫與結尾 `.` 在兩邊一致。`domain:x.com` 只符合 `x.com`；`domain:*.x.com` 只符合子網域
//! （不含 `x.com` 本身）；`domain:*` 符合任何有主機的網址。不看連接埠與使用者資訊。

use url::Url;

/// 主機的正規化：`url` 解析後的 `host_str()`（網域小寫、punycode；IPv6 為方括號形式），去掉結尾 `.`。
/// 無法解析、沒有主機時為 `None`。
pub fn normalize_host(text: &str) -> Option<String> {
    let parsed = Url::parse(text.trim()).ok()?;
    let host = parsed.host_str()?.trim_end_matches('.');
    (!host.is_empty()).then(|| host.to_string())
}

/// 網址的主機（[`normalize_host`]）。
pub fn host_of(url: &str) -> Option<String> {
    normalize_host(url)
}

/// `domain:` 之後的文字含主機以外的內容時的原因（路徑、連接埠、使用者資訊、查詢、空白）；有效或不是網域規則時為 `None`。
/// IPv6 的方括號寫法允許；方括號之後不得有內容（例如連接埠）。
pub fn invalid_domain_text(pattern: &str) -> Option<&'static str> {
    let domain = pattern.strip_prefix("domain:")?;
    if domain.chars().any(|c| matches!(c, '/' | '\\' | '?' | '#' | '@') || c.is_whitespace()) {
        return Some("含路徑、查詢、使用者資訊或空白");
    }
    if let Some(rest) = domain.strip_prefix('[') {
        return (!rest.contains(']') || rest.split_once(']').is_some_and(|(_, after)| !after.is_empty()))
            .then_some("的 IPv6 位址格式不正確（連接埠不可寫在方括號之後）");
    }
    domain.contains(':').then_some("含連接埠")
}

/// 規則的主機樣式（`domain:` 之後的文字）。`*` 為任何主機；`*.` 開頭為子網域樣式（其餘部分同樣正規化）。
/// 解析失敗時保留小寫文字，不會因此符合任何主機。不是網域規則時為 `None`。
pub fn domain_pattern(pattern: &str) -> Option<String> {
    let domain = pattern.strip_prefix("domain:")?.trim();
    if domain == "*" {
        return Some("*".to_string());
    }
    let (wildcard, base) = match domain.strip_prefix("*.") {
        Some(base) => ("*.", base),
        None => ("", domain),
    };
    let base = normalize_host(&format!("http://{base}/")).unwrap_or_else(|| base.trim_end_matches('.').to_ascii_lowercase());
    (!base.is_empty()).then(|| format!("{wildcard}{base}"))
}

/// 主機 `host`（已由 [`host_of`] 正規化）是否符合 `pattern`（已由 [`domain_pattern`] 正規化）。
pub fn matches(pattern: &str, host: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    match pattern.strip_prefix("*.") {
        Some(base) => host.len() > base.len() && host.ends_with(base) && host.as_bytes()[host.len() - base.len() - 1] == b'.',
        None => host == pattern,
    }
}

#[cfg(test)]
mod tests;
