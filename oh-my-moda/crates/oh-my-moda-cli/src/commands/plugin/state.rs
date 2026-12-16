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
