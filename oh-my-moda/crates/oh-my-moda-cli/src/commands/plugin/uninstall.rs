use crate::*;
use super::state::{load_registry, save_registry};

pub(crate) fn run(plugin: String, purge: bool) {
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Error: PLG_UNINSTALL_READ 讀取外掛註冊失敗：{e}");
            std::process::exit(1);
        }
    };

    let before = reg.plugins.len();
    reg.plugins.retain(|p| p.name != plugin);

    if reg.plugins.len() == before {
        eprintln!("Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 '{}'", plugin);
        std::process::exit(1);
    }

    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_UNINSTALL_SAVE 儲存外掛註冊失敗：{e}");
        std::process::exit(1);
    }

    if purge {
        println!("已移除外掛 '{}' 及其所有關聯資料", plugin);
    } else {
        println!("已移除外掛 '{}'（其技能目錄尚保留於磁碟）", plugin);
    }
}
