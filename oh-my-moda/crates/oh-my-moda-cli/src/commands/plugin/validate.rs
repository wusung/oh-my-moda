use crate::*;

pub(crate) fn run(plugin: String) {
    // Actual plugin validation logic
    println!("Validating plugin: {}", plugin);

    // Check if it's a URL
    if plugin.starts_with("http://") || plugin.starts_with("https://") {
        println!("URL validation would download and validate the plugin");
        println!("In a full implementation, this would:");
        println!("  1. Download the plugin from the URL");
        println!("  2. Extract it if it's a .zip file");
        println!("  3. Validate its structure (look for SKILL.md files)");
        println!("  4. Report any validation errors");
    } else {
        // Treat as local path
        let plugin_path = std::path::Path::new(&plugin);
        if plugin_path.exists() {
            // Use the existing validation function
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
        } else {
            std::process::exit(1);
            println!("✗ Plugin path '{}' does not exist", plugin);
        }
    }
}
