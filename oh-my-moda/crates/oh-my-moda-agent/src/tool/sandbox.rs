//! 沙箱（REQ-073）：Bash 命令的檔案存取由作業系統限制。
//!
//! - [`availability`]：實際執行一次 `bwrap`，整個行程共用結果。
//! - [`bwrap`]：把命令包成 `bwrap … bash -c`（FR-320-07，與沙箱外同一個 bash），並在結束後收尾；[`mounts`] 決定各路徑可寫、唯讀或隱藏，
//!   [`mount_check`] 在命令執行前核對掛載結果，[`session`] 記住會話中已固定的路徑，[`registry`] 登記命令能換掉的符號連結。
//! - [`shell_command`] 是 `BashTool` 啟動命令的唯一入口。沙箱設定由 agent loop 以 [`scope`] 帶入，
//!   主會話、子代理與遠端控制都經過同一處；不經 loop 的呼叫（使用者輸入的 `/run`）沒有沙箱。
//! - 網路在 SA-336 完成前只檢查命令文字（[`bash_deny_reason`]），可以繞過。

use std::future::Future;
use std::sync::{Arc, Mutex, Once};

use oh_my_moda_config::settings::sandbox::{is_command_excluded, SandboxNetwork, SandboxSettings};
use oh_my_moda_config::settings::{PermissionMode, Settings};
use std::path::PathBuf;

pub mod availability;
pub mod credentials;
#[cfg(target_os = "linux")]
mod bwrap;
#[cfg(target_os = "linux")]
mod mount_check;
#[cfg(target_os = "linux")]
mod mounts;
#[cfg(target_os = "linux")]
mod net;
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
    /// 執行該工具的 loop 當下的權限模式（SA-336 裁決 8）。
    static MODE: PermissionMode;
}

/// 在 `settings` 的沙箱設定與權限模式 `mode` 下執行工具。
pub(crate) async fn scope<F: Future>(settings: Arc<Settings>, mode: PermissionMode, run: F) -> F::Output {
    SETTINGS.scope(settings, MODE.scope(mode, run)).await
}

/// `main` 最前面呼叫：沙箱網路啟動程式（bwrap 內以標記參數執行 ommd）時不返回，以啟動程式的結果結束。
pub fn net_launcher_entry() {
    #[cfg(target_os = "linux")]
    net::launcher::enter();
}

/// 載入設定後呼叫：可寫與受限的路徑在這時解析並固定，之後命令換掉符號連結也不會改變。
pub fn fix_paths(settings: &SandboxSettings) {
    // 附加目錄不論沙箱是否啟用都要固定（D-227）。
    if let Ok(cwd) = std::env::current_dir() {
        oh_my_moda_config::block::additional_directories(&cwd);
    }
    if settings.enabled {
        bwrap::fix_paths(settings);
    }
}

/// ommd 啟動、載入設定之前呼叫：先前的 ommd 異常結束時，還原沙箱命令換掉的符號連結（D-226）。
pub fn recover_links() {
    #[cfg(target_os = "linux")]
    registry::recover_at_startup();
}

/// 專案設定檔候選（相對於啟動目錄）。與 `oh_my_moda_config::settings` 的 project 層相符。
const STARTUP_SETTINGS: [&str; 7] = [
    "ommd.json", "ommd.yaml", "ommd.yml",
    ".claude/settings.json", ".claude/settings.yaml", ".claude/settings.yml",
    ".claude/settings.local.json",
];

/// ommd 啟動、載入任何設定之前呼叫：把目前存在的專案設定檔符號連結登記進
/// 沙箱登記，鎖定各自的目標。之後 `link_registry::stable` 讀取設定檔時，會以
/// 登記的目標為準，不會跟隨被另一個行程同時換掉的符號連結（D-226 殘餘競態）。
///
/// 已有登記的路徑保留最早的目標，不重複登記。回傳登記 id。登記在行程結束時
/// 以 `atexit` 自動釋放（`std::process::exit` 亦會觸發，不依賴 `Drop`）。
pub fn register_startup_settings() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let dir = match registry::dir() {
            Ok(d) => d,
            Err(_) => return None,
        };
        let mut registry = match registry::Registry::open(&dir) {
            Ok(r) => r,
            Err(_) => return None,
        };
        let owner = match owner::this_process() {
            Some(o) => o,
            None => return None,
        };
        let here = match std::env::current_dir() {
            Ok(h) => h,
            Err(_) => return None,
        };
        let mut links: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
        for name in STARTUP_SETTINGS {
            let path = here.join(name);
            // 每個行程都獨立登記：register 是冪等的（把本行程 id 加入 runs），
            // 不會覆蓋其他行程的目標。行程結束後各自的 id 被移除，最後一個
            // 行程結束前連結不會從登記中消失。
            if let Ok(target) = std::fs::read_link(&path) {
                links.push((path, Some(target)));
            }
        }
        if !links.is_empty() {
            let id = format!("startup-{}", owner.pid);
            if registry.register(&id, &links).is_ok() {
                register_atexit(id.clone());
                return Some(id);
            }
        }
    }
    None
}

/// 釋放 [`register_startup_settings`] 建立的登記：僅移除行程記錄，不還原連結。
/// 啟動時登記的設定檔連結在行程結束時已指向正確的目標，無需還原。
pub fn release_startup_settings(id: &str) {
    #[cfg(target_os = "linux")]
    {
        let Ok(dir) = registry::dir() else { return };
        let Ok(mut registry) = registry::Registry::open(&dir) else { return };
        let _ = registry.forget_run(id);
    }
}

/// `atexit` 處理常：釋放啟動時登記的連結。`std::process::exit` 會略過 `Drop`，
/// 所以用 `atexit` 確保登記總是清乾淨（參見 `active_registry.rs`）。
static STARTUP_ID: Mutex<Option<String>> = Mutex::new(None);
static STARTUP_AT_EXIT: Once = Once::new();

extern "C" fn cleanup_startup_settings() {
    if let Some(id) = STARTUP_ID.lock().unwrap_or_else(|e| e.into_inner()).take() {
        release_startup_settings(&id);
    }
}

/// 登記 `atexit` 處理常，確保 `id` 在行程結束時（包括 `std::process::exit`）被釋放。
fn register_atexit(id: String) {
    let mut guard = STARTUP_ID.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(id);
        drop(guard);
        STARTUP_AT_EXIT.call_once(|| unsafe {
            libc::atexit(cleanup_startup_settings);
        });
    } else {
        drop(guard);
    }
}

/// 執行 `command` 的行程；進沙箱時另回傳 [`SandboxRun`]，命令結束後以它收尾。
///
/// 沙箱建立失敗一律回錯誤，不會改以無沙箱執行。
pub fn shell_command(command: &str) -> anyhow::Result<(std::process::Command, Option<SandboxRun>)> {
    if let (Ok(settings), Ok(mode)) = (SETTINGS.try_with(Arc::clone), MODE.try_with(|m| *m)) {
        let sandbox = &settings.sandbox;
        if sandbox.enabled {
            let availability = availability::get();
            if let Some(reason) = refusal(sandbox, availability) {
                anyhow::bail!(reason);
            }
            if let Some(bwrap) = availability.bwrap().filter(|_| !is_command_excluded(command, &sandbox.excluded_commands)) {
                let (cmd, run) = bwrap::prepare(bwrap, command, sandbox, mode)?;
                return Ok((cmd, Some(run)));
            }
        }
    }
    // SA-191 第 3 段：有記憶體上限時以 systemd-run 包一層；未設定時與 `shell::current().command(command)` 相同。
    let shell = oh_my_moda_config::shell::current();
    let mut cmd = crate::tool::bash::memory_limit::launcher(shell.path());
    shell.add_command_args(&mut cmd, command);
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
