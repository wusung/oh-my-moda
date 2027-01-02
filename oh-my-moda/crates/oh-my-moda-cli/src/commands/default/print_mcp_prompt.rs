//! `-p`: `/mcp__<server>__<prompt>` runs a server prompt locally, without the
//! model (REQ-314 FR-314-13).

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_mcp::McpTimeouts;
use serde_json::Value;
use std::io::Write;

/// Split the part after `/mcp__` (i.e. `<server>__<prompt> [args...]`) into
/// `(server, prompt_name)`. Server names never contain `__` (they are
/// normalized), so the first `__` splits the server from the rest; the first
/// whitespace after that separates the prompt name from its arguments.
fn split_prompt_name(full: &str) -> Option<(&str, &str)> {
    let (server, after) = full.split_once("__")?;
    let name = after.split_whitespace().next()?;
    (!server.is_empty() && !name.is_empty()).then_some((server, name))
}

/// Handle an MCP prompt command under `-p`. Returns `true` when the command was
/// handled (the process should exit); `false` when it is a plain message.
pub(super) async fn handle(
    prompt: &str,
    agent: &Agent,
    output_format: &str,
    make_result: &dyn Fn(bool, &str, &str) -> Value,
    safe_mode: bool,
) -> bool {
    // Safe mode: treat MCP prompt commands as plain text, send to the model.
    if safe_mode {
        return false;
    }
    let Some(full) = prompt.strip_prefix("/mcp__") else { return false };
    let Some((server, name)) = split_prompt_name(full) else { return false };
    let Some(session) = agent.mcp.as_ref() else { return false };
    // Collided names are withheld entirely (FR-314-07). Use the original server
    // and prompt names (command names normalize server names, e.g. `a.b` → `a_b`).
    let full = format!("mcp__{server}__{name}");
    let Some((orig_server, orig_name)) = session.prompt_server_and_name(&full) else {
        return false;
    };
    // Wait for the server to finish connecting (or fail) before deciding whether
    // the command exists (FR-314-13). The deadline is MCP_TIMEOUT (startup).
    // Use the original server name (catalog is keyed by original name).
    let timeout = McpTimeouts::from_env().startup;
    if !session.wait_for_prompts(&orig_server, timeout).await {
        return false;
    }
    // Everything after `/mcp__<server>__<prompt_name>` is the argument tail.
    let rest_start = "/mcp__".len() + server.len() + "__".len() + name.len();
    let rest = prompt[rest_start..].trim_start();
    match session.run_prompt_command(&orig_server, &orig_name, rest).await {
        Ok(text) => {
            print_result(output_format, make_result, false, "success", &text);
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("ommd: {e}");
            std::process::exit(1);
        }
    }
}

fn print_result(
    output_format: &str,
    make_result: &dyn Fn(bool, &str, &str) -> Value,
    is_error: bool,
    subtype: &str,
    text: &str,
) {
    match output_format {
        "json" | "stream-json" => {
            let result = make_result(is_error, subtype, text.trim_end());
            println!("{}", result);
        }
        _ => {
            let stdout = std::io::stdout();
            let mut lock = stdout.lock();
            let _ = lock.write_all(text.as_bytes());
            if !text.ends_with('\n') {
                let _ = writeln!(lock);
            }
        }
    }
}
