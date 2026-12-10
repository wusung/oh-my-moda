use crate::*;

pub(crate) fn run(plugin: String) {
    // Actual plugin details logic
    println!("Showing details for plugin: {}", plugin);

    // Check if it's a URL
    if plugin.starts_with("http://") || plugin.starts_with("https://") {
        println!("Details for URL would require downloading the plugin first");
        println!("In a full implementation, this would:");
        println!("  1. Download the plugin from the URL");
        println!("  2. Extract it if it's a .zip file");
        println!("  3. Read and display detailed information");
    } else {
        // Treat as local path
        let plugin_path = std::path::Path::new(&plugin);
        if plugin_path.exists() {
            // Use the existing discovery function to get details
            match oh_my_moda_agent::plugin::discover(plugin_path) {
                Ok((skills, _tempdir)) => {
                    println!("✓ Plugin '{}' details:", plugin);
                    println!("  Type: Local directory");
                    println!("  Path: {}", plugin_path.display());
                    println!("  Found {} skill(s):", skills.len());
                    for skill in &skills {
                        println!("    - Name: {}", skill.name);
                        println!("      Description: {}", skill.description);
                        println!("      Dir: {}", skill.dir.display());
                        if let Some(script_path) = &skill.script_path {
                            println!("      Script: {}", script_path.display());
                        }
                        println!();
                    }
                }
                Err(e) => {
                    println!("✗ Failed to get details for plugin '{}': {}", plugin, e);
                }
            }
        } else {
            println!("✗ Plugin path '{}' does not exist", plugin);
        }
    }
}
