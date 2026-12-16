use crate::*;
use super::state::{load_registry, save_registry};

pub(crate) fn run(plugin: String, _args: &Args, _mcp_config: &McpConfig) {
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Error: PLG_ENABLE_READ 讀取外掛註冊失敗：{e}");
            std::process::exit(1);
        }
    };

    match reg.plugins.iter_mut().find(|p| p.name == plugin) {
        Some(p) => {
            p.enabled = true;
            if let Err(e) = save_registry(&reg) {
                eprintln!("Error: PLG_ENABLE_SAVE 儲存外掛註冊失敗：{e}");
                std::process::exit(1);
            }
            println!("外掛 '{}' 已啟用", plugin);
        }
        None => {
            eprintln!("Error: PLG_ENABLE_NOT_FOUND 找不到外掛 '{}'，請先執行 'ommd plugin install {}'", plugin, plugin);
            std::process::exit(1);
        }
    }
}
