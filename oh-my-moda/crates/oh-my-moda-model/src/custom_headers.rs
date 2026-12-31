//! 模型請求的自訂標頭（REQ-303 A 節；SA-332）。
//!
//! 只加在送往模型端點的請求：每個請求送出前呼叫 [`apply`]。
//! 標頭的值可能是憑證，錯誤訊息與記錄只寫第幾個標頭，不寫名稱與值。

use reqwest::RequestBuilder;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use std::sync::OnceLock;

static INSTALLED: OnceLock<Result<HeaderMap, InvalidHeader>> = OnceLock::new();

/// 不能作為 HTTP 標頭的內容；不可重試。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidHeader {
    variable: String,
    /// `name` 或 `value`。
    part: &'static str,
    /// 同名合併後的第幾個（從 1 起算）與總數。
    index: usize,
    total: usize,
    /// 第一個不允許的字元位置（從 1 起算）；名稱是空字串時為 None。
    position: Option<usize>,
}

impl std::fmt::Display for InvalidHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { variable, part, index, total, position } = self;
        write!(f, "invalid {variable}: the {part} of header {index} of {total} ")?;
        match position {
            Some(n) => write!(f, "has a character that is not allowed at position {n}")?,
            None => write!(f, "is empty")?,
        }
        write!(f, "; request not sent, fix the environment variable")
    }
}

impl std::error::Error for InvalidHeader {}

/// 設定本行程的自訂標頭（只有第一次有效）；`variable` 為實際採用的變數名稱。
/// 回傳沒有冒號而忽略的行號。內容無效時，由 [`apply`] 在送出請求前報錯。
pub fn install(variable: &str, text: &str) -> Vec<usize> {
    let (entries, skipped) = split(text);
    let _ = INSTALLED.set(to_map(variable, &entries));
    skipped
}

/// 加上自訂標頭；沒有設定時原樣回傳。
pub fn apply(request: RequestBuilder) -> Result<RequestBuilder, anyhow::Error> {
    match INSTALLED.get() {
        None => Ok(request),
        Some(Err(invalid)) => Err(anyhow::Error::new(invalid.clone())),
        Some(Ok(custom)) => merge(request, custom),
    }
}

/// 同名時以自訂值取代；請求已有 `Authorization` 時保留原本的憑證（FR-303-04）。
fn merge(request: RequestBuilder, custom: &HeaderMap) -> Result<RequestBuilder, anyhow::Error> {
    let (client, request) = request.build_split();
    let mut request = request.map_err(|e| anyhow::anyhow!("failed to build the model request: {}", e.without_url()))?;
    let headers = request.headers_mut();
    let has_own = headers.contains_key(AUTHORIZATION);
    for (name, value) in custom {
        if !(has_own && *name == AUTHORIZATION) {
            headers.insert(name.clone(), value.clone());
        }
    }
    Ok(RequestBuilder::from_parts(client, request))
}

/// 每行以第一個冒號切分；同名以最後一個為準。回傳（小寫名稱, 值）與沒有冒號的行號。
fn split(text: &str) -> (Vec<(String, String)>, Vec<usize>) {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut skipped = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            skipped.push(i + 1);
            continue;
        };
        let (name, value) = (name.trim().to_ascii_lowercase(), value.trim().to_string());
        // 由 HTTP client 控制，不接受自訂值。
        if matches!(name.as_str(), "connection" | "content-length" | "transfer-encoding") {
            continue;
        }
        match entries.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = value,
            None => entries.push((name, value)),
        }
    }
    (entries, skipped)
}

fn to_map(variable: &str, entries: &[(String, String)]) -> Result<HeaderMap, InvalidHeader> {
    let mut map = HeaderMap::new();
    for (i, (name, value)) in entries.iter().enumerate() {
        let invalid = |part: &'static str, position: Option<usize>| InvalidHeader {
            variable: variable.to_string(),
            part,
            index: i + 1,
            total: entries.len(),
            position: position.map(|p| p + 1),
        };
        let header = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| invalid("name", name.chars().position(|c| !is_name_char(c))))?;
        let mut content = HeaderValue::from_str(value)
            .map_err(|_| invalid("value", value.chars().position(|c| !is_value_char(c))))?;
        content.set_sensitive(true);
        map.insert(header, content);
    }
    Ok(map)
}

/// HTTP 標頭名稱可用的字元（RFC 9110 token）。
fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c)
}

fn is_value_char(c: char) -> bool {
    c == char::from(9) || (' '..='~').contains(&c)
}

#[cfg(test)]
mod tests;
