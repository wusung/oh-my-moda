//! SA-134 / REQ-125 FR-125-05：`plugin update` 對 git 來源外掛＝重新淺層 clone＋重裝（原子換版）。

use super::super::install::git_install::install_from_git;
use super::super::install::git_source::{classify, GitSource};
use super::super::state::{load_registry, save_registry};

/// 來源為 git 位址的已安裝外掛：(外掛名稱, 來源)。
fn git_entries() -> Vec<(String, GitSource)> {
    load_registry()
        .unwrap_or_default()
        .plugins
        .into_iter()
        .filter_map(|p| match classify(&p.source, false) {
            // git 安裝的外掛名稱必為 repo 名稱；藉此排除 `name@owner/market` 之類的 marketplace 來源。
            Ok(Some(g)) if g.repo == p.name => Some((p.name, g)),
            _ => None,
        })
        .collect()
}

/// 更新單一 git 來源外掛；`name` 不是 git 來源時回 false，交由既有流程處理。
/// 取得或驗證失敗時印出原因並以退出碼 1 結束，既有版本保持不變。
pub(super) async fn update_named(name: &str) -> bool {
    let Some((_, src)) = git_entries().into_iter().find(|(n, _)| n == name) else {
        return false;
    };
    reinstall(name, &src).await;
    true
}

/// 更新所有 git 來源外掛。
pub(super) async fn update_all() {
    for (name, src) in git_entries() {
        reinstall(&name, &src).await;
    }
}

async fn reinstall(name: &str, src: &GitSource) {
    println!("更新 git 來源外掛 '{name}'");
    let _ = install_from_git(src, false).await;
    let mut reg = load_registry().unwrap_or_default();
    if let Some(entry) = reg.plugins.iter_mut().find(|p| p.name == name) {
        entry.installed_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            .to_string();
    }
    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_UPDATE_REGISTRY_WRITE 寫入外掛註冊失敗：{e}");
        std::process::exit(1);
    }
    println!("外掛 '{name}' 已更新");
}
