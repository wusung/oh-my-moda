use crate::*;
use super::state::load_registry;
use oh_my_moda_config::printable::printable;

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

    println!("Showing details for plugin: {}", printable(&plugin));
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
        }
        Err(e) => {
            println!("✗ Failed to get details for plugin '{}': {}", printable(&plugin), printable(&e.to_string()));
            std::process::exit(1);
        }
    }
}
