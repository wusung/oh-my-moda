//! `plugin update`：是否已安裝、能否更新都以安裝紀錄為準（D-263、REQ-331 FR-331-20）。

use super::hook_notice;
use super::state::{find_plugin, load_registry, InstalledPlugin, PluginRegistry};
use oh_my_moda_config::printable::printable;

mod git;

pub(crate) async fn run(plugin: Option<String>, force: bool) {
    let reg = load_registry().unwrap_or_else(|e| fail(&format!("PLG_UPDATE_READ 讀取外掛註冊失敗：{e}")));
    if force {
        println!("Force update enabled");
    }
    match plugin {
        Some(name) => update_named(&reg, &name).await,
        None => update_all(&reg).await,
    }
}

async fn update_named(reg: &PluginRegistry, name: &str) {
    let Some(entry) = find_plugin(reg, name).map(|i| &reg.plugins[i]) else {
        fail(&format!("PLG_UPDATE_NOT_INSTALLED 外掛 '{name}' 沒有安裝，請先執行 ommd plugin install {name}"));
    };
    let Some(src) = git::source(entry) else {
        fail(&format!(
            "PLG_UPDATE_UNSUPPORTED 外掛 '{}' 尚未支援更新（{}），版本沒有改變",
            entry.name,
            origin(entry)
        ));
    };
    if let Err(e) = git::reinstall(&entry.name, &src).await {
        eprintln!("{e}");
        fail(&format!("PLG_UPDATE_FAILED 外掛 '{}' 更新失敗", entry.name));
    }
    announce_hooks(&entry.name);
}

/// 更新後列出外掛的 hook（SA-348 裁決 10）；讀取更新後的登錄檔取得安裝路徑。
fn announce_hooks(name: &str) {
    let Ok(reg) = load_registry() else {
        return;
    };
    if let Some(path) = find_plugin(&reg, name).and_then(|i| reg.plugins[i].path.clone()) {
        hook_notice::announce(name, &hook_notice::counts_at(&path));
    }
}

/// 更新所有 git 來源的外掛；單一外掛失敗不影響其他外掛。
async fn update_all(reg: &PluginRegistry) {
    if reg.plugins.is_empty() {
        println!("沒有已安裝的外掛");
        return;
    }
    let (mut skipped, mut failed) = (Vec::new(), Vec::new());
    for entry in &reg.plugins {
        let Some(src) = git::source(entry) else {
            skipped.push(entry);
            continue;
        };
        if let Err(e) = git::reinstall(&entry.name, &src).await {
            eprintln!("{e}");
            failed.push(entry.name.as_str());
        } else {
            announce_hooks(&entry.name);
        }
    }
    if !skipped.is_empty() {
        println!("沒有更新的外掛（來源尚未支援更新）：");
        for entry in skipped {
            println!("  {}：{}", printable(&entry.name), printable(&origin(entry)));
        }
    }
    if !failed.is_empty() {
        fail(&format!("PLG_UPDATE_FAILED {} 個外掛更新失敗：{}", failed.len(), failed.join("、")));
    }
}

/// 不支援更新的外掛從哪裡安裝。
fn origin(entry: &InstalledPlugin) -> String {
    if let Some(from) = entry.source.strip_prefix(git::MANAGED_REDIRECT) {
        format!("受管理設定從 '{from}' 導向的副本")
    } else if let Some(path) = &entry.path {
        format!("從本機路徑 {path} 安裝")
    } else {
        format!("來源 '{}'", entry.source)
    }
}

fn fail(message: &str) -> ! {
    eprintln!("Error: {}", printable(message));
    std::process::exit(1);
}
