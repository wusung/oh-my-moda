//! 新版請求把本文的部分內容重複寫在標頭（D-333；規格 `basic/transports/streamable-http`）。
//!
//! 值的編碼照「Encoding examples」：
//! 只含 0x20～0x7E 與 tab、前後沒有空白、也不是 `=?base64?…?=` 形式時照原文；
//! 否則 `=?base64?<UTF-8 標準 base64>?=`。

use reqwest::header::HeaderValue;
use serde_json::Value;

/// `Mcp-Method`，以及有對應欄位時的 `Mcp-Name`。
pub(super) fn standard(body: &Value) -> Vec<(&'static str, HeaderValue)> {
    let Some(method) = body["method"].as_str() else { return Vec::new() };
    let name = match method {
        "tools/call" | "prompts/get" | "events/poll" | "events/stream" => body["params"]["name"].as_str(),
        "resources/read" => body["params"]["uri"].as_str(),
        _ => None,
    };
    let mut headers = vec![("Mcp-Method", encode(method))];
    headers.extend(name.map(|name| ("Mcp-Name", encode(name))));
    headers
}

/// 編碼標頭值。符合原文條件時照原文，否則 base64 包裝。
pub(super) fn encode(value: &str) -> HeaderValue {
    if needs_encoding(value) {
        let encoded = base64(value.as_bytes());
        HeaderValue::from_str(&format!("=?base64?{encoded}?=")).expect("base64 header value is valid")
    } else {
        HeaderValue::from_str(value).expect("plain header value is valid")
    }
}

/// 判斷是否需要 base64 編碼。
fn needs_encoding(value: &str) -> bool {
    // 含 0x20～0x7E 與 tab 以外的位元組
    if value.bytes().any(|b| !(b == 0x09 || (0x20..=0x7E).contains(&b))) {
        return true;
    }
    // 前後有空白
    if value != value.trim() {
        return true;
    }
    // 匹配 sentinel 形式 =?base64?…?=
    if is_sentinel(value) {
        return true;
    }
    false
}

/// 判斷是否為 `=?base64?…?=` 形式。
fn is_sentinel(value: &str) -> bool {
    value.starts_with("=?base64?") && value.ends_with("?=")
}

/// 標準 base64（含補位），與 agent/src/tool/sandbox/net/proxy/parse.rs::base64 相同。
fn base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_examples() {
        let cases = [
            ("us-west1", "us-west1"),
            ("Hello, 世界", "=?base64?SGVsbG8sIOS4lueVjA==?="),
            (" padded ", "=?base64?IHBhZGRlZCA=?="),
            ("line1\nline2", "=?base64?bGluZTEKbGluZTI=?="),
            ("=?base64?literal?=", "=?base64?PT9iYXNlNjQ/bGl0ZXJhbD89?="),
        ];
        for (input, expected) in cases {
            let encoded = encode(input);
            assert_eq!(encoded.to_str().unwrap(), expected, "input {:?}", input);
        }
    }
}
