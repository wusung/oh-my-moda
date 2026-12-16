use crate::*;

pub(crate) fn run(plugin: String) {
    println!("Validating plugin: {}", plugin);

    // 驗證外掛；失敗時列出錯誤位置並以非零退出碼結束（FR-063-06 / AC-063-03）。
    match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
        Ok(count) => {
            println!("✓ Plugin '{}' is valid", plugin);
            println!("  Found {} skill(s)", count);
        }
        Err(e) => {
            println!("✗ Plugin '{}' validation failed: {}", plugin, e);
            std::process::exit(1);
        }
    }
}
