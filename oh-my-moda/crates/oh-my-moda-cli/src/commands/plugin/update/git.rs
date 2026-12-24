//! SA-134 / REQ-125 FR-125-05：`plugin update` 對 git 來源外掛＝重新淺層 clone＋重裝（原子換版）。

use super::super::install::git_install::try_install_from_git;
use super::super::install::git_source::{classify, GitSource};
use super::super::state::{load_registry, save_registry, InstalledPlugin};

/// 受管理導向副本的來源前綴（`state::apply_plugin_redirects`）。
pub(super) const MANAGED_REDIRECT: &str = "managed-redirect:";

/// 外掛的 git 來源；不是從 git 位址安裝時回 `None`。
pub(super) fn source(entry: &InstalledPlugin) -> Option<GitSource> {
    if entry.source.starts_with(MANAGED_REDIRECT) {
        return None;
    }
    // git 安裝的外掛名稱必為 repo 名稱；藉此排除 `name@owner/market` 之類的 marketplace 來源。
    classify(&entry.source, false).ok().flatten().filter(|g| g.repo == entry.name)
}

/// 重新取得並換版；取得或驗證失敗時既有版本與安裝紀錄保持不變。
pub(super) async fn reinstall(name: &str, src: &GitSource) -> Result<(), String> {
    println!("更新 git 來源外掛 '{name}'");
    try_install_from_git(src, false).await?;
    let registry_error = |e: anyhow::Error| format!("Error: PLG_UPDATE_REGISTRY_WRITE 寫入外掛註冊失敗：{e}");
    let mut reg = load_registry().map_err(registry_error)?;
    if let Some(entry) = reg.plugins.iter_mut().find(|p| p.name == name) {
        entry.installed_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            .to_string();
    }
    save_registry(&reg).map_err(registry_error)?;
    println!("外掛 '{name}' 已更新");
    Ok(())
}
