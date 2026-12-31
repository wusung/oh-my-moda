//! `anthropic-beta` 請求標頭（REQ-022；SA-022）。只用於 Anthropic Messages 協定。

use reqwest::RequestBuilder;
use std::sync::OnceLock;

static INSTALLED: OnceLock<String> = OnceLock::new();

/// 依序加入各來源的值：以逗號或空白切分、去掉重複。回傳（可用的名稱, 不合法的名稱）。
pub fn parse<'a>(sources: impl IntoIterator<Item = &'a str>) -> (Vec<String>, Vec<String>) {
    let (mut names, mut invalid) = (Vec::new(), Vec::new());
    for name in sources.into_iter().flat_map(|text| {
        text.split(|c: char| c == ',' || c.is_whitespace())
    }) {
        if name.is_empty() {
            continue;
        }
        let valid = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
        let list = if valid { &mut names } else { &mut invalid };
        if !list.iter().any(|known| known == name) {
            list.push(name.to_string());
        }
    }
    (names, invalid)
}

/// 設定本行程的 beta 清單（只有第一次有效）；空清單不送標頭。`names` 須來自 [`parse`]。
pub fn install(names: &[String]) {
    if !names.is_empty() {
        let _ = INSTALLED.set(names.join(","));
    }
}

/// 加上標頭；沒有設定時原樣回傳。在 `custom_headers::apply` 之前呼叫，自訂標頭才能取代它。
pub(crate) fn apply(request: RequestBuilder) -> RequestBuilder {
    match INSTALLED.get() {
        Some(value) => request.header("anthropic-beta", value.as_str()),
        None => request,
    }
}

#[cfg(test)]
mod tests;
