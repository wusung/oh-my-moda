use crate::*;
use super::state::load_registry;

pub(crate) fn run(verbose: bool, _args: &Args, _mcp_config: &McpConfig) {
    let reg = load_registry().unwrap_or_default();

    if reg.plugins.is_empty() {
        println!("No plugins installed");
        return;
    }

    println!("Installed plugins:");
    for p in &reg.plugins {
        let status = if p.enabled { "enabled" } else { "disabled" };
        println!("  - {} (v{}) [{}] source={}", p.name, p.version, status, p.source);
        if verbose {
            println!("      installed_at: {}", p.installed_at);
        }
    }
}
