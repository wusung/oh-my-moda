//! 請求標頭：變數展開（FR-305-06、07）、檢查，以及要遮蔽的值。
use super::proxy::basic_auth;
use super::text::{Secrets, strip_controls};
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, USER_AGENT};
use oh_my_moda_config::env::{supplier::is_supplier_key, SENSITIVE_ENV_VARS};
use oh_my_moda_config::settings::{HttpHookFields, HttpHookLimits};
use std::collections::BTreeSet;
use std::sync::Mutex;
use url::Url;

/// 由連線本身決定的標頭，設定檔不得覆寫（小寫）。
const RESERVED: &[&str] = &[
    "accept-encoding",
    "connection",
    "content-length",
    "expect",
    "host",
    "keep-alive",
    "proxy-authorization",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// 組出設定檔指定的標頭與預設標頭；錯誤訊息只含標頭名稱。
pub(super) fn build(
    url: &Url,
    fields: &HttpHookFields,
    limits: &HttpHookLimits,
    vars: fn(&str) -> Option<String>,
) -> Result<(HeaderMap, Secrets), String> {
    let mut map = HeaderMap::new();
    let mut secrets = Secrets::default();
    secrets.add_url(url);
    map.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    map.insert(USER_AGENT, user_agent());
    if let Some(auth) = basic_auth(url) {
        secrets.add(auth.to_str().unwrap_or_default().trim_start_matches("Basic "));
        map.insert(AUTHORIZATION, auth);
    }
    for (name, template) in &fields.headers {
        let shown = strip_controls(name);
        let header = HeaderName::from_bytes(name.as_bytes()).map_err(|_| format!("invalid header name {shown:?}"))?;
        if RESERVED.contains(&header.as_str()) {
            warn_once(format!("HTTP hook header {shown:?} is set by ommd and cannot be overridden; ignored"));
            continue;
        }
        let value = expand(template, |var| {
            let value = lookup(var, fields, limits, vars);
            secrets.add(&value);
            value
        });
        let value: String = value.chars().filter(|c| !matches!(c, '\r' | '\n' | '\0')).collect();
        secrets.add(&value);
        if let Some((_scheme, credential)) = value.split_once(' ') {
            secrets.add(credential);
        }
        let mut value = HeaderValue::from_bytes(value.as_bytes()).map_err(|_| format!("invalid value for header {shown:?}"))?;
        value.set_sensitive(true);
        map.insert(header, value);
    }
    Ok((map, secrets))
}

/// 一個變數的值；不允許展開或未設定時為空字串。
fn lookup(var: &str, fields: &HttpHookFields, limits: &HttpHookLimits, vars: fn(&str) -> Option<String>) -> String {
    let listed = |list: &[String]| list.iter().any(|v| v == var);
    if !listed(&fields.allowed_env_vars) || !limits.env_vars.as_deref().is_none_or(listed) {
        return String::new();
    }
    // Windows 的變數名稱不分大小寫，換個寫法仍會讀到同一個憑證。
    if SENSITIVE_ENV_VARS.iter().any(|s| s.eq_ignore_ascii_case(var)) || is_supplier_key(var) {
        warn_once(format!("{var} is never sent by HTTP hooks; it is replaced with an empty string"));
        return String::new();
    }
    let value = vars(var).unwrap_or_default();
    value.chars().filter(|c| !matches!(c, '\r' | '\n' | '\0')).collect()
}

/// 把 `$NAME` 與 `${NAME}` 換成 `value(NAME)`；其他 `$` 原樣保留。
fn expand(template: &str, mut value: impl FnMut(&str) -> String) -> String {
    let (mut out, mut rest) = (String::new(), template);
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let braced = after.strip_prefix('{');
        let body = braced.unwrap_or(after);
        let len = name_len(body);
        let end = if braced.is_some() { len + 2 } else { len };
        if len == 0 || (braced.is_some() && !body[len..].starts_with('}')) {
            out.push('$');
            rest = after;
        } else {
            out.push_str(&value(&body[..len]));
            rest = &after[end..];
        }
    }
    out + rest
}

/// 開頭屬於變數名稱（`[A-Za-z_][A-Za-z0-9_]*`）的長度。
fn name_len(text: &str) -> usize {
    if text.starts_with(|c: char| c.is_ascii_digit()) {
        return 0;
    }
    text.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(text.len())
}

/// `ommd/<版本>`；版本來源同 CLI 的 `ommd_version()`。
pub(super) fn user_agent() -> HeaderValue {
    let version = option_env!("OMMD_VERSION").filter(|v| !v.is_empty()).unwrap_or(env!("CARGO_PKG_VERSION"));
    HeaderValue::from_str(&format!("ommd/{version}")).unwrap_or(HeaderValue::from_static("ommd"))
}

/// 每個行程中相同的警告只印一次；hook 每次工具呼叫都會執行。
pub(crate) fn warn_once(message: String) {
    static SHOWN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if !shown.contains(&message) {
        let msg = message.clone();
        shown.insert(message);
        drop(shown);
        oh_my_moda_config::terminal_output::print(|| eprintln!("warning: {msg}"));
    }
}

#[cfg(test)]
mod tests;
