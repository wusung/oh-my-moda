//! FR-323-05：供應商 baseURL 的網址檢查。
//!
//! 必須是 `https`；`http` 只允許 `localhost`、`127.0.0.0/8`、`[::1]`；不接受
//! 帳號密碼、query、fragment，也不接受 `${` 或 `{env:` 的網址變數。
//! 回傳的原因不含網址值（避免洩漏設定內容）。

use url::Url;

/// 檢查 baseURL（含版本路徑）。合法回 `Ok(())`，否則回 `Err(說明)`；說明不含網址值。
pub fn check_base_url(url: &str) -> Result<(), String> {
    if url.contains("${") || url.contains("{env:") {
        return Err("網址不得含 ${ 或 {env: 變數佔位符".into());
    }
    let parsed = Url::parse(url).map_err(|_| "網址格式無效：缺少協定".to_string())?;
    match parsed.scheme() {
        "https" => {}
        "http" => {
            let is_localhost = match parsed.host() {
                Some(url::Host::Domain(host)) => host.to_ascii_lowercase() == "localhost",
                Some(url::Host::Ipv4(addr)) => addr.octets()[0] == 127,
                Some(url::Host::Ipv6(addr)) => addr.is_loopback(),
                None => false,
            };
            if !is_localhost {
                return Err("http 端點僅限 localhost、127.0.0.0/8 與 [::1]；其他主機請使用 HTTPS 或 SSH 通道".into());
            }
        }
        _ => return Err("僅允許 https 端點（本機除外可用 http）".into()),
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("網址不得包含帳號密碼".into());
    }
    if parsed.query().is_some() {
        return Err("網址不得包含查詢字串".into());
    }
    if parsed.fragment().is_some() {
        return Err("網址不得包含片段".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
