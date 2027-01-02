//! MCP prompts offered as `/mcp__<server>__<prompt>` commands (REQ-314 FR-314-06..14).
//!
//! Prompt names come from the servers' `prompts/list`. A prompt is invokable
//! only when its server is connected and declares the `prompts` capability.
//! Two servers offering the same full command name are both withheld (FR-314-07).

use super::catalog;
use super::McpSession;
use anyhow::{anyhow, Result};
use oh_my_moda_config::mcp_names::full_name;
use super::naming::original_name;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub(super) mod args;
pub(super) mod content;

/// One listed prompt with the name it is offered under.
#[derive(Debug, Clone)]
pub(super) struct NamedPrompt {
    /// Full command name `mcp__<server>__<prompt>` (server normalized, prompt verbatim).
    pub(super) name: String,
    pub(super) server: String,
    /// Original prompt name as sent by the server.
    pub(super) original: String,
    pub(super) definition: Value,
}

impl NamedPrompt {
    pub(super) fn original_name(&self) -> &str {
        &self.original
    }
}

/// All prompts currently offered, keyed by full command name. Prompts whose
/// full name collides across servers are omitted (both withheld, reported once).
pub(super) fn assigned(prompts: &BTreeMap<String, Vec<Value>>) -> (Vec<NamedPrompt>, Vec<String>) {
    let mut all: Vec<NamedPrompt> = Vec::new();
    for (server, definitions) in prompts {
        for definition in definitions.iter().filter(|d| !original_name(d).is_empty()) {
            let original = original_name(definition).to_string();
            let name = full_name(server, &original);
            all.push(NamedPrompt { name, server: server.clone(), original, definition: definition.clone() });
        }
    }
    let mut by_name: BTreeMap<&str, Vec<&NamedPrompt>> = BTreeMap::new();
    for p in &all {
        by_name.entry(&p.name).or_default().push(p);
    }
    let problems: Vec<String> = by_name
        .values()
        .filter(|same| same.len() > 1)
        .map(|same| {
            let owners: Vec<String> = same.iter().map(|p| format!("'{}' of server '{}'", p.original, p.server)).collect();
            format!("MCP prompts not registered: {} share the name '{}'", owners.join(", "), same[0].name)
        })
        .collect();
    let usable: Vec<NamedPrompt> = all
        .iter()
        .filter(|p| problem(&by_name[p.name.as_str()]).is_none())
        .cloned()
        .collect();
    (usable, problems)
}

fn problem(same: &[&NamedPrompt]) -> Option<String> {
    (same.len() > 1).then(|| {
        let owners: Vec<String> = same.iter().map(|p| format!("'{}' of server '{}'", p.original, p.server)).collect();
        format!("MCP prompts not registered: {} share the name '{}'", owners.join(", "), same[0].name)
    })
}

impl McpSession {
    /// The prompts of `server` as offered (original names), or empty when the
    /// server is not connected or does not offer prompts.
    pub fn prompt_names(&self, server: &str) -> Vec<String> {
        self.catalog.lock().unwrap().original_prompt_names(server)
    }

    /// Whether `server` is connected and offers at least one prompt.
    pub fn has_prompts(&self, server: &str) -> bool {
        !self.catalog.lock().unwrap().prompt_listing(server).is_empty()
    }

    /// All MCP prompt command names `mcp__<server>__<prompt>` offered in this
    /// session (server normalized, prompt verbatim), for `system/init`
    /// `slash_commands` (FR-314-13). Names that collide across servers are
    /// withheld entirely (FR-314-07).
    pub fn prompt_command_names(&self) -> Vec<String> {
        let catalog = self.catalog.lock().unwrap();
        let (usable, _problems) = assigned(&catalog.prompts);
        usable.iter().map(|p| p.name.clone()).collect()
    }

    /// Look up a prompt by its full command name `mcp__<server>__<prompt>`,
    /// returning the original server name and original prompt name. Command
    /// names use normalized server names, but catalog/pool lookups and `render`
    /// need the original names. Returns `None` when the command is not offered
    /// (e.g. withheld by collision or server not connected).
    pub fn prompt_server_and_name(&self, full: &str) -> Option<(String, String)> {
        let catalog = self.catalog.lock().unwrap();
        let (usable, _problems) = assigned(&catalog.prompts);
        usable.into_iter().find(|p| p.name == full).map(|p| (p.server.clone(), p.original.clone()))
    }

    /// `prompts/get` for one prompt of `server`, with `arguments` built from the
    /// user's positional arguments and the prompt's argument definitions.
    pub async fn get_prompt(&self, server: &str, prompt: &str, arguments: Value) -> Result<Value> {
        self.check_server(server)?;
        let client = self.pool.client(server).await?;
        let result = client.get_prompt(prompt, arguments).await?;
        Ok(result)
    }

    /// Wait until `prompts/list` has been attempted for `server` (it connected
    /// or failed), up to `timeout`. Returns whether the server is known.
    pub async fn wait_for_prompts(&self, server: &str, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let interval = Duration::from_millis(50);
        while Instant::now() < deadline {
            if self.catalog.lock().unwrap().prompts_loaded(server) {
                return true;
            }
            tokio::time::sleep(interval).await;
        }
        self.catalog.lock().unwrap().prompts_loaded(server)
    }

    /// The definition of one prompt of `server`, or `None` when not offered (FR-314-07).
    pub(super) fn prompt_definition(&self, server: &str, prompt: &str) -> Option<Value> {
        self.catalog
            .lock()
            .unwrap()
            .prompt_listing(server)
            .iter()
            .find(|d| original_name(d) == prompt)
            .cloned()
    }

    /// Run an `/mcp__<server>__<prompt>` command: parse `rest` into positional
    /// arguments, build `arguments` from the prompt's definitions, call
    /// `prompts/get` and render the result into conversation text. Returns
    /// `Err` with a user-facing message when a required argument is missing or
    /// the server fails (FR-314-09, 12).
    pub async fn run_prompt_command(&self, server: &str, prompt: &str, rest: &str) -> Result<String> {
        let positional = self::args::parse_positional(rest);
        let definition = self.prompt_definition(server, prompt).ok_or_else(|| {
            anyhow!("prompt '{prompt}' not found on server '{server}'")
        })?;
        let arg_defs = self::args::PromptArg::from_definition(&definition);
        let arguments = match self::args::build_arguments(&positional, &arg_defs)? {
            Some(arguments) => arguments,
            None => {
                let missing: Vec<&str> = arg_defs
                    .iter()
                    .skip(positional.len())
                    .filter(|a| a.required)
                    .map(|a| a.name.as_str())
                    .collect();
                let usage = arg_defs.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(" ");
                return Err(anyhow!(
                    "Missing required argument: {}. Usage: /mcp__{}___{} {}",
                    missing.join(", "),
                    server,
                    prompt,
                    usage
                ));
            }
        };
        let result = self.get_prompt(server, prompt, arguments).await?;
        Ok(self::content::render(server, &result))
    }
}

#[cfg(test)]
mod tests;
