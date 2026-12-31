//! Sandbox 設定區段（REQ-073 / FR-073-01～08）。
//!
//! 定義 `sandbox` 設定區段：`enabled`、檔案系統寫入／讀取限制（allowWrite / denyWrite /
//! denyRead）、網路限制（proxy、allowedDomains）、excludedCommands、failIfUnavailable、
//! allowUnsandboxedCommands 與憑證遮罩。所有欄位皆可選、缺省為安全預設（沙箱停用）。
//! 命令是否列入 excludedCommands 由 [`is_command_excluded`] 判斷。
//!
//! 此模組自 `crates/oh-my-moda-config/src/settings.rs` 搬移並擴充自既有的
//! `SandboxSettings`／`SandboxFilesystem`，使 `settings.sandbox.filesystem.deny_read`
//! 等既有存取路徑保持不變。

use super::layer_merge::object_section;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

mod excluded;
pub use excluded::is_command_excluded;

/// 值必須是 JSON 物件的內層區段（D-141）。
const OBJECT_SECTIONS: [&str; 4] = ["filesystem", "network", "certificateMasking", "credentials"];

/// (棄用的蛇形鍵名, 正式鍵名)（D-142）。
const LEGACY_KEYS: [(&str, &str); 4] = [
    ("allow_unsandboxed_commands", "allowUnsandboxedCommands"),
    ("certificate_masking", "certificateMasking"),
    ("excluded_commands", "excludedCommands"),
    ("fail_if_unavailable", "failIfUnavailable"),
];

/// 沒寫 `allowUnsandboxedCommands` 時的值；`sandbox` 區段寫了其他鍵時也適用。
fn allowed_by_default() -> bool {
    true
}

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
    #[serde(rename = "excludedCommands", alias = "excluded_commands", default)]
    pub excluded_commands: Vec<String>,
    /// 沙箱初始化失敗時直接失敗，不靜默降級（failIfUnavailable）。
    #[serde(rename = "failIfUnavailable", alias = "fail_if_unavailable", default)]
    pub fail_if_unavailable: bool,
    /// 沙箱失敗後是否允許於沙箱外重試（allowUnsandboxedCommands，預設 true）。
    #[serde(rename = "allowUnsandboxedCommands", alias = "allow_unsandboxed_commands", default = "allowed_by_default")]
    pub allow_unsandboxed_commands: bool,
    /// 憑證遮罩（每會話 sentinel 佔位符，白名單網域代換為真值）。
    #[serde(rename = "certificateMasking", alias = "certificate_masking", default)]
    pub certificate_masking: SandboxCertificateMasking,
    /// 預設憑證位置的隱藏設定（FR-073-18）。
    #[serde(default)]
    pub credentials: SandboxCredentials,
    /// 可信任來源的重新開放清單（SA-340）。不由設定檔反序列化；由合併流程另外填入。
    #[serde(skip)]
    pub trusted: SandboxTrusted,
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
    /// 禁止讀取的路徑前綴（denyRead）。一律檢查命令文字；沙箱啟用時另由作業系統遮住。
    #[serde(rename = "denyRead", default)]
    pub deny_read: Vec<String>,
    /// 在 denyRead 範圍內重新開放讀取（allowRead，SA-340；專案層可用，FR-073-09 鎖定時忽略）。
    #[serde(rename = "allowRead", default)]
    pub allow_read: Vec<String>,
}

/// `sandbox.credentials.preset` 的值（FR-073-18）。
/// 反序列化永不失敗：非 `standard`／`none` 的任何值為 `Invalid`，以 `Standard` 處理，
/// 不讓整段 `sandbox` 因此退回預設（那會把沙箱整個關掉）。警告由使用端負責，且不回顯內容。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialsPreset {
    /// 預設：隱藏 FR-073-18 清單。
    Standard,
    /// `"none"`：全部開放（使用者自己的 denyRead 不受影響）。
    Off,
    /// 無效值：視為 `Standard`。
    Invalid,
}

impl CredentialsPreset {
    pub fn from_value(v: &Value) -> Self {
        match v.as_str() {
            Some("standard") => Self::Standard,
            Some("none") => Self::Off,
            _ => Self::Invalid,
        }
    }
}

impl<'de> Deserialize<'de> for CredentialsPreset {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self::from_value(&Value::deserialize(d)?))
    }
}

/// `sandbox.credentials`：預設隱藏的憑證位置（FR-073-18）。
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct SandboxCredentials {
    /// `standard`（預設）或 `none`。專案層的值一律忽略。
    #[serde(default)]
    pub preset: Option<CredentialsPreset>,
}

/// 只由使用者層、`--settings` 與 managed 寫入的信任清單（FR-073-18）。
/// 專案層的同名鍵不進入此結構，因此不能用來重新開放憑證位置。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SandboxTrusted {
    /// 可信任來源的 `filesystem.allowRead`（各層聯集）。
    pub allow_read: Vec<String>,
    /// 可信任來源的 `filesystem.allowWrite`（各層聯集）。
    pub allow_write: Vec<String>,
    /// 可信任來源的 `credentials.preset`（managed 優先）。
    pub preset: Option<CredentialsPreset>,
    /// 生效的 `network.strictAllowlist`：使用者層、`--settings`、managed 任一為 true（SA-336）。
    pub strict_allowlist: bool,
    /// 生效的 `network.allowManagedDomainsOnly`：只看 managed（SA-336）。
    pub managed_domains_only: bool,
    /// 沙箱網域允許清單：由各層 `permissions.allow` 的 `SandboxNetworkAccess(domain:…)` /
    /// `WebFetch(domain:…)` 規則在合併時收集（SA-336 B-5）。
    pub network_allow: Vec<String>,
    /// 沙箱網域拒絕清單：各層 `permissions.deny` 的 `SandboxNetworkAccess(domain:…)` /
    /// `WebFetch(domain:…)` 規則（SA-336 B-4），等同 `deniedDomains`，優先於允許。
    pub network_deny: Vec<String>,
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
    /// 拒絕連線的網域清單；優先於允許清單（deniedDomains，SA-336）。
    #[serde(rename = "deniedDomains", default)]
    pub denied_domains: Vec<String>,
    /// 不套用 Unix socket 過濾（allowAllUnixSockets，SA-336 FR-073-10）。
    #[serde(rename = "allowAllUnixSockets", default)]
    pub allow_all_unix_sockets: bool,
    /// 只採用使用者層、managed、`--settings` 的 `true`（strictAllowlist，SA-336）；原始值，生效與否見 [`SandboxTrusted`]。
    #[serde(rename = "strictAllowlist", default)]
    pub strict_allow_list: bool,
    /// managed 的 `true` 表示只承認 managed 的允許項目（allowManagedDomainsOnly，SA-336）；原始值。
    #[serde(rename = "allowManagedDomainsOnly", default)]
    pub allow_managed_domains_only: bool,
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
            allow_unsandboxed_commands: true,
            certificate_masking: Default::default(),
            credentials: Default::default(),
            trusted: Default::default(),
        }
    }
}

/// 該層使用的棄用鍵名，每鍵一行警告。須在 [`normalize_keys`] 之前呼叫。
pub(super) fn legacy_key_warnings(path: &Path, obj: &Map<String, Value>) -> Vec<String> {
    let Some(Value::Object(section)) = obj.get("sandbox") else { return Vec::new() };
    LEGACY_KEYS
        .iter()
        .filter(|(legacy, _)| section.contains_key(*legacy))
        .map(|(legacy, key)| {
            format!("sandbox.{legacy} 是已棄用的舊寫法，請改為 sandbox.{key}：{}", path.display())
        })
        .collect()
}

/// 將 `sandbox` 的蛇形鍵名改為 camelCase，同層兩者皆有時以 camelCase 為準（D-142）。
/// 須在各層合併前執行：不同層混用兩種寫法時，合併後會有重複欄位而解析失敗。
pub(super) fn normalize_keys(mut obj: Map<String, Value>) -> Map<String, Value> {
    if let Some(Value::Object(section)) = obj.get_mut("sandbox") {
        for (legacy, key) in LEGACY_KEYS {
            if let Some(value) = section.remove(legacy) {
                section.entry(key).or_insert(value);
            }
        }
    }
    obj
}

/// 解析 `sandbox` 區段；內層區段不是 JSON 物件時，整個 `sandbox` 視為解析失敗（D-141）。
/// serde derive 也接受陣列，放行的話，陣列會在合併時取代低層的整個物件，連同其限制。
/// `obj` 須已經 [`normalize_keys`] 正規化。
pub(super) fn parse(obj: &Map<String, Value>, failures: &mut Vec<String>) -> SandboxSettings {
    if let Some(Value::Object(section)) = obj.get("sandbox") {
        let bad: Vec<&str> = OBJECT_SECTIONS
            .into_iter()
            .filter(|key| section.get(*key).is_some_and(|v| !v.is_object()))
            .collect();
        if !bad.is_empty() {
            failures.push(format!("sandbox：{} 必須是 JSON 物件", bad.join("、")));
            return SandboxSettings::default();
        }
    }
    object_section(obj, "sandbox", failures)
}

#[cfg(test)]
mod tests;
