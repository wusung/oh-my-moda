use crate::*;

/// Parse the --permission-prompts value; deprecated aliases print one deprecation line on stderr
/// (REQ-043 AC-043-08). Invalid values exit 1 with the allowed choices (AC-043-01, CC parity;
/// clap's own usage errors exit 2).
pub(crate) fn parse_permission_prompts(s: &str) -> Result<PermissionPrompts, String> {
    let value = PermissionPrompts::from_str_value(s).unwrap_or_else(|_| {
        eprintln!("error: option '--permission-prompts <target>' argument '{s}' is invalid. Allowed choices are host, none.");
        std::process::exit(1);
    });
    if let Some(note) = PermissionPrompts::deprecation(s) {
        eprintln!("{note}");
    }
    Ok(value)
}

/// Parse the --permission-prompt-tool value (`mcp__<server>__<tool>`, REQ-043 FR-043-04).
pub(crate) fn parse_permission_prompt_tool(s: &str) -> Result<String, String> {
    match oh_my_moda_config::permission_prompts::split_prompt_tool(s) {
        Some(_) => Ok(s.to_string()),
        None if s == "stdio" => Err("'stdio' (SDK control protocol) is not supported; use an MCP tool mcp__<server>__<tool>".into()),
        None => Err(format!("invalid permission prompt tool '{s}': expected mcp__<server>__<tool>")),
    }
}

/// Parse the --permission-mode value; old spellings print one deprecation line on stderr (SA-307).
/// Invalid values exit 1 with the allowed choices (CC parity; clap's own usage errors exit 2).
pub(crate) fn parse_permission_mode(s: &str) -> Result<PermissionMode, String> {
    let mode = PermissionMode::from_str_value(s).unwrap_or_else(|_| {
        eprintln!(
            "error: option '--permission-mode <mode>' argument '{s}' is invalid. \
             Allowed choices are acceptEdits, auto, bypassPermissions, manual, dontAsk, plan."
        );
        std::process::exit(1);
    });
    if let Some(note) = PermissionMode::flag_deprecation(s) {
        eprintln!("{note}");
    }
    Ok(mode)
}
