//! 互動模式載入 --plugin-dir 與 --plugin-url 外掛（safe mode 跳過）。
//!
//! 從 interactive.rs 拆出，降低單檔行數（AGENTS.md 模組化上限）。

use crate::*;
use std::process;

/// FR-044-02/03/04、FR-045-02/03/04：互動模式載入 --plugin-dir 與 --plugin-url 外掛（safe mode 跳過）。
pub(crate) fn load_interactive_plugins(
    agent: &mut Agent,
    args: &Args,
    plugin_zip: Option<&tempfile::NamedTempFile>,
) {
    if args.safe_mode {
        return;
    }
    if let Some(plugin_dir) = args.plugin_dir.as_deref() {
        match agent.load_plugin_dir(plugin_dir) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {plugin_dir}"),
            Err(e) => {
                eprintln!("Error: --plugin-dir {plugin_dir}: {e}");
                process::exit(1);
            }
        }
    }
    if let Some(zip) = plugin_zip {
        let path = zip.path().to_string_lossy().into_owned();
        let source = args.plugin_url.as_deref().unwrap_or(path.as_str());
        match agent.load_plugin_from(&path, source) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {source}"),
            Err(e) => {
                eprintln!("Error: --plugin-url {source}: {e}");
                process::exit(1);
            }
        }
    }
}
