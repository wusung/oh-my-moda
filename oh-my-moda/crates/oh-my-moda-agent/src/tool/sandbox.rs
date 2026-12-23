//! 沙箱執行階段強制（REQ-073 / FR-073-01～08）。
//!
//! 純函式規則比對，於 agent loop 權限閘門（`loop_::permission_gate`）對 Bash 呼叫套用。
//! 軟邊界：以詞法路徑前綴與網域前綴比對；OS 層隔離（bubblewrap/socat）於 ommd 啟動
//! 偵測（`probe_sandbox_availability`），不可用時輸出降級警告並以無沙箱運行，
//! `sandbox.failIfUnavailable=true` 時拒絕所有 shell 命令（AC-073-04、FR-073-08）。
//! 違規時回傳含被拒目標與對應設定鍵的清晰錯誤（FR-073-07、NFR-073-04）。

use std::path::{Path, PathBuf};

use oh_my_moda_config::permission::{normalize_path, path_within};
use oh_my_moda_config::settings::sandbox::{
    SandboxFilesystem, SandboxNetwork, SandboxSettings,
};

/// OS 層沙箱不可用時於啟動輸出的警告（FR-073-08、AC-073-08）。
/// 測試可斷言輸出（此字串）包含 "NO sandbox and NO path isolation"。
pub const SANDBOX_UNAVAILABLE_NOTICE: &str =
    "ommd: warning: sandbox unavailable — ommd has NO sandbox and NO path isolation — \
     未偵測到 bubblewrap (bwrap) 與 socat，shell 命令將在無沙箱隔離下執行";

/// 偵測 OS 層沙箱是否可用：PATH 中須同時存在可執行的 bubblewrap (bwrap) 與 socat。
/// 僅檢查可執行檔存在性，不 spawn 子行程，避免在測試／非互動環境下側攝 stdio 與 stdin。
/// 於 ommd 啟動路徑呼叫一次，結果由呼叫者寫入 `SandboxSettings.os_sandbox_available`。
pub fn probe_sandbox_availability() -> bool {
    executable_in_path("bwrap") && executable_in_path("socat")
}

/// 檢查可執行檔是否存在於 PATH 中（不執行，無子行程副作用）。
fn executable_in_path(name: &str) -> bool {
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let mut p = dir;
            p.push(name);
            if let Ok(meta) = std::fs::metadata(&p) {
                if meta.is_file() && is_executable_file(&p) {
                    return true;
                }
            }
        }
    }
    false
}

/// 路徑指向的檔案是否可執行（Unix 檢查執行位；非 Unix 視為可執行）。
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
#[cfg(not(unix))]
fn is_executable_file(_path: &Path) -> bool {
    true
}

/// 對一次 Bash 呼叫套用沙箱限制。
///
/// `Ok(())` 表示允許；`Err(理由)` 表示拒絕，理由含被拒目標與對應設定鍵，
/// 供權限閘門轉成 `ToolPermission::Deny` 回饋給模型。
pub fn enforce_sandbox(
    command: &str,
    settings: &SandboxSettings,
    cwd: &Path,
    home: Option<&Path>,
) -> Result<(), String> {
    // 沙箱未啟用：行為等同未啟用（FR-073-08）。
    if !settings.enabled {
        return Ok(());
    }
    // FR-073-04：excludedCommands 列入者不進沙箱，完全繞過沙箱限制。
    if is_command_excluded(command, &settings.excluded_commands) {
        return Ok(());
    }
    // FR-073-02：寫入限制（denyWrite 優先；預設 cwd 與系統暫存目錄可寫；allowWrite 擴充）。
    if let Some(reason) = write_denied(command, &settings.filesystem, cwd, home) {
        return Err(reason);
    }
    // FR-073-03：網路限制（僅 sandbox.network.allowedDomains 內的網域放行）。
    if let Some(reason) = network_denied(command, &settings.network) {
        return Err(reason);
    }
    Ok(())
}

/// Bash 呼叫的沙箱拒絕原因（REQ-073）：命中回傳含被拒目標與設定鍵的訊息，否則 None。
///
/// OS 層沙箱不可用時：`failIfUnavailable=true` 回傳含設定鍵的明確錯誤並拒絕
/// 所有 shell 命令（AC-073-04、NFR-073-04）；`false` 則依 FR-073-08 降級，不拒絕
/// 任何命令（啟動路徑已輸出 `SANDBOX_UNAVAILABLE_NOTICE`）。
pub fn bash_deny_reason(
    command: &str,
    settings: &SandboxSettings,
    cwd: &Path,
    home: Option<&Path>,
) -> Option<String> {
    if !settings.enabled {
        return None; // FR-073-08：未啟用時等同沒有 sandbox，failIfUnavailable 也不適用
    }
    if !settings.os_sandbox_available {
        if settings.fail_if_unavailable {
            return Some(format!(
                "sandbox.failIfUnavailable：沙箱初始化失敗（未偵測到 bubblewrap/socat），failIfUnavailable=true 時拒絕執行 shell 命令：{command}（設定鍵 sandbox.failIfUnavailable）"
            ));
        }
        return None; // FR-073-08：降級為無沙箱運行，不攔截任何命令
    }
    enforce_sandbox(command, settings, cwd, home).err()
}

/// 指令是否在 excludedCommands 中（`*` 表示全部；比對首個空白分隔的執行檔）。
pub fn is_command_excluded(command: &str, excluded: &[String]) -> bool {
    if excluded.is_empty() {
        return false;
    }
    let trimmed = command.trim();
    let base = trimmed.split_whitespace().next().unwrap_or(trimmed);
    excluded.iter().any(|e| e == "*" || e == trimmed || e == base)
}

/// 系統暫存目錄（預設可寫入範圍之一）。
fn tmp_dir() -> PathBuf {
    std::env::temp_dir()
}

/// 預設可寫入的根路徑：工作目錄與每使用者暫存目錄。
fn default_write_roots(cwd: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut roots = vec![cwd.to_path_buf(), tmp_dir()];
    if let Some(h) = home {
        roots.push(h.join("tmp"));
    }
    roots
}

/// 將 `$HOME` / `${HOME}` 展開為實際家目錄；無 home 時原樣回傳。
fn expand_home(cand: &str, home: Option<&Path>) -> String {
    let home = match home {
        Some(h) => h.to_string_lossy().to_string(),
        None => return cand.to_string(),
    };
    let s = cand.replace("${HOME}", &home);
    s.replace("$HOME", &home)
}

/// 檢查命令中的寫入目標是否被拒絕。命中回傳拒絕理由；否則 None。
fn write_denied(
    command: &str,
    fs: &SandboxFilesystem,
    cwd: &Path,
    home: Option<&Path>,
) -> Option<String> {
    let deny_prefixes: Vec<PathBuf> = fs
        .deny_write
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| normalize_path(s.trim(), cwd, home))
        .collect();
    let allow_prefixes: Vec<PathBuf> = fs
        .allow_write
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| normalize_path(s.trim(), cwd, home))
        .collect();
    let default_roots = default_write_roots(cwd, home);

    for cand in write_path_candidates(command) {
        let expanded = expand_home(&cand, home);
        let p = normalize_path(&expanded, cwd, home);
        // denyWrite 優先：命中即拒絕（即使在 allowWrite 內）。
        if deny_prefixes.iter().any(|d| path_within(&p, d)) {
            return Some(format!(
                "sandbox.filesystem.denyWrite：寫入目標被拒絕（{cand} → {}），請從 sandbox.filesystem.denyWrite 移除或改寫至允許的目錄",
                p.display()
            ));
        }
        // 預設僅 cwd 與暫存目錄可寫；否則須命中 allowWrite。
        let allowed = default_roots.iter().any(|r| path_within(&p, r))
            || allow_prefixes.iter().any(|a| path_within(&p, a));
        if !allowed {
            return Some(format!(
                "sandbox.filesystem：寫入目標不在允許範圍內（{cand} → {}）。允許寫入工作目錄、暫存目錄，或以 sandbox.filesystem.allowWrite 擴充",
                p.display()
            ));
        }
    }
    None
}

/// 從命令字串中抽出疑似寫入目標的路徑片段（含 `/`、以 `/`/`~`/`$HOME`/`${HOME}` 開頭，
// 旗標以 `-` 開頭者不視為路徑）。
fn write_path_candidates(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut flush = |cur: &mut String, out: &mut Vec<String>| {
        let t = cur.trim().trim_matches(|c| c == '\'' || c == '"').to_string();
        cur.clear();
        if t.is_empty() || t.starts_with('-') {
            return;
        }
        if t.contains('/') || t.starts_with('~') || t.starts_with("$HOME") || t.starts_with("${HOME}") {
            out.push(t);
        }
    };
    for c in command.chars() {
        match c {
            ' ' | '\t' | '\n' | '|' | '&' | ';' | '<' | '>' | '(' | ')' | '{' | '}' | '`'
            | '\'' | '"' => flush(&mut cur, &mut out),
            _ => cur.push(c),
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// 網路限制：僅 allowedDomains 內的網域放行。命中回傳拒絕理由；否則 None。
fn network_denied(command: &str, network: &SandboxNetwork) -> Option<String> {
    if !is_network_command(command) || !command.contains("://") {
        return None; // 非網路命令，不檢查
    }
    for domain in extract_network_domains(command) {
        if !is_domain_allowed(&domain, &network.allowed_domains) {
            return Some(format!(
                "sandbox.network.allowedDomains：網域「{domain}」未列入允許清單，請加入 sandbox.network.allowedDomains"
            ));
        }
    }
    None
}

/// 命令的首個執行檔是否為常見網路工具。
fn is_network_command(command: &str) -> bool {
    matches!(
        command.trim().split_whitespace().next(),
        Some("curl" | "wget" | "fetch" | "http" | "https")
    )
}

/// 從命令字串中抽出 `://` 之後的網域主機（去掉使用者資訊與連接埠）。
fn extract_network_domains(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut search_from = 0;
    while let Some(pos) = command[search_from..].find("://") {
        let start = search_from + pos;
        let after = &command[start + 3..];
        let end = after
            .find(|c: char| c.is_whitespace() || c == '/' || c == '?' || c == '#' || c == '"' || c == '\'')
            .unwrap_or(after.len());
        let host_port = &after[..end];
        let host = host_port
            .rsplit('@')
            .next()
            .unwrap_or(host_port)
            .split(':')
            .next()
            .unwrap_or(host_port);
        if !host.is_empty() {
            out.push(host.to_string());
        }
        search_from = start + 3;
    }
    out
}

/// 網域是否在 allowedDomains 放行清單中（支援 `*.example.com` 子網域比對）。
pub fn is_domain_allowed(domain: &str, allowed: &[String]) -> bool {
    if allowed.is_empty() {
        return false;
    }
    for a in allowed {
        let a = a.trim();
        if a.is_empty() {
            continue;
        }
        if a == domain {
            return true;
        }
        // 通配符：*.example.com 符合 sub.example.com，但不符合 example.com 本身。
        if let Some(suffix) = a.strip_prefix("*.") {
            if !suffix.is_empty()
                && domain.len() > suffix.len() + 1
                && domain.ends_with(suffix)
                && domain.as_bytes()[domain.len() - suffix.len() - 1] == b'.'
            {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests;
