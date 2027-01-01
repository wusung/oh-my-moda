//! SA-134 / REQ-125 FR-125-05：`plugin update` 對 git 來源外掛＝重新淺層 clone＋重裝（原子換版）。

use super::super::install::{git_install::place_from_git, warn_failed_commands};
use super::super::install::git_source::{classify, GitSource};
use super::super::state::{load_registry, save_registry, InstalledPlugin};
use oh_my_moda_agent::plugin::version;
use oh_my_moda_config::printable::printable;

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

/// 重新取得並換版；取得、驗證或寫入安裝紀錄失敗時，既有版本與安裝紀錄保持不變。
pub(super) async fn reinstall(name: &str, src: &GitSource) -> Result<(), String> {
    println!("更新 git 來源外掛 '{name}'");
    let placed = place_from_git(src, false)?;
    let new = version(&placed.dest).unwrap_or_default();
    let recorded = match record(name, &new) {
        Ok(recorded) => recorded,
        Err(e) => {
            let error = format!("Error: PLG_UPDATE_REGISTRY_WRITE 寫入外掛註冊失敗：{e}");
            return Err(match placed.roll_back() {
                Ok(()) => error,
                Err(rollback) => format!("{error}\n{rollback}"),
            });
        }
    };
    // v0.10.0 以前的安裝紀錄沒有清單的版本，所以先看舊版清單，沒有才用安裝紀錄。
    let old = version(&placed.previous()).unwrap_or(recorded);
    // 更新已完成；命令失敗只說明，不還原，結束碼與 `plugin install` 相同（D-266）。
    warn_failed_commands(name, &placed.failed_install_commands().await);
    println!("外掛 '{name}' 已更新{}", describe(&old, &new));
    Ok(())
}

/// 把新版本寫入安裝紀錄；回傳原本記錄的版本。
fn record(name: &str, version: &str) -> anyhow::Result<String> {
    let mut reg = load_registry()?;
    let entry = reg
        .plugins
        .iter_mut()
        .find(|p| p.name == name)
        .ok_or_else(|| anyhow::anyhow!("安裝紀錄中已沒有外掛 '{name}'"))?;
    entry.installed_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .to_string();
    let old = std::mem::replace(&mut entry.version, version.to_string());
    entry.hooks_notified = Some(true); // 更新時已告知（SA-348 裁決 11）
    entry.mcp_notified = Some(true); // 更新時已告知（REQ-333 OQ-1）
    save_registry(&reg)?;
    Ok(old)
}

/// 更新訊息中的版本說明。
fn describe(old: &str, new: &str) -> String {
    let shown = |v: &str| if v.is_empty() { "未標示版本".to_string() } else { printable(v) };
    match (old, new) {
        ("", "") => "（清單沒有標示版本）".to_string(),
        _ if old == new => format!("，已是同一版本 {}", shown(new)),
        _ => format!("：{} → {}", shown(old), shown(new)),
    }
}
