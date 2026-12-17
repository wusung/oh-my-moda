use crate::*;
use serde::Serialize;
use std::path::PathBuf;

/// 寫入 plugin 目錄的合法 manifest（供 `ommd plugin install` 與 skills 自動載入識別）。
#[derive(Serialize)]
struct PluginManifest {
    name: String,
    version: String,
    description: String,
    author: String,
}

pub(crate) fn run(name: String, directory: Option<String>, description: Option<String>, author: Option<String>) {
    let plugin_name = name.as_str();
    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
    let plugin_author = author.as_deref().unwrap_or("Unknown");

    // 預設於 ~/.claude/skills/<name>/ 建立外掛（REQ-063 AC-063-04 / FR-063-08）。
    let skills_default = dirs::home_dir()
        .map(|home| home.join(".claude").join("skills"))
        .unwrap_or_else(|| PathBuf::from(".skills"));
    let target_dir = match directory.as_deref() {
        Some(dir) => PathBuf::from(dir),
        None => skills_default,
    };

    println!("Initializing new plugin project");
    println!("  Directory: {}", target_dir.display());
    println!("  Name: {}", plugin_name);
    println!("  Description: {}", plugin_description);
    println!("  Author: {}", plugin_author);

    let plugin_dir = target_dir.join(plugin_name);
    let skill_md_path = plugin_dir.join("SKILL.md");
    let manifest_path = plugin_dir.join("plugin.json");

    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
        eprintln!("Error: PLG_INIT_DIR {} 建立失敗：{}", plugin_dir.display(), e);
        std::process::exit(1);
    }

    let skill_md_content = format!(
        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
    );

    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
        eprintln!("Error: PLG_INIT_MANIFEST {} 寫入失敗：{}", skill_md_path.display(), e);
        std::process::exit(1);
    }

    let manifest = PluginManifest {
        name: plugin_name.to_string(),
        version: "0.1.0".to_string(),
        description: plugin_description.to_string(),
        author: plugin_author.to_string(),
    };
    let manifest_content = serde_json::to_string_pretty(&manifest).expect("plugin manifest 序列化不應失敗");
    if let Err(e) = std::fs::write(&manifest_path, manifest_content) {
        eprintln!("Error: PLG_INIT_MANIFEST {} 寫入失敗：{}", manifest_path.display(), e);
        std::process::exit(1);
    }

    println!("✓ Created plugin directory: {}", plugin_dir.display());
    println!("✓ Created SKILL.md: {}", skill_md_path.display());
    println!("✓ Created plugin.json manifest: {}", manifest_path.display());
    println!("\nPlugin initialization complete!");
    println!("To use your plugin:");
    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
    println!("  2. Install it with: ommd plugin install .");
}
