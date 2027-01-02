//! `-p`: `/mcp__<server>__<prompt>` runs a server prompt locally, without the
//! model (REQ-314 FR-314-13).

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_mcp::McpTimeouts;
use serde_json::Value;
use std::io::Write;

/// Split `mcp__<server>__<prompt>` into `(server, prompt)`. Server names never
/// contain `__` (they are normalized), so the first `__` splits them.
fn split_prompt_name(full: &str) -> Option<(&str, &str)> {
    let rest = full.strip_prefix("mcp__")?;
    let (server, prompt) = rest.split_once("__")?;
    (!server.is_empty() && !prompt.is_empty()).then_some((server, prompt))
}

/// Handle an MCP prompt command under `-p`. Returns `true` when the command was
/// handled (the process should exit); `false` when it is a plain message.
pub(super) async fn handle(
    prompt: &str,
    agent: &Agent,
    output_format: &str,
    make_result: &dyn Fn(bool, &str, &str) -> Value,
) -> bool {
    let Some(full) = prompt.strip_prefix("/mcp__") else { return false };
    let Some((server, name)) = split_prompt_name(full) else { return false };
    let Some(session) = agent.mcp.as_ref() else { return false };
    // Wait for the server to finish connecting (or fail) before deciding whether
    // the command exists (FR-314-13). The deadline is MCP_TIMEOUT (startup).
    let timeout = McpTimeouts::from_env().startup;
    if !session.wait_for_prompts(server, timeout).await {
        return false;
    }
    // Collided names are withheld entirely (FR-314-07).
    let full = format!("mcp__{server}__{name}");
    if !session.prompt_command_names().iter().any(|n| n == &full) {
        return false;
    }
    // Everything after `/mcp__<server>__<prompt>` is the argument tail.
    let rest = &prompt[("/mcp__".len() + server.len() + "__".len() + name.len())..];
    match session.run_prompt_command(server, name, rest).await {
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
