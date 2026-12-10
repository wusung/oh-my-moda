use crate::*;

pub(crate) fn run(plugin: String, purge: bool) {
    println!("Uninstalling plugin: {}", plugin);
    if purge {
        println!("Purging associated data");
    }
    // TODO: Implement actual plugin uninstallation logic
}
