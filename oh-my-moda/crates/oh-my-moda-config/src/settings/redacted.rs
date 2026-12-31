//! `model.api_key`、HTTP 標頭值、網址中的帳號密碼等機密內容的遮蔽。
//! `/config` 以 `{:#?}` 印出整份設定，這些欄位只顯示「有無設定」，不顯示值。

/// 遮蔽金鑰值。空字串回 `""`，有值則回 `"<secret>"`，不印出實際內容。
pub(super) fn secret(value: &str) -> &'static str {
    if value.is_empty() { "" } else { "<secret>" }
}

/// 遮蔽網址中的使用者資訊、密碼、查詢字串與片段。
///
/// 空字串回空字串；`url::Url::parse` 失敗回 `<invalid URL>`；成功時移除
/// 帳號、密碼、查詢字串與片段。原本有帳號、密碼或查詢字串時，結尾
/// 加 ` (credentials or query hidden)`。沒有可移除的內容時原樣回傳
/// `value`，不使用重新組成的網址（避免多出結尾的 `/`）。
pub(super) fn url(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let Ok(parsed) = url::Url::parse(value) else {
        return "<invalid URL>".to_string();
    };
    let removable = !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some();
    if !removable {
        return value.to_string();
    }
    let mut out = String::new();
    out.push_str(parsed.scheme());
    out.push_str("://");
    if let Some(host) = parsed.host_str() {
        out.push_str(host);
    }
    if let Some(port) = parsed.port() {
        out.push(':');
        out.push_str(&port.to_string());
    }
    out.push_str(parsed.path());
    if parsed.username() != "" || parsed.password().is_some() || parsed.query().is_some() {
        out.push_str(" (credentials or query hidden)");
    }
    out
}

#[cfg(test)]
mod tests;
