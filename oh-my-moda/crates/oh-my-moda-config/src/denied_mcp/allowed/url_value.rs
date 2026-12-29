//! 白名單 `serverUrl` 的變數值檢查（REQ-295 FR-295-06）。
//! 環境提供的值只能填滿它所在的那一段：不能新增、結束或跨越 URL 的分段，也不能帶入萬用字元。
//! 規則中的文字與 `:-` 預設值由規則作者寫，不檢查。

use crate::mcp_expand::Piece;
use url::Host;

/// 反斜線；URL 解析器把它當成斜線。
pub(super) const BACKSLASH: char = 92 as char;

/// 合併展開結果；任何一個環境值無效時，錯誤為第一個無效的變數名稱。
pub(super) fn join_checked(pieces: &[Piece]) -> Result<String, String> {
    let concat = |part: &[Piece]| part.iter().map(|p| p.text.as_str()).collect::<String>();
    for (i, piece) in pieces.iter().enumerate() {
        let Some(name) = &piece.env_name else { continue };
        if !fits(&concat(&pieces[..i]), &piece.text, &concat(&pieces[i + 1..])) {
            return Err(name.clone());
        }
    }
    Ok(concat(pieces))
}

fn is_slash(c: char) -> bool {
    c == '/' || c == BACKSLASH
}

/// `value` 放在 `before` 與 `after` 之間時，是否只填滿所在的分段。
fn fits(before: &str, value: &str, after: &str) -> bool {
    if value.contains(['*', '#', '?']) || value.to_ascii_lowercase().contains("%2a") {
        return false;
    }
    let Some((_, rest)) = before.split_once("://") else { return fits_scheme(value, after) };
    if rest.contains(['?', '#']) {
        return true;
    }
    if let Some(start) = rest.find(is_slash) {
        return fits_path(&rest[start..], value, after);
    }
    let end = after.find(|c| is_slash(c) || matches!(c, '?' | '#')).unwrap_or(after.len());
    fits_authority(rest, value, &after[..end])
}

/// 後面須直接接到 `://`；整個 URL 或 scheme 加 host 放在變數時一律無效。
fn fits_scheme(value: &str, after: &str) -> bool {
    let ok = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.' | '*'));
    !value.is_empty() && ok(value) && after.split_once("://").is_some_and(|(head, _)| ok(head))
}

/// `before`、`after` 只含主機與 port 的部分。
fn fits_authority(before: &str, value: &str, after: &str) -> bool {
    let bad = |c: char| is_slash(c) || c == '@' || c.is_whitespace() || c.is_control();
    if value.contains(bad) || after.contains('@') {
        return false;
    }
    let before = before.rsplit_once('@').map_or(before, |(_, host)| host);
    if let (_, Some(port)) = split_port(before) {
        return value.bytes().all(|b| b.is_ascii_digit()) && !(port.is_empty() && value.is_empty());
    }
    if value.is_empty() {
        // 只有接在完整主機之後才可以是空的，例如 `https://a.test${V}`
        return !before.is_empty() && !before.ends_with('.') && split_port(after).0.is_empty();
    }
    match split_port(value) {
        (host, Some(port)) => {
            let named = matches!(Host::parse(&format!("{before}{host}")), Ok(Host::Domain(_) | Host::Ipv6(_)));
            // IPv4 加 port 無效，照 Claude Code
            after.is_empty() && !host.is_empty() && port.parse::<u16>().is_ok() && named
        }
        (host, None) => Host::parse(&format!("{before}{host}{}", split_port(after).0)).is_ok(),
    }
}

/// 拆出主機之後的 `:<port>`；IPv6 位址內的 `:` 不算。
fn split_port(authority: &str) -> (&str, Option<&str>) {
    let from = authority.rfind(']').unwrap_or(0);
    match authority[from..].find(':') {
        Some(at) if from > 0 || !authority.starts_with('[') => (&authority[..from + at], Some(&authority[from + at + 1..])),
        _ => (authority, None),
    }
}

/// 值碰到的每一段，與前後文字合併後都不能是 `.` 或 `..`。
fn fits_path(before: &str, value: &str, after: &str) -> bool {
    let head = &before[before.rfind(is_slash).map_or(0, |i| i + 1)..];
    let tail = &after[..after.find(|c| is_slash(c) || matches!(c, '?' | '#')).unwrap_or(after.len())];
    // URL 解析器會先去除 Tab 與換行
    let touched: String = format!("{head}{value}{tail}").chars().filter(|c| !matches!(*c as u32, 9 | 10 | 13)).collect();
    touched.split(is_slash).all(|segment| !matches!(segment.to_ascii_lowercase().replace("%2e", ".").as_str(), "." | ".."))
}
