//! 沙箱（REQ-073）：Bash 命令的檔案存取由作業系統限制。
//!
//! - [`availability`]：實際執行一次 `bwrap`，整個行程共用結果。
//! - [`bwrap`]：把命令包成 `bwrap … sh -c`，並在結束後收尾；[`mounts`] 決定各路徑可寫、唯讀或隱藏，
//!   [`mount_check`] 在命令執行前核對掛載結果，[`session`] 記住會話中已固定的路徑，[`registry`] 登記命令能換掉的符號連結。
//! - [`shell_command`] 是 `BashTool` 啟動命令的唯一入口。沙箱設定由 agent loop 以 [`scope`] 帶入，
//!   主會話、子代理與遠端控制都經過同一處；不經 loop 的呼叫（使用者輸入的 `/run`）沒有沙箱。
//! - 網路在 SA-336 完成前只檢查命令文字（[`bash_deny_reason`]），可以繞過。

use std::future::Future;
use std::sync::Arc;

use oh_my_moda_config::settings::sandbox::{is_command_excluded, SandboxNetwork, SandboxSettings};
use oh_my_moda_config::settings::Settings;

pub mod availability;
#[cfg(target_os = "linux")]
mod bwrap;
#[cfg(target_os = "linux")]
mod mount_check;
#[cfg(target_os = "linux")]
mod mounts;
#[cfg(target_os = "linux")]
mod owner;
#[cfg(target_os = "linux")]
mod placeholder;
#[cfg(target_os = "linux")]
mod policy;
#[cfg(target_os = "linux")]
mod registry;
#[cfg(target_os = "linux")]
mod restore;
#[cfg(target_os = "linux")]
mod session;
#[cfg(not(target_os = "linux"))]
#[path = "sandbox/unsupported.rs"]
mod bwrap;

use availability::Availability;
pub use bwrap::SandboxRun;

tokio::task_local! {
    static SETTINGS: Arc<Settings>;
}

/// 在 `settings` 的沙箱設定下執行工具。
pub(crate) async fn scope<F: Future>(settings: Arc<Settings>, run: F) -> F::Output {
    SETTINGS.scope(settings, run).await
}

/// 載入設定後呼叫：可寫與受限的路徑在這時解析並固定，之後命令換掉符號連結也不會改變。
pub fn fix_paths(settings: &SandboxSettings) {
    // 附加目錄不論沙箱是否啟用都要固定（D-227）。
    if let Ok(cwd) = std::env::current_dir() {
        oh_my_moda_config::block::additional_directories(&cwd);
    }
    if settings.enabled {
        bwrap::fix_paths(&settings.filesystem);
    }
}

/// ommd 啟動、載入設定之前呼叫：先前的 ommd 異常結束時，還原沙箱命令換掉的符號連結（D-226）。
pub fn recover_links() {
    #[cfg(target_os = "linux")]
    registry::recover_at_startup();
}

/// 執行 `command` 的行程；進沙箱時另回傳 [`SandboxRun`]，命令結束後以它收尾。
///
/// 沙箱建立失敗一律回錯誤，不會改以無沙箱執行。
pub fn shell_command(command: &str) -> anyhow::Result<(std::process::Command, Option<SandboxRun>)> {
    if let Ok(settings) = SETTINGS.try_with(Arc::clone) {
        let sandbox = &settings.sandbox;
        if sandbox.enabled {
            let availability = availability::get();
            if let Some(reason) = refusal(sandbox, availability) {
                anyhow::bail!(reason);
            }
            if let Some(bwrap) = availability.bwrap().filter(|_| !is_command_excluded(command, &sandbox.excluded_commands)) {
                let (cmd, run) = bwrap::prepare(bwrap, command, &sandbox.filesystem)?;
                return Ok((cmd, Some(run)));
            }
        }
    }
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c").arg(command);
    Ok((cmd, None))
}

/// `failIfUnavailable: true` 而沙箱不完整時，拒絕所有 Bash 命令（FR-073-05、FR-073-11）。
fn refusal(settings: &SandboxSettings, availability: &Availability) -> Option<String> {
    let problem = availability.problem().filter(|_| settings.enabled && settings.fail_if_unavailable)?;
    Some(format!("sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：{problem}"))
}

/// 執行前就能判定的拒絕原因；檔案存取不在此判斷，由作業系統限制。
pub fn bash_deny_reason(command: &str, settings: &SandboxSettings) -> Option<String> {
    if !settings.enabled {
        return None;
    }
    deny_reason(command, settings, availability::get())
}

fn deny_reason(command: &str, settings: &SandboxSettings, availability: &Availability) -> Option<String> {
    if let Some(reason) = refusal(settings, availability) {
        return Some(reason);
    }
    // FR-073-08：不可用時等同沒有沙箱，啟動時已警告。
    if availability.bwrap().is_none() || is_command_excluded(command, &settings.excluded_commands) {
        return None;
    }
    network_denied(command, &settings.network)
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
