use crate::*;
use super::hook_notice;
use super::state::{load_registry, InstalledPlugin};
use oh_my_moda_config::printable::printable;

/// 決定 `details` 要讀取的路徑：本地存在的路徑優先；否則取註冊表條目的 `path`（安裝目錄，D-092）。
/// 條目沒有 `path`（例：`managed-redirect:*`）時回傳說明，不把安裝來源標籤（`source`）當路徑。
/// 註冊表查無此名稱時沿用輸入字串，由後續存在檢查回報。
fn resolve_show_path(plugin: &str, exists: bool, entry: Option<&InstalledPlugin>) -> Result<String, String> {
    if exists {
        return Ok(plugin.to_string());
    }
    match entry {
        None => Ok(plugin.to_string()),
        Some(p) => p.path.clone().ok_or_else(|| {
            format!("No install path recorded for plugin '{}' in registry", printable(plugin))
        }),
    }
}

pub(crate) fn run(plugin: String) {
    let plugin_path = std::path::Path::new(&plugin);
    let exists = plugin_path.exists();
    let entry = if exists {
        None
    } else {
        load_registry().ok().and_then(|reg| reg.plugins.into_iter().find(|p| p.name == plugin))
    };

    println!("Showing details for plugin: {}", printable(&plugin));
    let path_to_show = match resolve_show_path(&plugin, exists, entry.as_ref()) {
        Ok(path) => path,
        Err(msg) => {
            println!("✗ {msg}");
            std::process::exit(1);
        }
    };
    println!("  Path: {}", printable(&path_to_show));

    let plugin_path = std::path::Path::new(&path_to_show);
    if !plugin_path.exists() {
        println!("✗ Plugin path '{}' does not exist", printable(&path_to_show));
        std::process::exit(1);
    }

    match oh_my_moda_agent::plugin::discover(plugin_path) {
        Ok((skills, _tempdir)) => {
            // 預估 token 成本：以元件描述長度作為粗略估算（每個元件 ~150 token）。
            let estimated_tokens: usize = skills.iter()
                .map(|s| s.description.len() + s.name.len())
                .sum::<usize>() / 4 + skills.len() * 150;
            println!("✓ Plugin '{}' details:", printable(&plugin));
            println!("  Type: Local directory");
            println!("  Components: {} skill(s)", skills.len());
            println!("  Projected token cost: ~{}", estimated_tokens);
            for skill in &skills {
                println!("    - Name: {}", printable(&skill.name));
                println!("      Description: {}", printable(&skill.description));
                println!("      Dir: {}", printable(&skill.dir.display().to_string()));
                if let Some(script_path) = &skill.script_path {
                    println!("      Script: {}", printable(&script_path.display().to_string()));
                }
            }
            hook_notice::print_details(&path_to_show);
        }
        Err(e) => {
            println!("✗ Failed to get details for plugin '{}': {}", printable(&plugin), printable(&e.to_string()));
            std::process::exit(1);
        }
    }
}
