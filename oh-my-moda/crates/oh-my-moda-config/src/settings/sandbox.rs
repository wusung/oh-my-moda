//! Sandbox 設定區段（REQ-073 / FR-073-01～08）。
//!
//! 定義 `sandbox` 設定區段：`enabled`、檔案系統寫入／讀取限制（allowWrite / denyWrite /
//! denyRead）、網路限制（proxy、allowedDomains）、excludedCommands、failIfUnavailable、
//! allowUnsandboxedCommands 與憑證遮罩。所有欄位皆可選、缺省為安全預設（沙箱停用）。
//!
//! 此模組自 `crates/oh-my-moda-config/src/settings.rs` 搬移並擴充自既有的
//! `SandboxSettings`／`SandboxFilesystem`，使 `settings.sandbox.filesystem.deny_read`
//! 等既有存取路徑保持不變。

use serde::Deserialize;
use std::path::PathBuf;

/// `sandbox` 設定區段頂層。
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct SandboxSettings {
    /// 是否啟用沙箱（user／project settings，或 `/sandbox` 會話內切換）。
    #[serde(default)]
    pub enabled: bool,
    /// 檔案系統寫入／讀取限制。
    #[serde(default)]
    pub filesystem: SandboxFilesystem,
    /// 網路限制（proxy 與 allowedDomains）。
    #[serde(default)]
    pub network: SandboxNetwork,
    /// 不進沙箱執行的指令清單（excludedCommands）。
    #[serde(default)]
    pub excluded_commands: Vec<String>,
    /// 沙箱初始化失敗時直接失敗，不靜默降級（failIfUnavailable）。
    #[serde(default)]
    pub fail_if_unavailable: bool,
    /// OS 層沙箱（bubblewrap/socat）於啟動偵測為可用。非設定檔欄位（serde skip），
    /// 由 ommd 啟動路徑偵測後寫入；不可用時以無沙箱降級（FR-073-08）。
    #[serde(skip)]
    pub os_sandbox_available: bool,
    /// 沙箱失敗後是否允許於沙箱外重試（allowUnsandboxedCommands，預設 false）。
    #[serde(default)]
    pub allow_unsandboxed_commands: bool,
    /// 憑證遮罩（每會話 sentinel 佔位符，白名單網域代換為真值）。
    #[serde(default)]
    pub certificate_masking: SandboxCertificateMasking,
}

/// `sandbox.filesystem`：檔案系統寫入／讀取限制。
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct SandboxFilesystem {
    /// 允許寫入的路徑前綴（擴充預設工作目錄與每使用者暫存目錄；allowWrite）。
    #[serde(rename = "allowWrite", default)]
    pub allow_write: Vec<String>,
    /// 拒絕寫入的路徑前綴（優先於 allowWrite；denyWrite）。
    #[serde(rename = "denyWrite", default)]
    pub deny_write: Vec<String>,
    /// 禁止讀取的路徑前綴（軟邊界，非 OS 強制；denyRead，既有欄位）。
    #[serde(rename = "denyRead", default)]
    pub deny_read: Vec<String>,
}

/// `sandbox.network`：網路限制。
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct SandboxNetwork {
    /// 出站 proxy 地址（host:port），所有連線一律經由此代理。
    #[serde(default)]
    pub proxy: Option<String>,
    /// 允許連線的網域清單；未列入者拒絕（allowedDomains）。
    #[serde(rename = "allowedDomains", default)]
    pub allowed_domains: Vec<String>,
}

/// `sandbox.certificateMasking`：憑證遮罩。
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct SandboxCertificateMasking {
    /// 需遮罩的憑證檔路徑；在白名單網域請求時由出口 proxy 代換為真值。
    #[serde(default)]
    pub paths: Vec<PathBuf>,
}

impl Default for SandboxSettings {
    fn default() -> Self {
        SandboxSettings {
            enabled: false,
            filesystem: Default::default(),
            network: Default::default(),
            excluded_commands: vec![],
            fail_if_unavailable: false,
            os_sandbox_available: true,
            allow_unsandboxed_commands: false,
            certificate_masking: Default::default(),
        }
    }
}
