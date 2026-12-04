use oh_my_moda_model::traits::{Model, Generation, ToolCall};
use crate::tool::Tool;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::any::Any;
use std::io::Write;
use serde_json::{json, Value, to_string};
use oh_my_moda_hooks::Hooks;
use futures::{Stream, StreamExt};
use std::pin::Pin;
use tokio::task;
use std::time::Duration;
use anyhow::{Context, Error};
use std::future::Future;

/// The AgenticLoop struct holds the model and tools and runs the loop.
pub struct AgenticLoop {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
    /// Pending tool call IDs from the last assistant message, to be matched with tool result messages.
    pending_tool_call_ids: Vec<String>,
    /// Application settings
    pub settings: Arc<Settings>,
    /// Hooks manager
    hooks: Hooks,
    /// Optional system prompt to be sent as the first message with role="system"
    system_prompt: Option<String>,
}

impl AgenticLoop {
    /// Create a new AgenticLoop with the given model, tools, and settings.
    pub fn new(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
    ) -> Self {
        let hooks = Hooks::new(settings.as_ref().clone());
        Self { model, tools, settings, pending_tool_call_ids: Vec::new(), hooks, system_prompt: None }
    }

    /// Create a new AgenticLoop with the given model, tools, settings, and system prompt.
    pub fn with_system_prompt(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
        system_prompt: Option<String>,
    ) -> Self {
        let hooks = Hooks::new(settings.as_ref().clone());
        Self {
            model,
            tools,
            settings,
            pending_tool_call_ids: Vec::new(),
            hooks,
            system_prompt,
        }
    }

    /// Check if a tool requires permission based on current permission mode
    fn check_permission(&self, tool_name: &str, _tool_args: &Value) -> Result<bool, anyhow::Error> {
        let mode = &self.settings.permissions.mode;

        // BypassPermissions mode allows everything without checking
        if matches!(mode, PermissionMode::BypassPermissions) {
            return Ok(false); // No permission needed
        }

        // DontAsk mode allows everything without prompting (but still counts as "allowed")
        if matches!(mode, PermissionMode::DontAsk) {
            return Ok(false); // No permission needed
        }

        // Plan mode doesn't execute anything
        if matches!(mode, PermissionMode::Plan) {
            return Ok(true); // Indicate we should not execute (need to "ask" but will deny)
        }

        // For other modes, we need to check based on tool type
        let is_file_edit = matches!(tool_name, "write" | "edit");

        match mode {
            PermissionMode::Manual => {
                // Manual mode requires asking for all tools
                Ok(true) // Indicates we need to ask permission
            }
            PermissionMode::AcceptEdits => {
                // AcceptEdits: auto-allow file edits, ask for others
                Ok(!is_file_edit) // Ask permission for non-file-edit tools
            }
            PermissionMode::Auto => {
                // Auto mode: decide based on tool type
                // For now, we'll treat Bash as needing approval, file ops as auto
                // This is a simplified implementation - in reality this would be more sophisticated
                Ok(matches!(tool_name, "bash")) // Ask permission for bash, auto-allow others
            }
            _ => Ok(false), // Default to not asking (shouldn't happen with proper defaults)
        }
    }

    /// Get a human-readable description of what a tool call will do
    fn get_tool_description(&self, tool_name: &str, tool_args: &Value) -> String {
        match tool_name {
            "bash" => {
                if let Some(command) = tool_args.get("command").and_then(|v| v.as_str()) {
                    format!("Execute bash command: {}", command)
                } else {
                    "Execute bash command".to_string()
                }
            }
            "write" => {
                if let Some(path) = tool_args.get("path").and_then(|v| v.as_str()) {
                    format!("Write to file: {}", path)
                } else {
                    "Write to file".to_string()
                }
            }
            "edit" => {
                if let Some(path) = tool_args.get("path").and_then(|v| v.as_str()) {
                    format!("Edit file: {}", path)
                } else {
                    "Edit file".to_string()
                }
            }
            _ => format!("Execute tool: {}", tool_name),
        }
    }

    /// Prompt the user for permission to execute a tool
    async fn prompt_permission(&self, description: &str) -> Result<bool, anyhow::Error> {
        // Permission prompts target selects who answers the prompt.
        match self.settings.permissions.prompts {
            PermissionPrompts::Auto => {
                println!("\nPermission auto-approved (--permission-prompts auto): {}", description);
                return Ok(true);
            }
            PermissionPrompts::Deny => {
                eprintln!("\nPermission auto-denied (--permission-prompts deny): {}", description);
                return Ok(false);
            }
            PermissionPrompts::User => {}
        }

        loop {
            // Prompt the user
            println!("\nPermission required for: {}", description);
            print!("Allow this action? [y/n]: ");
            let _ = std::io::stdout().flush();

            // Read user input
            let _ = std::io::stdout().flush();
            let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
                let mut input = String::new();
                let n = std::io::stdin().read_line(&mut input)?;
                Ok((n, input))
            }).await?;

            // EOF on stdin (non-interactive environments) defaults to deny.
            let input = match read_result {
                Ok((0, _)) => {
                    eprintln!("stdin closed; denying permission by default");
                    return Ok(false);
                }
                Ok((_, input)) => input.trim().to_lowercase(),
                Err(_) => return Ok(false),
            };

            match input.as_str() {
                "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => {
                    println!("Please enter 'y' for yes or 'n' for no.");
                }
            }
        }
    }

    /// Convert internal message format to OpenAI message format
    fn format_messages_for_openai(&self, messages: &[Generation]) -> String {
        let mut openai_messages = Vec::new();

        for (i, msg) in messages.iter().enumerate() {
            if !msg.tool_calls.is_empty() {
                // Assistant message with tool calls
                let mut assistant_message = serde_json::Map::new();
                assistant_message.insert("role".to_string(), json!("assistant"));
                assistant_message.insert("content".to_string(), json!(msg.text));

                let mut tool_calls = Vec::new();
                for tool_call in &msg.tool_calls {
                    let mut tc = serde_json::Map::new();
                    tc.insert("id".to_string(), json!(&tool_call.id));
                    tc.insert("type".to_string(), json!("function"));
                    let mut function = serde_json::Map::new();
                    function.insert("name".to_string(), json!(&tool_call.name));
                    // OpenAI wire format: `arguments` is a JSON string. If the
                    // args are already a string, use it verbatim (no double-encode).
                    let arguments = match &tool_call.args {
                        Value::String(s) => Value::String(s.clone()),
                        other => Value::String(
                            serde_json::to_string(other).unwrap_or_else(|_| "null".to_string()),
                        ),
                    };
                    function.insert("arguments".to_string(), arguments);
                    tc.insert("function".to_string(), json!(function));
                    tool_calls.push(json!(tc));
                }
                assistant_message.insert("tool_calls".to_string(), json!(tool_calls));

                openai_messages.push(json!(assistant_message));
            } else {
                // Check if this is a tool result message with prefix
                let mut role = "user";  // Default to user role
                if i == 0 && self.system_prompt.is_some() {
                    // First message is system prompt (only when self.system_prompt is set)
                    role = "system";
                }
                let mut content = msg.text.clone();
                let mut tool_call_id = None;
                if let Some(stripped) = msg.text.strip_prefix("\x00TOOL_CALL_ID:") {
                    if let Some(pos) = stripped.find('\n') {
                        let id = &stripped[..pos];
                        content = stripped[pos+1..].to_string();
                        role = "tool";
                        tool_call_id = Some(id.to_string());
                    }
                }

                let mut message = serde_json::Map::new();
                message.insert("role".to_string(), json!(role));
                message.insert("content".to_string(), json!(content));
                if let Some(id) = tool_call_id {
                    message.insert("tool_call_id".to_string(), json!(id));
                }

                openai_messages.push(json!(message));
            }
        }

        to_string(&openai_messages).unwrap_or_else(|_| "[]".to_string())
    }

    /// Run the agentic loop with the given prompt and optional global tool arguments.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    pub async fn run(&mut self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        // Initialize messages
        let mut messages = Vec::new();

        // Insert system prompt as the first message if present
        if let Some(system_prompt) = &self.system_prompt {
            messages.push(Generation {
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }

        // Add user prompt
        messages.push(Generation {
            text: prompt,
            tool_calls: Vec::new(),
        });

        // We'll set a maximum number of iterations to avoid infinite loops.
        let max_iterations = 10;
        for _ in 0..max_iterations {
            // Format messages for the model API
            let formatted_prompt = self.format_messages_for_openai(&messages);

            // Collect tool definitions for the model
            let mut tool_definitions = Vec::new();
            for (_name, tool) in &self.tools {
                tool_definitions.push(json!({
                    "type": "function",
                    "function": {
                        "name": tool.name(),
                        "description": tool.description(),
                        "parameters": tool.input_schema()
                    }
                }));
            }

            // Generate a response from the model with tool definitions
            let generation = self.model.generate(
                &formatted_prompt,
                Some(tool_definitions)
            ).await?;

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                // Add the assistant's message with tool calls
                messages.push(Generation {
                    text: generation.text.clone(),
                    tool_calls: generation.tool_calls.clone(),
                });
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);

                    // Check permissions before executing tool
                    let needs_permission = self.check_permission(&tool_call.name, &tool_call.args)?;

                    if needs_permission {
                        let description = self.get_tool_description(&tool_call.name, &tool_call.args);
                        match self.prompt_permission(&description).await? {
                            true => {
                                // User granted permission, proceed with tool execution
                            }
                            false => {
                                // User denied permission
                                let denied_msg = format!("Permission denied for tool {}: {}", tool_call.name, description);
                                // Execute tool-error hooks for consistency
                                let hooks = self.settings.hooks.hooks.clone();
                                if let Some(commands) = hooks.get("tool-error") {
                                    for command in commands {
                                        let tool_name = tool_call.name.clone();
                                        let tool_args = tool_call.args.clone();
                                        let error_msg = denied_msg.clone();
                                        let tool_args_json = to_string(&tool_args).unwrap_or_default();
                                        let env_vars = [
                                            ("HOOK_TYPE", "tool-error"),
                                            ("TOOL_NAME", &tool_name),
                                            ("TOOL_ARGS", &tool_args_json),
                                            ("ERROR_MESSAGE", &error_msg),
                                        ];
                                        if let Err(e) = self.execute_hook_command(command, &env_vars).await {
                                            eprintln!("Warning: tool-error hook failed: {}", e);
                                        }
                                    }
                                }
                                // Add error as a tool message
                                messages.push(Generation {
                                    text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, denied_msg),
                                    tool_calls: Vec::new(),
                                });
                                tool_results.push(denied_msg);
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                    }

                    // If we're in plan mode, don't execute
                    if matches!(self.settings.permissions.mode, PermissionMode::Plan) {
                        let plan_msg = format!("Tool {} execution planned (not executed due to plan mode)", tool_call.name);
                        messages.push(Generation {
                            text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg),
                            tool_calls: Vec::new(),
                        });
                        tool_results.push(plan_msg);
                        continue;
                    }

                    if let Some(tool) = self.tools.get(&tool_call.name) {
                        // Merge global arguments into tool call arguments
                        let mut merged_args = tool_call.args.clone();
                        if let Some(global_args) = &arguments {
                            if let Some(tool_args) = merged_args.as_object_mut() {
                                if let Some(global_obj) = global_args.as_object() {
                                    for (k, v) in global_obj {
                                        tool_args.entry(k.clone()).or_insert_with(|| v.clone());
                                    }
                                }
                            }
                        }

                        // Clone args for hooks
                        let merged_args_clone = merged_args.clone();
                        // Run pre-tool hooks
                        let pre_tool_context = json!({
                            "tool": tool_call.name,
                            "args": merged_args_clone,
                            "session": {
                                "pending_tool_calls": self.pending_tool_call_ids,
                            }
                        });
                        if let Err(e) = self.hooks.run("preTool", pre_tool_context).await {
                            eprintln!("Warning: pre-tool hook failed: {}", e);
                        }

                        // Execute the tool
                        let result = match tool.invoke(merged_args).await {
                            Ok(res) => {
                                // Run post-tool hooks on success
                                let post_tool_context = json!({
                                    "tool": tool_call.name,
                                    "args": merged_args_clone,
                                    "result": res,
                                    "session": {
                                        "pending_tool_calls": self.pending_tool_call_ids,
                                    }
                                });
                                if let Err(e) = self.hooks.run("postTool", post_tool_context).await {
                                    eprintln!("Warning: post-tool hook failed: {}", e);
                                }
                                res
                            }
                            Err(e) => {
                                // Run tool-error hooks on failure
                                let error_context = json!({
                                    "tool": tool_call.name,
                                    "args": merged_args_clone,
                                    "error": format!("{:#}", e),
                                    "session": {
                                        "pending_tool_calls": self.pending_tool_call_ids,
                                    }
                                });
                                if let Err(hook_err) = self.hooks.run("toolError", error_context).await {
                                    eprintln!("Warning: tool-error hook failed: {}", hook_err);
                                }
                                // Continue the main flow instead of propagating the error
                                json!({"error": format!("{:#}", e)})
                            }
                        };

                        // Add tool result as a tool message
                        messages.push(Generation {
                            text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, result.to_string()),
                            tool_calls: Vec::new(),
                        });
                        tool_results.push(format!("Tool {} executed", tool_call.name));
                    } else {
                        // Add error as a tool message
                        let error_msg = format!("Tool {} not found", tool_call.name);
                        // Run tool-error hooks for tool not found
                        let error_context = json!({
                            "tool": tool_call.name,
                            "args": tool_call.args.clone(),
                            "error": error_msg,
                            "session": {
                                "pending_tool_calls": self.pending_tool_call_ids,
                            }
                        });
                        if let Err(e) = self.hooks.run("toolError", error_context).await {
                            eprintln!("Warning: tool-error hook failed: {}", e);
                        }
                        messages.push(Generation {
                            text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, error_msg),
                            tool_calls: Vec::new(),
                        });
                        tool_results.push(error_msg);
                    }
                }
            } else {
                // No tool calls, we assume the model has returned a final answer.
                return Ok(generation.text);
            }
        }

        Err(anyhow::anyhow!("Agentic loop exceeded maximum iterations"))
    }

    /// Run the agentic loop with streaming output via callback.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `callback` function is called with each chunk of output as it's generated.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    pub async fn run_streaming<F>(&mut self, prompt: String, arguments: Option<serde_json::Value>, mut callback: F) -> Result<String, anyhow::Error>
    where
        F: FnMut(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send,
    {
        // Initialize messages
        let mut messages = Vec::new();

        // Insert system prompt as the first message if present
        if let Some(system_prompt) = &self.system_prompt {
            messages.push(Generation {
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }

        // Add user prompt
        messages.push(Generation {
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });

        // We'll set a maximum number of iterations to avoid infinite loops.
        let max_iterations = 10;
        for _ in 0..max_iterations {
            // Format messages for the model API
            let formatted_prompt = self.format_messages_for_openai(&messages);

            // Collect tool definitions for the model
            let mut tool_definitions = Vec::new();
            for (_name, tool) in &self.tools {
                tool_definitions.push(json!({
                    "type": "function",
                    "function": {
                        "name": tool.name(),
                        "description": tool.description(),
                        "parameters": tool.input_schema()
                    }
                }));
            }

            // Generate a response from the model with tool definitions
            let generation = self.model.generate(
                &formatted_prompt,
                Some(tool_definitions)
            ).await?;

            // Send the model's text response to the callback
            if !generation.text.is_empty() {
                callback(generation.text.clone());
            }

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                // Add the assistant's message with tool calls
                messages.push(Generation {
                    text: generation.text.clone(),
                    tool_calls: generation.tool_calls.clone(),
                });
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);

                    // Check permissions before executing tool
                    let needs_permission = self.check_permission(&tool_call.name, &tool_call.args)?;

                    if needs_permission {
                        let description = self.get_tool_description(&tool_call.name, &tool_call.args);
                        match self.prompt_permission(&description).await? {
                            true => {
                                // User granted permission, proceed with tool execution
                            }
                            false => {
                                // User denied permission
                                let denied_msg = format!("Permission denied for tool {}: {}", tool_call.name, description);
                                // Execute tool-error hooks for consistency
                                let hooks = self.settings.hooks.hooks.clone();
                                if let Some(commands) = hooks.get("tool-error") {
                                    for command in commands {
                                        let tool_name = tool_call.name.clone();
                                        let tool_args = tool_call.args.clone();
                                        let error_msg = denied_msg.clone();
                                        let tool_args_json = to_string(&tool_args).unwrap_or_default();
                                        let env_vars = [
                                            ("HOOK_TYPE", "tool-error"),
                                            ("TOOL_NAME", &tool_name),
                                            ("TOOL_ARGS", &tool_args_json),
                                            ("ERROR_MESSAGE", &error_msg),
                                        ];
                                        if let Err(e) = self.execute_hook_command(command, &env_vars).await {
                                            eprintln!("Warning: tool-error hook failed: {}", e);
                                        }
                                    }
                                }
                                // Add error as a tool message
                                messages.push(Generation {
                                    text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, denied_msg),
                                    tool_calls: Vec::new(),
                                });
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, denied_msg)).await;
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                    }

                    // If we're in plan mode, don't execute
                    if matches!(self.settings.permissions.mode, PermissionMode::Plan) {
                        let plan_msg = format!("Tool {} execution planned (not executed due to plan mode)", tool_call.name);
                        messages.push(Generation {
                            text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg),
                            tool_calls: Vec::new(),
                        });
                        tool_results.push(plan_msg.clone());
                        callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg)).await;
                        continue;
                    }

                    if let Some(tool) = self.tools.get(&tool_call.name) {
                        // Merge global arguments into tool call arguments
                        let mut merged_args = tool_call.args.clone();
                        if let Some(global_args) = &arguments {
                            if let Some(tool_args) = merged_args.as_object_mut() {
                                if let Some(global_obj) = global_args.as_object() {
                                    for (k, v) in global_obj {
                                        tool_args.entry(k.clone()).or_insert_with(|| v.clone());
                                    }
                                }
                            }
                        }

                        // Clone args for hooks
                        let merged_args_clone = merged_args.clone();
                        // Run pre-tool hooks
                        let pre_tool_context = json!({
                            "tool": tool_call.name,
                            "args": merged_args_clone,
                            "session": {
                                "pending_tool_calls": self.pending_tool_call_ids,
                            }
                        });
                        if let Err(e) = self.hooks.run("preTool", pre_tool_context).await {
                            eprintln!("Warning: pre-tool hook failed: {}", e);
                        }

                        // Execute the tool
                        let result = match tool.invoke(merged_args).await {
                            Ok(res) => {
                                // Run post-tool hooks on success
                                let post_tool_context = json!({
                                    "tool": tool_call.name,
                                    "args": merged_args_clone,
                                    "result": res,
                                    "session": {
                                        "pending_tool_calls": self.pending_tool_call_ids,
                                    }
                                });
                                if let Err(e) = self.hooks.run("postTool", post_tool_context).await {
                                    eprintln!("Warning: post-tool hook failed: {}", e);
                                }
                                res
                            }
                            Err(e) => {
                                // Run tool-error hooks on failure
                                let error_context = json!({
                                    "tool": tool_call.name,
                                    "args": merged_args_clone,
                                    "error": format!("{:#}", e),
                                    "session": {
                                        "pending_tool_calls": self.pending_tool_call_ids,
                                    }
                                });
                                if let Err(hook_err) = self.hooks.run("toolError", error_context).await {
                                    eprintln!("Warning: tool-error hook failed: {}", hook_err);
                                }
                                // Continue the main flow instead of propagating the error
                                json!({"error": format!("{:#}", e)})
                            }
                        };

                        // Add tool result as a tool message
                        let result_str = result.to_string();
                        messages.push(Generation {
                            text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, result_str),
                            tool_calls: Vec::new(),
                        });
                        tool_results.push(format!("Tool {} executed", tool_call.name));
                        callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, result_str)).await;
                    } else {
                        // Add error as a tool message
                        let error_msg = format!("Tool {} not found", tool_call.name);
                        // Run tool-error hooks for tool not found
                        let error_context = json!({
                            "tool": tool_call.name,
                            "args": tool_call.args.clone(),
                            "error": error_msg,
                            "session": {
                                "pending_tool_calls": self.pending_tool_call_ids,
                            }
                        });
                        if let Err(e) = self.hooks.run("toolError", error_context).await {
                            eprintln!("Warning: tool-error hook failed: {}", e);
                        }
                        messages.push(Generation {
                            text: format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, error_msg),
                            tool_calls: Vec::new(),
                        });
                        tool_results.push(error_msg.clone());
                        callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, error_msg)).await;
                    }
                }
            } else {
                // No tool calls, we assume the model has returned a final answer.
                // Return the accumulated text
                let mut full_output = prompt;
                full_output.push_str("\n");
                full_output.push_str(&generation.text);
                return Ok(full_output);
            }
        }

        Err(anyhow::anyhow!("Agentic loop exceeded maximum iterations"))
    }

    /// Execute a hook command with the given environment variables.
    async fn execute_hook_command(&self, command: &str, env_vars: &[(&str, &str)]) -> Result<(), anyhow::Error> {
        // We'll use tokio::task::spawn_blocking to run the blocking command
        let command_str = command.to_string();
        let env_vars_clone: Vec<(String, String)> = env_vars.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();

        tokio::task::spawn_blocking(move || {
            let mut cmd = std::process::Command::new("sh");
            cmd.arg("-c");
            cmd.arg(&command_str);

            // Set environment variables
            for (key, value) in &env_vars_clone {
                cmd.env(key, value);
            }

            // We don't care about the output for hooks? But we might want to log it.
            // We'll capture output and log if there's an error.
            let output = cmd.output()
                .map_err(|e| anyhow::anyhow!("Failed to execute hook command: {}", e))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(anyhow::anyhow!(
                    "Hook command failed with status {}: {}",
                    output.status,
                    stderr
                ));
            }
            Ok(())
        })
        .await
        .map_err(|e| anyhow::anyhow!("Tokio task join error: {}", e))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_model::traits::{Generation, Model, ToolCall};
    use serde_json::{json, Value};
    use async_trait::async_trait;
    use std::collections::HashMap;
    use std::sync::Arc;
    use futures::{Stream, StreamExt};
    use std::pin::Pin;
    use std::sync::Mutex;

    struct MockModel {
        responses: Vec<Generation>,
        call_count: AtomicUsize,
    }

    #[async_trait]
    impl Model for MockModel {
        async fn generate(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<Generation, anyhow::Error> {
            let idx = self.call_count.load(Ordering::Relaxed);
            if idx < self.responses.len() {
                let resp = self.responses[idx].clone();
                self.call_count.store(idx + 1, Ordering::Relaxed);
                Ok(resp)
            } else {
                // Default response if we run out of predefined responses
                Ok(Generation {
                    text: "I'm not sure how to help with that.".to_string(),
                    tool_calls: Vec::new(),
                })
            }
        }

        async fn stream(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<
            Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
            anyhow::Error,
        > {
            // For simplicity, we'll just convert our generate response to a stream
            let generation = self.generate(_prompt, _tools).await?;
            let stream = futures::stream::once(async move { Ok(oh_my_moda_model::traits::GenerationChunk {
                text: Some(generation.text),
                tool_calls: Some(generation.tool_calls),
            }) });
            Ok(Box::pin(stream))
        }
    }

    // Simple test tool that returns a fixed response
    struct TestTool;

    #[async_trait]
    impl Tool for TestTool {
        fn name(&self) -> &'static str {
            "test_tool"
        }

        fn description(&self) -> &'static str {
            "A test tool for verification"
        }

        fn input_schema(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "input": {
                        "type": "string",
                        "description": "Input to process"
                    }
                },
                "required": ["input"]
            })
        }

        async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let input = args.get("input")
            .and_then(|v| v.as_str())
            .unwrap_or("default");
        Ok(json!({
            "result": format!("Processed: {}", input),
            "tool": "test_tool"
        }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
    }

    #[tokio::test]
    async fn test_tool_calling_flow() {
        // Create a mock model that will:
        // 1. First call: return a tool call to test_tool
        // 2. Second call: return a final answer after seeing the tool result
        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use the test tool
                Generation {
                    text: "I'll use the test tool to process this input.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "test_tool".to_string(),
                        args: json!({ "input": "hello world" }),
                    }],
                },
                // Second response: final answer after seeing tool result
                Generation {
                    text: "The test tool processed 'hello world' and returned: Processed: hello world".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        // Create agentic loop with mock model and test tool
        let mut tools = HashMap::new();
        tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);

        // Create default settings with no permission prompts
        let mut settings_mut = Settings::default();
        settings_mut.permissions.mode = PermissionMode::DontAsk;
        let settings = Arc::new(settings_mut);

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Run the agentic loop
        let result = loop_.run("Please use the test tool to process 'hello world'.".to_string(), None).await;

        // Verify the result
        assert!(result.is_ok());
        let final_text = result.unwrap();

        // Check that the final answer incorporates the tool result
        assert!(final_text.contains("Processed: hello world"));
        assert!(final_text.contains("test tool"));
    }

    #[tokio::test]
    async fn test_permission_checking() {
        // Test with manual mode (should require permission)
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::Manual;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Test permission checking - manual mode should require permission for all tools
        assert!(loop_.check_permission("bash", &json!({})).unwrap());
        assert!(loop_.check_permission("write", &json!({})).unwrap());

        // Test with acceptEdits mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::AcceptEdits;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // acceptEdits: should NOT require permission for file edits, SHOULD for others
        assert!(!loop_.check_permission("write", &json!({})).unwrap()); // File edit - no permission needed
        assert!(!loop_.check_permission("edit", &json!({})).unwrap()); // File edit - no permission needed
        assert!(loop_.check_permission("bash", &json!({})).unwrap()); // Not file edit - permission needed

        // Test with bypassPermissions mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::BypassPermissions;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // bypassPermissions: should NOT require permission for anything
        assert!(!loop_.check_permission("bash", &json!({})).unwrap());
        assert!(!loop_.check_permission("write", &json!({})).unwrap());

        // Test with dontAsk mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::DontAsk;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // dontAsk: should NOT require permission for anything
        assert!(!loop_.check_permission("bash", &json!({})).unwrap());
        assert!(!loop_.check_permission("write", &json!({})).unwrap());

        // Test with plan mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::Plan;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // plan: should indicate we need to "ask" (but will deny execution)
        assert!(loop_.check_permission("bash", &json!({})).unwrap());
        assert!(loop_.check_permission("write", &json!({})).unwrap());
    }

    #[tokio::test]
    async fn test_tool_description() {
        let mut tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel {
            responses: vec![Generation {
                text: "Test response".to_string(),
                tool_calls: Vec::new(),
            }],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Test bash tool description
        let bash_args = json!({ "command": "ls -la" });
        let desc = loop_.get_tool_description("bash", &bash_args);
        assert_eq!(desc, "Execute bash command: ls -la");

        // Test write tool description
        let write_args = json!({ "path": "/tmp/test.txt" });
        let desc = loop_.get_tool_description("write", &write_args);
        assert_eq!(desc, "Write to file: /tmp/test.txt");

        // Test edit tool description
        let edit_args = json!({ "path": "/tmp/test.txt" });
        let desc = loop_.get_tool_description("edit", &edit_args);
        assert_eq!(desc, "Edit file: /tmp/test.txt");

        // Test unknown tool description
        let desc = loop_.get_tool_description("unknown_tool", &json!({}));
        assert_eq!(desc, "Execute tool: unknown_tool");
    }

    #[tokio::test]
    async fn test_permission_prompts_auto_approves() {
        let tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.prompts = PermissionPrompts::Auto;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![],
            call_count: AtomicUsize::new(0),
        };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        // Auto target: prompt is answered without any stdin interaction
        assert!(loop_.prompt_permission("Execute bash command: ls").await.unwrap());
    }

    #[tokio::test]
    async fn test_permission_prompts_deny_denies() {
        let tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.prompts = PermissionPrompts::Deny;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![],
            call_count: AtomicUsize::new(0),
        };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        // Deny target: prompt is denied without any stdin interaction
        assert!(!loop_.prompt_permission("Execute bash command: ls").await.unwrap());
    }

    #[tokio::test]
    async fn test_hook_execution_pre_tool() {
        // Test pre-tool hook execution
        let mut settings = Settings::default();
        settings.hooks.hooks.insert(
            "preTool".to_string(),
            vec!["echo 'pre-tool hook executed'".to_string()],
        );
        let settings = Arc::new(settings);

        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use the test tool
                Generation {
                    text: "I'll use the test tool to process this input.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "test_tool".to_string(),
                        args: json!({ "input": "hello world" }),
                    }],
                },
                // Second response: final answer after seeing tool result
                Generation {
                    text: "The test tool processed 'hello world'".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        let mut tools = HashMap::new();
        tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("Please use the test tool to process 'hello world'.".to_string(), None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_hook_execution_tool_error() {
        // Test tool-error hook execution on tool failure
        let mut settings = Settings::default();
        settings.hooks.hooks.insert(
            "toolError".to_string(),
            vec!["echo 'tool-error hook executed'".to_string()],
        );
        let settings = Arc::new(settings);

        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use a non-existent tool
                Generation {
                    text: "I'll use the non_existent_tool.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "non_existent_tool".to_string(),
                        args: json!({ "input": "hello world" }),
                    }],
                },
                // Second response: final answer after seeing tool error
                Generation {
                    text: "The tool was not found".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        let tools = HashMap::new();

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("Please use a non-existent tool.".to_string(), None).await;
        assert!(result.is_ok()); // Should continue despite tool not found
    }

    #[tokio::test]
    async fn test_hook_failure_continues_main_flow() {
        // Test that hook execution failure doesn't break the main flow
        let mut settings = Settings::default();
        settings.hooks.hooks.insert(
            "preTool".to_string(),
            vec!["exit 1".to_string()], // This hook will fail
        );
        let settings = Arc::new(settings);

        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use the test tool
                Generation {
                    text: "I'll use the test tool to process this input.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "test_tool".to_string(),
                        args: json!({ "input": "hello world" }),
                    }],
                },
                // Second response: final answer after seeing tool result
                Generation {
                    text: "The test tool processed 'hello world'".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        let mut tools = HashMap::new();
        tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("Please use the test tool to process 'hello world'.".to_string(), None).await;
        assert!(result.is_ok()); // Should continue despite hook failure
    }

    #[tokio::test]
    async fn test_hook_execution_tool_invoke_failure() {
        // Test tool-error hook execution on tool invocation failure
        let mut settings = Settings::default();
        settings.hooks.hooks.insert(
            "toolError".to_string(),
            vec!["echo 'tool-error hook executed'".to_string()],
        );
        let settings = Arc::new(settings);

        // Create a tool that always fails
        struct FailingTool;
        #[async_trait]
        impl Tool for FailingTool {
            fn name(&self) -> &'static str {
                "failing_tool"
            }
            fn description(&self) -> &'static str {
                "A tool that always fails"
            }
            fn input_schema(&self) -> Value {
                json!({
                    "type": "object",
                    "properties": {},
                    "required": []
                })
            }
            async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
                Err(anyhow::anyhow!("Tool failed intentionally"))
            }
            fn as_any(&self) -> &(dyn Any + 'static) {
                self
            }
        }

        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use the failing tool
                Generation {
                    text: "I'll use the failing tool.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "failing_tool".to_string(),
                        args: json!({}),
                    }],
                },
                // Second response: final answer after seeing tool error
                Generation {
                    text: "The tool failed but we continued".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        let mut tools = HashMap::new();
        tools.insert("failing_tool".to_string(), Arc::new(FailingTool) as Arc<dyn Tool>);

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("Please use the failing tool.".to_string(), None).await;
        assert!(result.is_ok()); // Should continue despite tool failure
    }

    #[test]
    fn test_permission_prompts_from_str_value() {
        assert_eq!(PermissionPrompts::from_str_value("user").unwrap(), PermissionPrompts::User);
        assert_eq!(PermissionPrompts::from_str_value("auto").unwrap(), PermissionPrompts::Auto);
        assert_eq!(PermissionPrompts::from_str_value("deny").unwrap(), PermissionPrompts::Deny);
        // Case-insensitive
        assert_eq!(PermissionPrompts::from_str_value("AUTO").unwrap(), PermissionPrompts::Auto);
        // Invalid value rejected with a helpful message
        let err = PermissionPrompts::from_str_value("bogus").unwrap_err();
        assert!(err.contains("bogus"));
        assert!(err.contains("user"));
        assert!(err.contains("auto"));
        assert!(err.contains("deny"));
    }


    #[test]
    fn format_messages_serializes_arguments_to_json_string() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        let messages = vec![Generation {
            text: "calling tool".to_string(),
            tool_calls: vec![ToolCall {
                id: "call_1".to_string(),
                name: "test_tool".to_string(),
                args: json!({"path": "/tmp", "n": 3}),
            }],
        }];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        let arguments = &parsed[0]["tool_calls"][0]["function"]["arguments"];
        assert!(arguments.is_string(), "arguments must be a JSON string, got: {arguments}");
        let round_tripped: Value = serde_json::from_str(arguments.as_str().unwrap()).unwrap();
        assert_eq!(round_tripped, json!({"path": "/tmp", "n": 3}));
    }

    #[test]
    fn format_messages_keeps_string_arguments_verbatim() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        let raw = "{\"already\":\"a json string\"}".to_string();
        let messages = vec![Generation {
            text: "calling tool".to_string(),
            tool_calls: vec![ToolCall {
                id: "call_2".to_string(),
                name: "test_tool".to_string(),
                args: Value::String(raw.clone()),
            }],
        }];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        let arguments = &parsed[0]["tool_calls"][0]["function"]["arguments"];
        assert_eq!(arguments.as_str().unwrap(), raw, "string args must not be double-encoded");
    }

    #[test]
    fn format_messages_with_system_prompt() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        loop_.system_prompt = Some("You are a helpful assistant.".to_string());

        let messages = vec![
            Generation {
                text: "You are a helpful assistant.".to_string(),
                tool_calls: Vec::new(),
            },
            Generation {
                text: "Hello, how are you?".to_string(),
                tool_calls: Vec::new(),
            },
        ];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        assert_eq!(parsed[0]["role"], "system");
        assert_eq!(parsed[0]["content"], "You are a helpful assistant.");
        assert_eq!(parsed[1]["role"], "user");
        assert_eq!(parsed[1]["content"], "Hello, how are you?");
    }

    #[test]
    fn format_messages_without_system_prompt() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        let messages = vec![Generation {
            text: "Hello, how are you?".to_string(),
            tool_calls: Vec::new(),
        }];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        assert_eq!(parsed[0]["role"], "user");
        assert_eq!(parsed[0]["content"], "Hello, how are you?");
    }
}
