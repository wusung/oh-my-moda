use oh_my_moda_agent::plugin::mcp as agent_mcp;
use oh_my_moda_config::printable::printable;
use std::path::Path;

mod bin_warning;
mod catalog;
mod hooks;
mod manifests;
mod mcp;
mod output;

/// 驗證結果；訊息已含檔案與位置，逐行印到 stderr。
#[derive(Default)]
struct Report {
    errors: Vec<String>,
    warnings: Vec<String>,
}

pub(crate) fn run(path: String, strict: bool) {
    let p = Path::new(&path);
    let shown = printable(&path);
    let mut report = Report::default();
    let success = if p.is_file() {
        // 檔案路徑：只驗證該清單（FR-063-06 / AC-063-03、AC-063-15）。
        manifests::check_file(p, &mut report);
        hooks::check_file(p, &mut report);
        mcp::check_file(p, &mut report);
        format!("✓ '{shown}' is a valid manifest")
    } else if p.is_dir() {
        let count = check_dir(p, &path, &mut report);
        let mcp_count = agent_mcp::load(p).ok().map(|loaded| loaded.servers.len()).unwrap_or(0);
    let mut parts: Vec<String> = Vec::new();
    if count > 0 {
        parts.push(format!("{count} skill(s)"));
    }
    if mcp_count > 0 {
        parts.push(format!("{mcp_count} MCP server(s)"));
    }
    let found_text = if parts.is_empty() {
        "0 skill(s)".to_string()
    } else {
        parts.join(", ")
    };
    format!("✓ Plugin '{shown}' is valid\n  Found {found_text}")
    } else {
        eprintln!("Error: PLG_VALIDATE_NOT_FOUND 路徑不存在：{shown}");
        std::process::exit(1);
    };

    report.warnings.iter().chain(&report.errors).for_each(|line| eprintln!("{}", printable(line)));
    if !report.errors.is_empty() {
        std::process::exit(1);
    }
    println!("{success}");
    // SA-145：目錄（非 marketplace）輸出 Provides / Runs 區段，僅讀檔、不改退出碼。
    if p.is_dir() {
        let cat = catalog::collect(p);
        if !cat.is_marketplace {
            print!("{}", output::render_provides(&cat));
            print!("{}", output::render_runs(&cat));
            print!("{}", output::render_hosts(&cat));
        }
    }
    // --strict 時任何 warning 使退出碼非零（REQ-133）。
    if strict && !report.warnings.is_empty() {
        eprintln!("Error: PLG_VALIDATE_STRICT {shown} 有 {} 項 warning（--strict）", report.warnings.len());
        std::process::exit(1);
    }
}

/// 目錄路徑：先檢查清單，再檢查技能；兩者的錯誤都列出（D-264）。回傳技能數量。
fn check_dir(dir: &Path, path: &str, report: &mut Report) -> usize {
    let has_manifest = manifests::check_dir(dir, report);
    let has_hooks = hooks::check_dir(dir, report);
    let has_mcp = mcp::check_dir(dir, report);
    let skills = if has_manifest || has_hooks || has_mcp {
        oh_my_moda_agent::plugin::validate_optional_skills(path)
    } else {
        oh_my_moda_agent::plugin::validate_plugin_dir(path)
    };
    // REQ-133：bin/ 內有檔案時發出 warning。
    report.warnings.extend(bin_warning::check(dir));
    skills.unwrap_or_else(|e| {
        report.errors.push(format!("Error: PLG_VALIDATE {path} 驗證失敗：{e}"));
        0
    })
}
