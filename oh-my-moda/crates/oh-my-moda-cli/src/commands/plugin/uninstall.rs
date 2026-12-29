use crate::*;
use super::hook_notice;
use super::state::{find_plugin, load_registry, save_registry};
use oh_my_moda_config::printable::printable;
use std::path::PathBuf;

/// 刪除外掛資料目錄 `~/.ommd/plugins/data/<id>`（SA-348 裁決 4、FR-311-07）。路徑只由 `data_id` 規則算出；
/// 目錄若是符號連結，只移除連結，不動連結指向的目標。`update` 不呼叫此函式，資料保留。
/// `kept_ids` 為解除安裝後仍登記的外掛資料 id：`a.b` 與 `a-b` 換算後相同時，不刪除另一個外掛的資料（不警告）。
fn remove_data_dir(name: &str, kept_ids: &[String]) {
    let id = oh_my_moda_agent::plugin::data_id(name, true);
    if kept_ids.contains(&id) {
        return;
    }
    let Some(dir) = oh_my_moda_agent::plugin::data_dir_for(&id) else {
        return;
    };
    let Ok(meta) = std::fs::symlink_metadata(&dir) else {
        return;
    };
    let removed = if meta.file_type().is_symlink() {
        std::fs::remove_file(&dir)
    } else {
        std::fs::remove_dir_all(&dir)
    };
    if let Err(e) = removed {
        eprintln!("Warning: 外掛 '{}' 的資料目錄清理失敗：{e}", printable(name));
    }
}

pub(crate) fn run(plugin: String, purge: bool) {
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Error: PLG_UNINSTALL_READ 讀取外掛註冊失敗：{e}");
            std::process::exit(1);
        }
    };

    let Some(pos) = find_plugin(&reg, &plugin) else {
        eprintln!("Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 '{}'", printable(&plugin));
        std::process::exit(1);
    };
    let removed = reg.plugins.remove(pos);

    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_UNINSTALL_SAVE 儲存外掛註冊失敗：{e}");
        std::process::exit(1);
    }
    let kept_ids: Vec<String> = reg.plugins.iter().map(|p| oh_my_moda_agent::plugin::data_id(&p.name, true)).collect();
    remove_data_dir(&removed.name, &kept_ids);
    hook_notice::in_flight_note(removed.path.as_deref());

    // FR-063-05：完整移除外掛及其註冊資訊；連同 ~/.claude/skills/<name> 技能目錄一併清理，
    // 使其不再被載入（AC-063-05）。purge 旗標保留以相容既有介面，實際行為同為完整清除。
    let skills_dir = dirs::home_dir()
        .map(|home| home.join(".claude").join("skills").join(&plugin))
        .unwrap_or_else(|| PathBuf::from(format!(".skills/{}", plugin)));

    let plugin = printable(&plugin);
    if skills_dir.exists() {
        match std::fs::remove_dir_all(&skills_dir) {
            Ok(()) => println!("已移除外掛 '{}' 及其技能目錄與註冊資訊", plugin),
            Err(e) => eprintln!("Warning: 外掛 '{}' 註冊已移除，但技能目錄清理失敗：{}", plugin, e),
        }
    } else if purge {
        println!("已移除外掛 '{}' 的註冊資訊（技能目錄不存在）", plugin);
    } else {
        println!("已移除外掛 '{}' 的註冊資訊（其技能目錄尚保留於磁碟）", plugin);
    }
}
