use crate::*;
use anyhow::Context as _;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 已安裝外掛的註冊資料，持久化於 `~/.ommd/plugins/registry.json`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPlugin {
    pub name: String,
    pub version: String,
    pub enabled: bool,
    pub source: String,
    pub installed_at: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PluginRegistry {
    pub plugins: Vec<InstalledPlugin>,
}

/// 回傳註冊檔路徑，必要時建立目錄。
pub(crate) fn registry_path() -> anyhow::Result<PathBuf> {
    let home = dirs::home_dir().context("無法取得家目錄")?;
    let dir = home.join(".ommd").join("plugins");
    std::fs::create_dir_all(&dir).map_err(|e| anyhow::anyhow!("無法建立外掛註冊目錄: {e}"))?;
    Ok(dir.join("registry.json"))
}

/// 讀取註冊檔；不存在則回傳空註冊。
pub(crate) fn load_registry() -> anyhow::Result<PluginRegistry> {
    let path = registry_path()?;
    if !path.exists() {
        return Ok(PluginRegistry::default());
    }
    let content = std::fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("無法讀取外掛註冊 {}: {e}", path.display()))?;
    serde_json::from_str(&content)
        .map_err(|e| anyhow::anyhow!("外掛註冊格式錯誤 {}: {e}", path.display()))
}

/// 寫回註冊檔（原子式：先寫暫存檔再更名，避免半寫入狀態）。
pub(crate) fn save_registry(reg: &PluginRegistry) -> anyhow::Result<()> {
    let path = registry_path()?;
    let content = serde_json::to_string_pretty(reg)
        .map_err(|e| anyhow::anyhow!("無法序列化外掛註冊: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &content)
        .map_err(|e| anyhow::anyhow!("無法寫入外掛註冊暫存檔: {e}"))?;
    std::fs::rename(&tmp, &path)
        .map_err(|e| anyhow::anyhow!("無法完成外掛註冊寫入: {e}"))?;
    Ok(())
}

/// 以安裝時相同的規則解析查詢鍵：本地路徑安裝以目錄名稱作為 `InstalledPlugin.name`，
/// 其餘以原始字串。uninstall/enable/disable 共用此函式，使查詢鍵與 install.rs
/// 的註冊去重鍵（display_name）一致。
pub(crate) fn find_plugin(reg: &PluginRegistry, plugin: &str) -> Option<usize> {
    let path = std::path::Path::new(plugin);
    let key = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| plugin.to_string());
    let match_by_dir = path.is_dir();
    reg.plugins
        .iter()
        .position(move |p| p.name == plugin || (match_by_dir && p.name == key))
}
