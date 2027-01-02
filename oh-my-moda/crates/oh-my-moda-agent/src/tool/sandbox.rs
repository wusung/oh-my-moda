//! 沙箱（REQ-073）：Bash 命令的檔案存取由作業系統限制。
//!
//! - [`availability`]：實際執行一次 `bwrap`，整個行程共用結果。
//! - [`bwrap`]：把命令包成 `bwrap … bash -c`（FR-320-07，與沙箱外同一個 bash），並在結束後收尾；[`mounts`] 決定各路徑可寫、唯讀或隱藏，
//!   [`mount_check`] 在命令執行前核對掛載結果，[`session`] 記住會話中已固定的路徑，[`registry`] 登記命令能換掉的符號連結。
//! - [`shell_command`] 是 `BashTool` 啟動命令的唯一入口。沙箱設定由 agent loop 以 [`scope`] 帶入，
//!   主會話、子代理與遠端控制都經過同一處；不經 loop 的呼叫（使用者輸入的 `/run`）沒有沙箱。
//! - 網路（SA-336）：bwrap 以 `--unshare-net` 隔離，命令只能經 [`net`] 的 proxy 對外連線。

use std::future::Future;
use std::sync::{Arc, Mutex, Once};

use oh_my_moda_config::env::scrub;
use oh_my_moda_config::settings::sandbox::{is_command_excluded, SandboxSettings};
use oh_my_moda_config::settings::{PermissionMode, Settings};
use std::path::PathBuf;

pub mod availability;
pub mod credentials;
#[cfg(target_os = "linux")]
mod bwrap;
pub(crate) mod consent;
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) mod judge;
#[cfg(target_os = "linux")]
mod mount_check;
#[cfg(target_os = "linux")]
mod git_note;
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

pub(crate) mod unsandboxed;

use availability::Availability;
use consent::Consent;
pub use bwrap::SandboxRun;

tokio::task_local! {
    static SETTINGS: Arc<Settings>;
    /// 執行該工具的 loop 當下的權限模式（SA-336 裁決 8）。
    static MODE: PermissionMode;
    /// 未列入的主機交給分類器判斷所需的資料；只有 auto 模式的 Bash 才有（SA-336 D）。
    static JUDGE: Option<Arc<judge::Context>>;
    /// 使用者對沙箱網路的同意（SA-336 批次 2b）。
    static CONSENT: Consent;
}

/// 在 `settings` 的沙箱設定與權限模式 `mode` 下執行工具。`judge` 為 `None` 時，未列入的主機不詢問分類器。
/// `consent` 為使用者已同意的主機，以及能否在回合結束後詢問。
pub(crate) async fn scope<F: Future>(settings: Arc<Settings>, mode: PermissionMode, judge: Option<Arc<judge::Context>>, consent: Consent, run: F) -> F::Output {
    SETTINGS.scope(settings, MODE.scope(mode, JUDGE.scope(judge, CONSENT.scope(consent, run)))).await
}

/// 執行 `prepare`，其中建立的命令不能詢問使用者：背景命令直接拒絕未列入的主機。
pub(crate) fn without_asking<T>(prepare: impl FnOnce() -> T) -> T {
    let granted = CONSENT.try_with(|consent| consent.granted.clone()).unwrap_or_default();
    CONSENT.sync_scope(Consent { granted, ticket: None }, prepare)
}

/// 上游 proxy 設定的顯示文字：帳密隱藏；無法解析時不印原值（SA-336 審查 1）。
pub fn describe_proxy(raw: &str) -> String {
    #[cfg(target_os = "linux")]
    {
        match net::proxy::Upstream::parse(raw) {
            Ok(up) => {
                let auth = if up.has_auth() { "<帳密已隱藏>@" } else { "" };
                format!("{auth}{}:{}", up.host, up.port)
            }
            Err(_) => "設定無法解析（未顯示原值）".to_string(),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = raw;
        "（沙箱網路只支援 Linux）".to_string()
    }
}

/// 主機名稱是否列在允許清單內（忽略連接埠）：`ommd sandbox` 的狀態顯示用，與 proxy 使用同一個比對函式（SA-336）。
pub fn host_listed(patterns: &[String], name: &str) -> bool {
    #[cfg(target_os = "linux")]
    return net::rules::host_listed(patterns, name);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (patterns, name);
        false
    }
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
    if settings.enabled && availability::get().bwrap().is_some() {
        bwrap::fix_paths(settings);
    } else {
        oh_my_moda_config::block::close_directories(Default::default());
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
/// `unsandboxed` 表示模型要求在沙箱外執行（`dangerouslyDisableSandbox: true`）。只有 `honored`
/// 成立時才會離開沙箱；`refusal`（`failIfUnavailable`）維持最前面，參數不能繞過。
/// 沙箱外執行時與沙箱未啟用時的建立方式相同（含 `memory_limit::launcher`）。
/// FR-409-05：Linux 上 scrub 啟用時，Bash 須在獨立 PID namespace（沿用 REQ-073 bwrap
/// 機制，`--unshare-pid`）執行，即使沙箱未啟用；無法建 namespace 時命令失敗並說明原因，
/// 不靜默退回非隔離執行。非 Linux 僅清環境（`sensitive_command` 已處理）。
const SCRUB_FORCE_PID_NAMESPACE: bool = cfg!(target_os = "linux");

pub fn shell_command(command: &str, unsandboxed: bool) -> anyhow::Result<(std::process::Command, Option<SandboxRun>)> {
    let force_pid_namespace = SCRUB_FORCE_PID_NAMESPACE && oh_my_moda_config::env::scrub::enabled();

    if let (Ok(settings), Ok(mode)) = (SETTINGS.try_with(Arc::clone), MODE.try_with(|m| *m)) {
        let sandbox = &settings.sandbox;
        if sandbox.enabled || force_pid_namespace {
            let availability = availability::get();
            if let Some(reason) = refusal(sandbox, availability) {
                anyhow::bail!(reason);
            }
            // 再檢查一次 honored；不成立時照常進沙箱。
            if unsandboxed && unsandboxed::honored(sandbox) {
                if force_pid_namespace {
                    anyhow::bail!("CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 已啟用，Bash 需在獨立 PID namespace 執行，但模型要求沙箱外執行（dangerouslyDisableSandbox），兩者不可並存，命令未執行。");
                }
                return Ok(external(command));
            }
            let bwrap = match availability.bwrap() {
                Some(b) => b,
                None => {
                    if force_pid_namespace {
                        anyhow::bail!("無法建立獨立 PID namespace：bwrap（bubblewrap）不可用，CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 已啟用，命令未執行。");
                    }
                    return Ok(external(command));
                }
            };
            if is_command_excluded(command, &sandbox.excluded_commands) {
                if force_pid_namespace {
                    anyhow::bail!("命令被 sandbox.filesystem.excludedCommands 排除，無法在獨立 PID namespace 執行，CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 已啟用，命令未執行。");
                }
                return Ok(external(command));
            }
            let judge = JUDGE.try_with(Clone::clone).ok().flatten().map(|context| judge::Judge::new(context, command));
            let (cmd, run) = bwrap::prepare(bwrap, command, sandbox, mode, judge, CONSENT.try_with(Clone::clone).unwrap_or_default())?;
            return Ok((cmd, Some(run)));
        }
    }
    if force_pid_namespace {
        anyhow::bail!("無法取得執行設定以建立 PID namespace，CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 已啟用，命令未執行。");
    }
    // 沙箱未啟用：與沙箱外執行相同（含 memory_limit::launcher）。
    Ok(external(command))
}

/// 組建在沙箱外執行的行程（與沙箱未啟用時相同）。
fn external(command: &str) -> (std::process::Command, Option<SandboxRun>) {
    let shell = oh_my_moda_config::shell::current();
    let mut cmd = crate::tool::bash::memory_limit::launcher(shell.path());
    shell.add_command_args(&mut cmd, command);
    (cmd, None)
}

/// `failIfUnavailable: true` 而沙箱不完整時，拒絕所有 Bash 命令（FR-073-05、FR-073-11）。
fn refusal(settings: &SandboxSettings, availability: &Availability) -> Option<String> {
    let problem = availability.problem().filter(|_| settings.enabled && settings.fail_if_unavailable)?;
    Some(format!("sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：{problem}"))
}

/// `failIfUnavailable: true` 而沙箱不完整時，`--remote-control` 在啟動時就拒絕（D-229）。
pub fn startup_refusal(settings: &SandboxSettings) -> Option<String> {
    if !(settings.enabled && settings.fail_if_unavailable) {
        return None;
    }
    let problem = availability::get().problem()?;
    Some(format!("sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕啟動：{problem}"))
}

/// 執行前就能判定的拒絕原因：`failIfUnavailable` 且沙箱不完整（FR-073-05、11）。
/// 網路限制不在這裡判斷：由 proxy 在連線時依 [`net::rules`] 判斷（SA-336，裁決 7）。檔案存取由作業系統限制。
pub fn bash_deny_reason(settings: &SandboxSettings) -> Option<String> {
    if !settings.enabled {
        return None;
    }
    refusal(settings, availability::get())
}

#[cfg(test)]
mod tests;
