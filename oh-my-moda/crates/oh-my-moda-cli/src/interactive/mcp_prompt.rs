//! Interactive mode: `/mcp__<server>__<prompt>` runs a server prompt locally.
//! Does not wait for the server; not connected → `Unknown command` (CC 2.1.358).

use oh_my_moda_agent::agent::Agent;
use std::io::Write;
use std::sync::Mutex;

/// Split the part after `/mcp__` (i.e. `<server>__<prompt> [args...]`) into
/// `(server, prompt_name)`. Server names never contain `__` (they are
/// normalized), so the first `__` splits the server from the rest; the first
/// whitespace after that separates the prompt name from its arguments.
fn split_prompt_name(full: &str) -> Option<(&str, &str)> {
    let (server, after) = full.split_once("__")?;
    let name = after.split_whitespace().next()?;
    (!server.is_empty() && !name.is_empty()).then_some((server, name))
}

/// Whether `input` looks like an MCP prompt command `/mcp__<server>__<prompt>`.
pub(super) fn is_mcp_prompt(input: &str) -> bool {
    input.strip_prefix("/mcp__").and_then(split_prompt_name).is_some()
}

/// Handle an MCP prompt command in interactive mode: run locally, print the
/// result, never send to the model. Returns `true` when handled.
pub(super) async fn handle(input: &str, agent: &std::sync::Arc<Mutex<Agent>>) -> bool {
    let Some(full) = input.strip_prefix("/mcp__") else { return false };
    let Some((server, name)) = split_prompt_name(full) else { return false };
    let agent = agent.lock().unwrap();
    let Some(session) = agent.mcp.as_ref() else { return false };
    // Interactive: do not wait for the server; not connected → Unknown command.
    // Collided names are withheld entirely (FR-314-07). Use the original server
    // and prompt names (command names normalize server names, e.g. `a.b` → `a_b`).
    let full = format!("mcp__{server}__{name}");
    let Some((orig_server, orig_name)) = session.prompt_server_and_name(&full) else {
        println!("Unknown command: {input}");
        return true;
    };
    let rest_start = "/mcp__".len() + server.len() + "__".len() + name.len();
    let rest = input[rest_start..].trim_start();
    match session.run_prompt_command(&orig_server, &orig_name, rest).await {
        Ok(text) => {
            let stdout = std::io::stdout();
            let mut lock = stdout.lock();
            let _ = lock.write_all(text.as_bytes());
            if !text.ends_with('\n') {
                let _ = writeln!(lock);
            }
            true
        }
        Err(e) => {
            eprintln!("ommd: {e}");
            true
        }
    }
}
