use crate::*;
use super::hook_notice;
use super::state::{find_plugin, load_registry, save_registry};
use oh_my_moda_config::printable::printable;

pub(crate) fn run(plugin: String, _args: &Args, _mcp_config: &McpConfig) {
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Error: PLG_ENABLE_READ 讀取外掛註冊失敗：{e}");
            std::process::exit(1);
        }
    };

    let Some(pos) = find_plugin(&reg, &plugin) else {
        eprintln!("Error: PLG_ENABLE_NOT_FOUND 找不到外掛 '{}'，請先執行 'ommd plugin install {}'", printable(&plugin), printable(&plugin));
        std::process::exit(1);
    };
    reg.plugins[pos].enabled = true;
    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_ENABLE_SAVE 儲存外掛註冊失敗：{e}");
        std::process::exit(1);
    }
    println!("外掛 '{}' 已啟用", printable(&plugin));
    hook_notice::in_flight_note(reg.plugins[pos].path.as_deref());
}
