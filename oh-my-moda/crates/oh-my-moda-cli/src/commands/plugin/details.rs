use crate::*;
use super::state::load_registry;

pub(crate) fn run(plugin: String) {
    let plugin_path = std::path::Path::new(&plugin);

    // 決定要檢視的外掛來源：本地路徑優先，否則從註冊表中依名稱查找。
    let path_to_show = if plugin_path.exists() {
        plugin.to_string()
    } else {
        match load_registry() {
            Ok(reg) => reg.plugins.iter()
                .find(|p| p.name == plugin)
                .map(|p| p.source.clone())
                .unwrap_or_else(|| plugin.clone()),
            Err(_) => plugin.clone(),
        }
    };

    println!("Showing details for plugin: {}", plugin);
    println!("  Path: {}", path_to_show);

    let plugin_path = std::path::Path::new(&path_to_show);
    if !plugin_path.exists() {
        println!("✗ Plugin path '{}' does not exist", path_to_show);
        std::process::exit(1);
    }

    match oh_my_moda_agent::plugin::discover(plugin_path) {
        Ok((skills, _tempdir)) => {
            // 預估 token 成本：以元件描述長度作為粗略估算（每個元件 ~150 token）。
            let estimated_tokens: usize = skills.iter()
                .map(|s| s.description.len() + s.name.len())
                .sum::<usize>() / 4 + skills.len() * 150;
            println!("✓ Plugin '{}' details:", plugin);
            println!("  Type: Local directory");
            println!("  Components: {} skill(s)", skills.len());
            println!("  Projected token cost: ~{}", estimated_tokens);
            for skill in &skills {
                println!("    - Name: {}", skill.name);
                println!("      Description: {}", skill.description);
                println!("      Dir: {}", skill.dir.display());
                if let Some(script_path) = &skill.script_path {
                    println!("      Script: {}", script_path.display());
                }
            }
        }
        Err(e) => {
            println!("✗ Failed to get details for plugin '{}': {}", plugin, e);
            std::process::exit(1);
        }
    }
}
