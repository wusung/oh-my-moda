//! `ommd sandbox` — 沙箱設定查詢（REQ-073 / FR-073-01）。
//!
//! 顯示 `sandbox.enabled` 與各項限制（寫入／網路／excludedCommands／failIfUnavailable /
//! 憑證遮罩）的有效設定。本指令是獨立行程，無法切換任何會話；`--enable`／`--disable`
//! 只回報錯誤（D-142），會話內切換屬 SA-337。檔案存取由作業系統隔離，網路由 bwrap 的網路命名空間與 proxy 隔離（SA-336）。

use crate::*;
use clap::Args;
use oh_my_moda_agent::tool::sandbox::availability;
use oh_my_moda_config::settings::sandbox::{CredentialsPreset, SandboxFilesystem, SandboxSettings};

#[cfg(test)]
mod tests;

/// `--enable`／`--disable` 的錯誤訊息。
const SWITCH_UNSUPPORTED: &str = "error: ommd sandbox 無法切換工作階段的沙箱，也不會寫入設定檔；\
     請改設 settings（例如 ~/.ommd/settings.json）的 sandbox.enabled，再重新啟動 ommd";

/// 目前的保護範圍。
const LIMITS: &str = "注意：檔案寫入由作業系統隔離；網路只能經 ommd 的 proxy 連線（不支援 SOCKS，git over ssh 不能用）。\n\
     Unix socket 預設全部擋下（含 docker.sock）；network.allowAllUnixSockets 為 true 時不擋，等同可以控制主機。\n\
     預設隱藏 ~/.ssh、~/.aws 等憑證位置；重新開放用 sandbox.filesystem.allowRead，全部關閉用 sandbox.credentials.preset 設為 \"none\"。\n\
     excludedCommands、Read 工具、hooks 與 MCP 伺服器仍讀得到這些檔案。\n\
     /tmp 不能直接寫，請用 $TMPDIR。";

/// 載入 settings 並回傳其 sandbox 區段（與 doctor 子命令同樣唯讀載入，不改動檔案）。
/// 設定檔的警告寫到 stderr：區段解析失敗時，顯示的狀態不含該層設定，須讓使用者知道。
fn load_sandbox_settings() -> SandboxSettings {
    let report = oh_my_moda_config::settings::Settings::load_with_report(false);
    for line in report.warning_lines_once() {
        eprintln!("{line}");
    }
    report.settings.sandbox
}

/// `ommd sandbox [--enable|--disable]` 參數。
#[derive(Debug, Args)]
pub(crate) struct SandboxArgs {
    /// 不支援：本指令不能切換會話。請改設 settings 的 sandbox.enabled 為 true。
    #[clap(long, action = clap::ArgAction::SetTrue, conflicts_with = "disable")]
    pub(crate) enable: bool,
    /// 不支援：本指令不能切換會話。請改設 settings 的 sandbox.enabled 為 false。
    #[clap(long, action = clap::ArgAction::SetTrue, conflicts_with = "enable")]
    pub(crate) disable: bool,
}

/// 沙箱有效狀態快照（純資料，供測試斷言與輸出）。
#[derive(Debug, Clone)]
pub(crate) struct SandboxStatus {
    pub(crate) enabled: bool,
    pub(crate) fail_if_unavailable: bool,
    pub(crate) allow_unsandboxed_commands: bool,
    pub(crate) excluded_commands: Vec<String>,
    pub(crate) allow_write: Vec<String>,
    pub(crate) deny_write: Vec<String>,
    pub(crate) deny_read: Vec<String>,
    pub(crate) allow_read: Vec<String>,
    /// 有效的 `credentials.preset`：`standard`／`none`；無效值顯示為 `standard`（不回顯原值）。
    pub(crate) credentials_preset: &'static str,
    pub(crate) proxy: Option<String>,
    pub(crate) allowed_domains: Vec<String>,
    pub(crate) denied_domains: Vec<String>,
    /// 生效值：`network.allowAllUnixSockets`（專案層的 true 在鎖定時已移除）。
    pub(crate) allow_all_unix_sockets: bool,
    /// 生效值：只採用信任層的 `strictAllowlist`（SA-336 裁決 6）。
    pub(crate) strict_allowlist: bool,
    /// 生效值：只採用 managed 的 `allowManagedDomainsOnly`。
    pub(crate) managed_domains_only: bool,
    pub(crate) cert_masking_paths: Vec<std::path::PathBuf>,
}

/// 從 settings 組裝沙箱狀態快照。
pub(crate) fn sandbox_status(settings: &SandboxSettings) -> SandboxStatus {
    SandboxStatus {
        enabled: settings.enabled,
        fail_if_unavailable: settings.fail_if_unavailable,
        allow_unsandboxed_commands: settings.allow_unsandboxed_commands,
        excluded_commands: settings.excluded_commands.clone(),
        allow_write: settings.filesystem.allow_write.clone(),
        deny_write: settings.filesystem.deny_write.clone(),
        deny_read: settings.filesystem.deny_read.clone(),
        allow_read: settings.filesystem.allow_read.clone(),
        credentials_preset: match settings.credentials.preset {
            Some(CredentialsPreset::Off) => "none",
            _ => "standard",
        },
        // 不保存原值：設定可能含帳密（SA-336 審查 1）。
        proxy: settings.network.proxy.as_deref().map(oh_my_moda_agent::tool::sandbox::describe_proxy),
        allowed_domains: settings.network.allowed_domains.clone(),
        denied_domains: settings.network.denied_domains.clone(),
        allow_all_unix_sockets: settings.network.allow_all_unix_sockets,
        strict_allowlist: settings.trusted.strict_allowlist,
        managed_domains_only: settings.trusted.managed_domains_only,
        cert_masking_paths: settings.certificate_masking.paths.clone(),
    }
}

/// 路徑寫入是否被允許（denyWrite 優先於 allowWrite；預設工作目錄與暫存目錄視為可寫）。
pub(crate) fn is_write_allowed(
    path: &str,
    cwd: &str,
    tmp_dir: &str,
    fs: &SandboxFilesystem,
) -> bool {
    // denyWrite 優先：命中即拒絕。
    if fs.deny_write.iter().any(|d| path.starts_with(d.as_str())) {
        return false;
    }
    // 預設允許工作目錄與每使用者暫存目錄。
    if path.starts_with(cwd) || path.starts_with(tmp_dir) {
        return true;
    }
    // 否則須命中 allowWrite。
    fs.allow_write.iter().any(|d| path.starts_with(d.as_str()))
}

/// 路徑讀取是否被允許（denyRead 優先；預設允許讀取）。
pub(crate) fn is_read_allowed(path: &str, fs: &SandboxFilesystem) -> bool {
    // denyRead 優先：命中即拒絕。
    !fs.deny_read.iter().any(|d| path.starts_with(d.as_str()))
}

/// 將憑證值遮罩為每會話佔位符（白名單網域請求時由 proxy 代換為真值）。
pub(crate) fn mask_certificate(value: &str, session_id: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    session_id.hash(&mut h);
    format!("__OMMD_SANDBOX_CERT_{:x}__", h.finish())
}

/// 執行 `ommd sandbox` 子命令。
pub(crate) fn run(args: SandboxArgs) {
    if args.enable || args.disable {
        eprintln!("{SWITCH_UNSUPPORTED}");
        std::process::exit(1);
    }
    let status = sandbox_status(&load_sandbox_settings());
    if status.enabled {
        println!("沙箱：已啟用");
    } else {
        println!("沙箱：已停用");
    }
    println!("  failIfUnavailable: {}", status.fail_if_unavailable);
    println!("  allowUnsandboxedCommands: {}", status.allow_unsandboxed_commands);
    if !status.excluded_commands.is_empty() {
        println!("  excludedCommands: {}", status.excluded_commands.join(", "));
    }
    if !status.allow_write.is_empty() {
        println!("  filesystem.allowWrite: {}", status.allow_write.join(", "));
    }
    if !status.deny_write.is_empty() {
        println!("  filesystem.denyWrite: {}", status.deny_write.join(", "));
    }
    if !status.deny_read.is_empty() {
        println!("  filesystem.denyRead: {}", status.deny_read.join(", "));
    }
    if !status.allow_read.is_empty() {
        println!("  filesystem.allowRead: {}", status.allow_read.join(", "));
    }
    println!("  credentials.preset: {}", status.credentials_preset);
    if let Some(p) = &status.proxy {
        println!("  network.proxy: {p}");
    }
    if !status.allowed_domains.is_empty() {
        println!("  network.allowedDomains: {}", status.allowed_domains.join(", "));
    }
    if !status.denied_domains.is_empty() {
        println!("  network.deniedDomains: {}", status.denied_domains.join(", "));
    }
    if status.allow_all_unix_sockets {
        println!("  network.allowAllUnixSockets: true");
    }
    if status.strict_allowlist {
        println!("  network.strictAllowlist: true");
    }
    if status.managed_domains_only {
        println!("  network.allowManagedDomainsOnly: true");
    }
    if !status.cert_masking_paths.is_empty() {
        println!(
            "  certificateMasking.paths: {}",
            status
                .cert_masking_paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !status.enabled {
        println!("警告：sandbox.enabled 為 false，Bash 命令不在沙箱內執行，沒有寫入與網路限制（FR-073-08）。");
    }
    if let Some(warning) = availability::get().warning().filter(|_| status.enabled) {
        println!("{warning}");
    }
    println!("{LIMITS}");
}
