use crate::*;
use oh_my_moda_agent::auth::{self, AuthManager};
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::process;

/// `ommd auth status [--json|--text]`
///
/// Prints the local authentication status. Read-only: no network request is
/// issued (NFR-221-04). Defaults to JSON; `--text` gives human-readable output.
/// The secret value is never included (NFR-221-01).
pub(crate) fn run(text: bool) {
    let report = Settings::load_with_report(false);
    let settings = &report.settings;
    let config_path = report.sources.first().map(|s| s.path.as_path());
    let provider = auth::active_provider(settings);

    let mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: cannot open credential store: {e}");
            process::exit(1);
        }
    };
    let credentials = mgr.list().unwrap_or_default();

    let source = auth::resolve_auth_source(settings, &credentials, &provider, config_path);
    let logged_in = source.logged_in();
    let method = source.method();
    let source_str = source.source_str();

    let credential_views: Vec<_> = credentials.iter().map(|c| c.view()).collect();

    if text {
        println!("Logged in: {}", logged_in);
        println!("Active provider: {provider}");
        println!("Method: {}", method.as_str());
        println!("Source: {source_str}");
        if !credential_views.is_empty() {
            println!("Credentials:");
            for v in &credential_views {
                println!("  - {} ({})", v.provider, v.method.as_str());
            }
        }
    } else {
        let output = json!({
            "loggedIn": logged_in,
            "activeProvider": provider,
            "method": method.as_str(),
            "source": source_str,
            "credentials": credential_views,
        });
        println!("{}", serde_json::to_string(&output).expect("serialize status"));
    }
}
