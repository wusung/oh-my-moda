//! REQ-409（SA-430）：`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` 子行程環境清理。
//!
//! 設為 `1` 或 `true` 時，第三方子行程（Bash、hook、stdio MCP、headersHelper、statusline
//! 的 git）繼承的環境變數，會依 Claude Code 行為表清理：
//! - 金鑰類名稱（`ANTHROPIC_API_KEY`、`*_TOKEN`、`*_KEY`、`PASSWORD` 等，不分大小寫）與
//!   特定名稱（`AWS_ACCESS_KEY_ID`、`SSH_AUTH_SOCK`、`KUBECONFIG`…）移除；
//!   `OMMD_*` 別名與其對應名稱同樣處理（FR-409-02）；
//! - 值含憑證（網址的 `user:pw@`／`:pw@`、查詢字串 `token=`、PEM 私鑰、JWT）移除；
//! - `PIP_INDEX_URL`／`NPM_CONFIG_REGISTRY` 保留網址、去掉帳密；
//! - `GITHUB_TOKEN`、`GH_TOKEN`、`HTTP(S)_PROXY`、`GIT_CONFIG_*` 保留。
//! 清理只作用於子行程環境，不改 ommd 本行程（FR-409-03）；本行程仍以原始環境呼叫模型。
//! 設定檔 `env` 的值寫入本行程環境後才由子行程繼承，故同樣會從子行程環境中移除。
//! 必須在設定檔明確給的環境變數（`.envs` 等）套用到 `cmd` **之前**呼叫。

use std::process::Command;

/// 開關環境變數名稱。
pub const VAR: &str = "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB";

/// 是否啟用：值為 `1` 或 `true`。
pub fn enabled() -> bool {
    matches!(std::env::var(VAR).as_deref(), Ok("1") | Ok("true"))
}

/// 子行程環境變數的處理動作。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    /// 從子行程環境移除。
    Remove,
    /// 改寫後設入子行程環境（套件來源網址去帳密）。
    Set(String),
    /// 保留。
    Keep,
}

/// 對 `cmd` 將繼承的本行程環境變數套用 REQ-409 清理。
pub fn apply(cmd: &mut Command) {
    if !enabled() {
        return;
    }
    // `std::env::vars()` 自行快照；此處只讀本行程環境，不改本行程（FR-409-03）。
    for (name, value) in std::env::vars() {
        match classify(&name, &value) {
            Action::Remove => {
                cmd.env_remove(&name);
            }
            Action::Set(rewritten) => {
                cmd.env(&name, rewritten);
            }
            Action::Keep => {}
        }
    }
}

/// 依名稱與值分類。純函式，供單元測試直接呼叫。
fn classify(name: &str, value: &str) -> Action {
    let upper = name.to_ascii_uppercase();

    // 明確保留：即使名字像憑證，也不動（CC 行為表）。
    match upper.as_str() {
        "GITHUB_TOKEN" | "GH_TOKEN" | "HTTP_PROXY" | "HTTPS_PROXY" => return Action::Keep,
        _ if upper.starts_with("GIT_CONFIG_") => return Action::Keep,
        _ => {}
    }

    // 明確移除的名稱（不分大小寫）。
    match upper.as_str() {
        "ANTHROPIC_API_KEY" | "ANTHROPIC_CUSTOM_HEADERS" | "OMMD_API_KEY" | "OMMD_CUSTOM_HEADERS"
        | "AWS_ACCESS_KEY_ID" | "AWS_SESSION_TOKEN" | "GOOGLE_APPLICATION_CREDENTIALS"
        | "SSH_AUTH_SOCK" | "KUBECONFIG" | "CLAUDE_CONFIG_DIR" => return Action::Remove,
        _ => {}
    }

    // OMMD_* 別名：去掉 `OMMD_` 前綴後與上述名稱／樣式同樣處理（FR-409-02）。
    if let Some(base) = upper.strip_prefix("OMMD_") {
        if known_sensitive(base) || name_pattern(base) {
            return Action::Remove;
        }
    }

    if known_sensitive(&upper) || name_pattern(&upper) {
        return Action::Remove;
    }

    // 套件來源網址：保留網址，去掉帳密。
    if (upper == "PIP_INDEX_URL" || upper == "NPM_CONFIG_REGISTRY") {
        if let Some(rewritten) = strip_url_userinfo(value) {
            return Action::Set(rewritten);
        }
    }

    // 值含憑證：整個變數移除。
    if value_is_credential(value) {
        return Action::Remove;
    }

    Action::Keep
}

/// 明確列出的敏感名稱（不分大小寫、不帶 `OMMD_` 前綴）。
fn known_sensitive(upper: &str) -> bool {
    matches!(
        upper,
        "ANTHROPIC_API_KEY"
            | "ANTHROPIC_CUSTOM_HEADERS"
            | "OMMD_API_KEY"
            | "OMMD_CUSTOM_HEADERS"
            | "AWS_ACCESS_KEY_ID"
            | "AWS_SESSION_TOKEN"
            | "GOOGLE_APPLICATION_CREDENTIALS"
            | "SSH_AUTH_SOCK"
            | "KUBECONFIG"
            | "CLAUDE_CONFIG_DIR"
    )
}

/// 名稱樣式：`*_TOKEN`、`*_KEY`、`PASSWORD` 等（不分大小寫，見 REQ-409 表格）。
fn name_pattern(upper: &str) -> bool {
    upper == "TOKEN"
        || upper.ends_with("_TOKEN")
        || upper.starts_with("TOKEN_")
        || upper.ends_with("_KEY")
        || upper.starts_with("KEY_")
        || upper.contains("APIKEY")
        || upper.ends_with("_SECRET")
        || upper.starts_with("SECRET_")
        || upper == "PASSWORD"
        || upper.contains("_PASS") // `_PASS`、`_PASSWD`、`_PASSWORD`（含 `DB_PASSWORD`）
        || upper.ends_with("_PWD")
        || upper.ends_with("_PASSPHRASE")
        || upper.ends_with("_PRIVATE_KEY")
        || upper.ends_with("_CREDENTIAL")
        || upper.ends_with("_CREDENTIALS")
        || upper.ends_with("_AUTH")
        || upper.ends_with("_COOKIE")
        || upper.ends_with("_PAT")
        || upper.ends_with("_DSN")
}

/// `https://user:pass@host/path` → `https://host/path`；無帳密或非網址 → `None`。
/// `https://u@host` 不含密碼，視為不辨識的值，保留。
fn strip_url_userinfo(value: &str) -> Option<String> {
    let (scheme, rest) = value.split_once("://")?;
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let (authority, path) = rest.split_at(authority_end);
    let at = authority.rfind('@')?;
    let userinfo = &authority[..at];
    let host = &authority[at + 1..];
    if !userinfo.contains(':') {
        return None;
    }
    Some(format!("{scheme}://{host}{path}"))
}

/// 值本身含憑證：網址內嵌 `user:pw@`／`:pw@`、查詢字串 `token=`、PEM 私鑰、JWT。
fn value_is_credential(value: &str) -> bool {
    // PEM 私鑰。
    if value.contains("-----BEGIN") && value.contains("PRIVATE KEY-----") {
        return true;
    }
    // JWT：三段 base64url。
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() == 3
        && parts.iter().all(|p| !p.is_empty() && p.as_bytes().iter().all(is_base64url))
    {
        return true;
    }
    // 網址內嵌 `user:pw@`。
    if let Some((_, rest)) = value.split_once("://") {
        if let Some(at) = rest.rfind('@') {
            if rest[..at].contains(':') {
                return true;
            }
        }
    }
    // 查詢字串的 `token=`。
    value.contains("token=")
}

fn is_base64url(b: &u8) -> bool {
    matches!(
        b,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'
    )
}

#[cfg(test)]
mod tests;
