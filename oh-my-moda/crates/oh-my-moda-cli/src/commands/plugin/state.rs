use crate::*;
use anyhow::Context as _;
use oh_my_moda_config::credentials::read_complete;
use oh_my_moda_config::file_update::in_place;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 已安裝外掛的註冊資料，持久化於 `~/.ommd/plugins/registry.json`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPlugin {
    pub name: String,
    pub version: String,
    pub enabled: bool,
    pub source: String,
    pub installed_at: String,
    /// 非機密選項；受管理導向時從來源外掛繼承（REQ-267 FR-267-03）。
    #[serde(default)]
    pub options: serde_json::Value,
    /// 已被 `pluginRedirects` 導向的目標副本；設定時本筆為已停用的來源（SA-273）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirected_to: Option<String>,
    /// 安裝目錄（本機路徑或 git 安裝位置）；新會話依此自動載入（D-092）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// 已告知外掛會執行 hook（SA-348 裁決 11）；安裝、更新時寫入 true，缺少時會話啟動顯示一次升級告知。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hooks_notified: Option<bool>,
    /// 已告知外掛會啟動 MCP 伺服器（REQ-333）；缺少時第一次啟動前告知，更新時清除。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_notified: Option<bool>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginRegistry {
    pub plugins: Vec<InstalledPlugin>,
}

/// 依 `pluginRedirects` 受管理設定將 registry 導向（move 語意，對齊 Claude Code）：
/// 來源外掛的 `enabled` 與非機密 `options` 繼承給受管理副本，來源改為停用並記錄
/// `redirected_to`（保留該筆以便回復，不刪除）；未列入清單的外掛不受影響（NFR-267-01）。
/// 已導向且仍停用的來源不再重複套用，避免把副本覆寫為停用。
///
/// 只有目標已安裝且安裝目錄存在（`is_dir`）時才套用（D-366）；否則紀錄原樣保留，
/// 回傳的第二項是給使用者的警告，每個項目一則。
pub(crate) fn apply_plugin_redirects(
    reg: &PluginRegistry,
    redirects: &oh_my_moda_config::settings::PluginRedirectsSettings,
    is_dir: &dyn Fn(&std::path::Path) -> bool,
) -> (PluginRegistry, Vec<String>) {
    let mut out = reg.clone();
    let mut warnings = Vec::new();
    for plugin in &reg.plugins {
        let Some(target) = redirects.redirect_for(&plugin.name) else { continue };
        if *target == plugin.name {
            continue;
        }
        let moved = !plugin.enabled && plugin.redirected_to.as_deref() == Some(target.as_str());
        let loadable = reg.plugins.iter().any(|p| {
            p.name == *target && p.path.as_deref().is_some_and(|d| !d.is_empty() && is_dir(std::path::Path::new(d)))
        });
        if !loadable {
            warnings.push(not_applied_warning(&plugin.name, target, moved));
            continue;
        }
        if moved {
            continue;
        }
        if let Some(entry) = out.plugins.iter_mut().find(|p| p.name == *target) {
            entry.enabled = plugin.enabled;
            entry.options = plugin.options.clone();
        } else {
            out.plugins.push(InstalledPlugin {
                name: target.clone(),
                version: String::new(),
                enabled: plugin.enabled,
                source: format!("managed-redirect:{}", plugin.name),
                installed_at: plugin.installed_at.clone(),
                options: plugin.options.clone(),
                redirected_to: None,
                path: None,
                hooks_notified: None,
                mcp_notified: None,
            });
        }
        if let Some(src) = out.plugins.iter_mut().find(|p| p.name == plugin.name) {
            src.enabled = false;
            src.redirected_to = Some(target.clone());
        }
    }
    (out, warnings)
}

/// 目標不能載入時的警告；`disabled` 表示原外掛先前已因導向停用。
fn not_applied_warning(name: &str, target: &str, disabled: bool) -> String {
    use oh_my_moda_config::printable::printable;
    let mut text = format!(
        "pluginRedirects：'{}' → '{}' 沒有套用，因為目標尚未安裝。",
        printable(name),
        printable(target)
    );
    if disabled {
        text.push_str(&format!("原外掛先前已停用，要恢復請執行 ommd plugin enable {}", printable(name)));
    }
    text
}

/// 註冊檔路徑（不建立目錄；唯讀路徑用，避免會話啟動時寫入家目錄）。
fn registry_file() -> anyhow::Result<PathBuf> {
    let home = dirs::home_dir().context("無法取得家目錄")?;
    Ok(home.join(".ommd").join("plugins").join("registry.json"))
}

/// 回傳註冊檔路徑，必要時建立目錄。
pub(crate) fn registry_path() -> anyhow::Result<PathBuf> {
    let path = registry_file()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| anyhow::anyhow!("無法建立外掛註冊目錄: {e}"))?;
    }
    Ok(path)
}

/// 讀取註冊檔；不存在則回傳空註冊。
pub(crate) fn load_registry() -> anyhow::Result<PluginRegistry> {
    let path = registry_file()?;
    // `--restricted`：已安裝的外掛一律不載入、不列出（REQ-050）；寫回由 `save_registry` 拒絕。
    if oh_my_moda_config::restricted::active() || !oh_my_moda_config::link_registry::exists(&path) {
        return Ok(PluginRegistry::default());
    }
    let content = read_complete(|| oh_my_moda_config::link_registry::read_to_string(&path))
        .map_err(|e| anyhow::anyhow!("無法讀取外掛註冊 {}: {e}", path.display()))?;
    serde_json::from_str(&content)
        .map_err(|e| anyhow::anyhow!("外掛註冊格式錯誤 {}: {e}", path.display()))
}

/// 寫回註冊檔：既有檔原地寫入（D-375）；不存在時先寫暫存檔再更名。
pub(crate) fn save_registry(reg: &PluginRegistry) -> anyhow::Result<()> {
    oh_my_moda_config::restricted::check_write().map_err(anyhow::Error::msg)?;
    let path = registry_path()?;
    let content = serde_json::to_string_pretty(reg)
        .map_err(|e| anyhow::anyhow!("無法序列化外掛註冊: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    // 暫存檔路徑不得被目錄佔據；否則檔案不存在時的 fallback 寫入無法進行，
    // 也會讓「暫存檔不可寫」的失敗情境無法正確回報。
    if tmp.exists() && tmp.metadata()?.is_dir() {
        return Err(anyhow::anyhow!(
            "外掛註冊暫存檔路徑被目錄佔據: {}",
            tmp.display()
        ));
    }
    if in_place::overwrite(&path, content.as_bytes(), None).map_err(|e| anyhow::anyhow!("無法完成外掛註冊寫入: {e}"))? {
        return Ok(());
    }
    std::fs::write(&tmp, &content)
        .map_err(|e| anyhow::anyhow!("無法寫入外掛註冊暫存檔: {e}"))?;
    std::fs::rename(&tmp, &path)
        .map_err(|e| anyhow::anyhow!("無法完成外掛註冊寫入: {e}"))?;
    Ok(())
}

/// 本機目錄外掛的名稱：路徑最後一段；`.`、`..`、`foo/..` 取實際目錄的名稱。安裝與查詢共用。
pub(crate) fn dir_name(path: &std::path::Path) -> Option<String> {
    let own = path.file_name().map(|n| n.to_os_string());
    let own = own.or_else(|| path.canonicalize().ok()?.file_name().map(|n| n.to_os_string()));
    own.map(|n| n.to_string_lossy().into_owned())
}

/// uninstall／enable／disable／update 共用的查詢：先比對登記名稱（舊版登記為 `.` 者仍找得到），
/// 沒有且 `plugin` 是目錄時，再用安裝時的目錄名稱比對。
pub(crate) fn find_plugin(reg: &PluginRegistry, plugin: &str) -> Option<usize> {
    let named = |name: &str| reg.plugins.iter().position(|p| p.name == name);
    named(plugin).or_else(|| {
        let path = std::path::Path::new(plugin);
        path.is_dir().then(|| dir_name(path)).flatten().and_then(|name| named(&name))
    })
}

#[cfg(test)]
mod tests;
