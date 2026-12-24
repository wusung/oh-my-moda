//! SA-134 / REQ-125：`plugin install <git 位址>` 的位址解析（純函式，不發任何網路請求，NFR-125-01）。
//!
//! 支援三種形式（FR-125-01）：
//! - SSH：`git@<host>:<owner>/<repo>[.git]`
//! - HTTPS：`https://<host>/<owner>/<repo>[.git]`
//! - 簡寫：`owner/repo`（固定 github.com，對齊 Claude Code）
//!
//! 既有來源不受影響：已存在的本機路徑、`.zip` 結尾或非 `<owner>/<repo>` 形狀的 http(s) URL
//! （REQ-045 zip 下載）、不含 `/` 的外掛名稱（marketplace 註冊）回傳 `Ok(None)`。

use oh_my_moda_config::printable::printable;

/// 簡寫 `owner/repo` 的預設 host（Claude Code 的 GitHub 簡寫）。
const SHORTHAND_HOST: &str = "github.com";

/// 錯誤訊息附的三種格式範例（NFR-125-01）。
pub(crate) const FORMAT_EXAMPLES: &str =
    "git@github.com:owner/repo.git、https://github.com/owner/repo.git、owner/repo";

/// 解析後的 git 來源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GitSource {
    /// 使用者輸入的位址；記錄為註冊來源並於安裝前顯示。
    pub address: String,
    /// 交給 `git clone` 的 URL。
    pub clone_url: String,
    pub host: String,
    pub owner: String,
    /// 去掉 `.git` 的儲存庫名稱，亦為外掛名稱。
    pub repo: String,
}

/// 判斷 `spec` 是否為 git 位址。`path_exists` 為 `spec` 是否為既有本機路徑（本機路徑優先）。
/// 形狀像 git 位址但無法解析時回 `Err`（訊息附格式範例），不猜測改裝成其他來源。
pub(crate) fn classify(spec: &str, path_exists: bool) -> Result<Option<GitSource>, String> {
    if path_exists {
        return Ok(None);
    }
    if let Some(rest) = spec.strip_prefix("git@") {
        return parse_ssh(spec, rest).map(Some);
    }
    if let Some(rest) = spec.strip_prefix("https://") {
        return parse_https(spec, rest);
    }
    if spec.starts_with("http://") {
        return Ok(None);
    }
    if spec.contains("://") {
        return Err(format_error(spec, "不支援的協定"));
    }
    if spec.contains('/') {
        return parse_shorthand(spec).map(Some);
    }
    Ok(None)
}

fn parse_ssh(spec: &str, rest: &str) -> Result<GitSource, String> {
    let (host, path) = rest
        .split_once(':')
        .ok_or_else(|| format_error(spec, "SSH 位址缺少 ':'"))?;
    if !is_host(host) {
        return Err(format_error(spec, "host 不合法"));
    }
    let (owner, repo) = split_owner_repo(path).ok_or_else(|| format_error(spec, "路徑須為 <owner>/<repo>"))?;
    Ok(GitSource { address: spec.to_string(), clone_url: spec.to_string(), host: host.to_string(), owner, repo })
}

fn parse_https(spec: &str, rest: &str) -> Result<Option<GitSource>, String> {
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    if authority.contains('@') {
        // 不回顯原字串：可能含 token（NFR-125-04）。
        return Err(format!(
            "Error: git 位址不得內含帳號或 token，請改用 SSH 或 git credential helper。支援格式：{FORMAT_EXAMPLES}"
        ));
    }
    let path = path.trim_end_matches('/');
    if path.to_ascii_lowercase().ends_with(".zip") {
        return Ok(None);
    }
    let Some((owner, repo)) = split_owner_repo(path) else {
        if path.ends_with(".git") {
            return Err(format_error(spec, "路徑須為 <owner>/<repo>[.git]"));
        }
        // 非 <owner>/<repo> 形狀：沿用既有 URL（zip）安裝。
        return Ok(None);
    };
    let (host, port) = authority.split_once(':').unwrap_or((authority, ""));
    if !is_host(host) || !port.chars().all(|c| c.is_ascii_digit()) {
        return Err(format_error(spec, "host 不合法"));
    }
    Ok(Some(GitSource {
        address: spec.to_string(),
        clone_url: format!("https://{authority}/{owner}/{repo}.git"),
        host: host.to_string(),
        owner,
        repo,
    }))
}

fn parse_shorthand(spec: &str) -> Result<GitSource, String> {
    let (owner, repo) = split_owner_repo(spec).ok_or_else(|| format_error(spec, "簡寫須為 owner/repo"))?;
    Ok(GitSource {
        address: spec.to_string(),
        clone_url: format!("https://{SHORTHAND_HOST}/{owner}/{repo}.git"),
        host: SHORTHAND_HOST.to_string(),
        owner,
        repo,
    })
}

/// `<owner>/<repo>[.git]` → (owner, repo)；剛好兩段且字元合法才接受。
fn split_owner_repo(path: &str) -> Option<(String, String)> {
    let (owner, repo) = path.split_once('/')?;
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    (is_segment(owner) && is_segment(repo)).then(|| (owner.to_string(), repo.to_string()))
}

fn is_segment(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && !s.starts_with('-')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn is_host(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
}

fn format_error(spec: &str, reason: &str) -> String {
    format!("Error: 無法解析 git 位址 '{}'：{reason}。支援格式：{FORMAT_EXAMPLES}", printable(spec))
}

#[cfg(test)]
mod tests;
