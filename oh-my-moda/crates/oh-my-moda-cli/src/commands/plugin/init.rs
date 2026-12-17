use crate::*;

pub(crate) fn run(directory: Option<String>, name: String, description: Option<String>, author: Option<String>) {
    // Actual plugin initialization logic
    let target_dir = match directory.as_deref() {
        // If directory is specified, use it (for backwards compatibility)
        Some(dir) => std::path::PathBuf::from(dir),
        // If no directory specified, use the default skills directory ~/.claude/skills/
        None => {
            dirs::home_dir()
                .map(|home| home.join(".claude").join("skills"))
                .unwrap_or_else(|| std::path::Path::new(".skills").to_path_buf())
        }
    };

    let plugin_name = name.as_str();
    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
    let plugin_author = author.as_deref().unwrap_or("Unknown");

    println!("Initializing new plugin project");
    println!("  Directory: {}", target_dir.display());
    println!("  Name: {}", plugin_name);
    println!("  Description: {}", plugin_description);
    println!("  Author: {}", plugin_author);

    // Create the plugin directory structure
    let plugin_dir = target_dir.join(plugin_name);
    let skill_md_path = plugin_dir.join("SKILL.md");

    // Create directories
    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
        eprintln!("Error: PLG_INIT_DIR {} 建立失敗：{}", plugin_dir.display(), e);
        std::process::exit(1);
    }

    // Create SKILL.md file
    let skill_md_content = format!(
        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
    );

    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
        eprintln!("Error: PLG_INIT_MANIFEST {} 寫入失敗：{}", skill_md_path.display(), e);
        std::process::exit(1);
    }

    println!("✓ Created plugin directory: {}", plugin_dir.display());
    println!("✓ Created SKILL.md: {}", skill_md_path.display());
    println!("\nPlugin initialization complete!");
    println!("To use your plugin:");
    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
    println!("  2. Install it with: ommd plugin install .");
}
