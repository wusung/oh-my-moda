use crate::*;
use super::state::load_registry;
use oh_my_moda_agent::plugin::manifest_notes::ignored_fields;
use oh_my_moda_config::printable::printable;

pub(crate) fn run(verbose: bool, _args: &Args, _mcp_config: &McpConfig) {
    let reg = load_registry().unwrap_or_default();

    if reg.plugins.is_empty() {
        println!("No plugins installed");
        return;
    }

    println!("Installed plugins:");
    for p in &reg.plugins {
        let status = if p.enabled { "enabled" } else { "disabled" };
        let version = if p.version.is_empty() { String::new() } else { format!(" (v{})", printable(&p.version)) };
        println!("  - {}{version} [{status}] source={}", printable(&p.name), printable(&p.source));
        for note in p.path.iter().flat_map(|path| ignored_fields(std::path::Path::new(path))) {
            println!("      Note: ignored malformed field in {}: {}", printable(&note.file.display().to_string()), printable(&note.reason));
        }
        if verbose {
            println!("      installed_at: {}", printable(&p.installed_at));
        }
    }
}
