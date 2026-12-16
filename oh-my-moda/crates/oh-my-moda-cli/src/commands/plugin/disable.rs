use crate::*;
use super::state::{load_registry, save_registry};

pub(crate) fn run(plugin: String, _args: &Args, _mcp_config: &McpConfig) {
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Error: PLG_DISABLE_READ 讀取外掛註冊失敗：{e}");
            std::process::exit(1);
        }
    };

    match reg.plugins.iter_mut().find(|p| p.name == plugin) {
        Some(p) => {
            p.enabled = false;
            if let Err(e) = save_registry(&reg) {
                eprintln!("Error: PLG_DISABLE_SAVE 儲存外掛註冊失敗：{e}");
                std::process::exit(1);
            }
            println!("外掛 '{}' 已停用", plugin);
        }
        None => {
            eprintln!("Error: PLG_DISABLE_NOT_FOUND 找不到外掛 '{}'", plugin);
            std::process::exit(1);
        }
    }
}
