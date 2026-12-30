//! FR-323-05：供應商 baseURL 的網址檢查。
//!
//! 必須是 `https`；`http` 只允許 `localhost`、`127.0.0.0/8`、`[::1]`；不接受
//! 帳號密碼、query、fragment，也不接受 `${` 或 `{env:` 的網址變數。
//! 回傳的原因不含網址值（避免洩漏設定內容）。

/// 檢查 baseURL（含版本路徑）。合法回 `Ok(())`，否則回 `Err(說明)`；說明不含網址值。
pub fn check_base_url(url: &str) -> Result<(), String> {
    let (scheme, rest) = split_scheme(url)?;
    match scheme {
        "https" => {}
        "http" => {
            let host = host_part(rest);
            if !is_localhost(host) {
                return Err("http 端點僅限 localhost、127.0.0.0/8 與 [::1]；其他主機請使用 HTTPS 或 SSH 通道".into());
            }
        }
        _ => return Err("僅允許 https 端點（本機除外可用 http）".into()),
    }
    if rest.contains('@') {
        return Err("網址不得包含帳號密碼".into());
    }
    if rest.contains('?') {
        return Err("網址不得包含查詢字串".into());
    }
    if rest.contains('#') {
        return Err("網址不得包含片段".into());
    }
    if url.contains("${") || url.contains("{env:") {
        return Err("網址不得含 ${ 或 {env: 變數佔位符".into());
    }
    Ok(())
}

/// 切出 `scheme://` 前的協定名稱；無協定或無法剖析則回傳錯誤。
fn split_scheme(url: &str) -> Result<(&str, &str), String> {
    let (scheme, rest) = url.split_once("://").ok_or_else(|| "網址格式無效：缺少協定".to_string())?;
    if rest.is_empty() {
        return Err("網址格式無效：缺少主機".into());
    }
    Ok((scheme, rest))
}

/// 從 `host:port/path...` 中取出主機部分。
fn host_part(rest: &str) -> &str {
    let authority = rest.split('/').next().unwrap_or(rest);
    authority.split(':').next().unwrap_or(authority)
}

/// 主機是否為本機位址（FR-323-05 允許 http 的範圍）。
fn is_localhost(host: &str) -> bool {
    if host == "localhost" || host == "::1" {
        return true;
    }
    let Ok(addr) = host.parse::<std::net::Ipv4Addr>() else { return false };
    addr.octets()[0] == 127
}

#[cfg(test)]
mod tests;
