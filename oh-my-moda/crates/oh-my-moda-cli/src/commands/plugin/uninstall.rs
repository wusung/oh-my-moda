use crate::*;
use super::state::{find_plugin, load_registry, save_registry};
use oh_my_moda_config::printable::printable;
use std::path::PathBuf;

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
    reg.plugins.remove(pos);

    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_UNINSTALL_SAVE 儲存外掛註冊失敗：{e}");
        std::process::exit(1);
    }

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
