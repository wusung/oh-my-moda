use oh_my_moda_model::traits::{Model, Generation};
use crate::tool::Tool;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use std::collections::HashMap;
use std::sync::Arc;
use std::io::Write;
use serde_json::{json, Value};
use oh_my_moda_hooks::{Hooks, PreToolUseDecision, StopDecision};
use std::pin::Pin;
use std::future::Future;

/// Main argument of a tool used for deny-rule pattern matching
/// (Bash→command, Write/Edit/Read→path). Other tools have no main argument.
fn main_tool_arg(tool_name: &str, args: &Value) -> Option<String> {
    let key = match tool_name {
        "bash" => "command",
        "write" | "edit" | "read" => "path",
        _ => return None,
    };
    args.get(key).and_then(Value::as_str).map(str::to_string)
}

/// Warn (once, at loop construction) about deny rules that cannot be parsed.
fn warn_invalid_deny_rules(settings: &Settings) {
    for (rule, reason) in oh_my_moda_config::permission_rules::invalid_deny_rules(&settings.permissions.deny) {
        eprintln!("warning: deny 規則 '{rule}' 無法解析，將被略過：{reason}");
    }
}

/// Build a tool-result `Generation`. When `is_error` is set, the message uses the
/// `\x00TOOL_CALL_ERROR:` sentinel so wire serialization marks it `is_error`.
fn tool_result_message(tool_call_id: &str, content: String, is_error: bool) -> Generation {
    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
    Generation {
        text: format!("{}{}\n{}", prefix, tool_call_id, content),
        tool_calls: Vec::new(),
    }
}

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
    /// Unique session identifier, sent to hooks as `session_id`.
    session_id: String,
    /// History to inject between the system prompt and the current input (REQ-010).
    pub history: Vec<Generation>,
    /// Optional recorder that appends each new message to the session's
    /// `<session-id>.messages.jsonl` file (REQ-010).
    pub history_recorder: Option<crate::history::HistoryRecorder>,
}

impl AgenticLoop {
    /// Create a new AgenticLoop with the given model, tools, and settings.
    pub fn new(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
    ) -> Self {
        let hooks = Hooks::new(settings.as_ref().clone());
        warn_invalid_deny_rules(&settings);
        Self {
            model,
            tools,
            settings,
            pending_tool_call_ids: Vec::new(),
            hooks,
            system_prompt: None,
            session_id: uuid::Uuid::new_v4().to_string(),
            history: Vec::new(),
            history_recorder: None,
        }
    }

    /// Create a new AgenticLoop with the given model, tools, settings, and system prompt.
    pub fn with_system_prompt(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
        system_prompt: Option<String>,
    ) -> Self {
        let hooks = Hooks::new(settings.as_ref().clone());
        warn_invalid_deny_rules(&settings);
        Self {
            model,
            tools,
            settings,
            pending_tool_call_ids: Vec::new(),
            hooks,
            system_prompt,
            session_id: uuid::Uuid::new_v4().to_string(),
            history: Vec::new(),
            history_recorder: None,
        }
    }

    /// Append an entry to the session history file (if recording is enabled).
    fn record_history(&self, entry: crate::history::HistoryEntry) {
        if let Some(rec) = &self.history_recorder {
            rec.record(entry);
        }
    }

    /// Record an assistant message (with or without tool calls).
    fn record_assistant(&self, generation: &Generation) {
        self.record_history(crate::history::HistoryEntry::Assistant {
            text: generation.text.clone(),
            tool_calls: generation
                .tool_calls
                .iter()
                .map(|tc| crate::history::HistoryToolCall {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    arguments: tc.args.clone(),
                })
                .collect(),
        });
    }

    /// Record a tool result message (keeps tool_use/tool_result pairs intact).
    fn record_tool_result(&self, tool_call_id: &str, content: &str) {
        self.record_history(crate::history::HistoryEntry::ToolResult {
            tool_call_id: tool_call_id.to_string(),
            content: content.to_string(),
        });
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
                let mut content = msg.text.clone();
                if let Some(rest) = msg.text.strip_prefix(crate::history::TRUNCATION_MARKER_PREFIX) {
                    // Truncation marker (REQ-010): surface as a system message, never as user/assistant
                    role = "system";
                    content = rest.to_string();
                } else if i == 0 && self.system_prompt.is_some() {
                    // First message is system prompt (only when self.system_prompt is set)
                    role = "system";
                }
                let mut tool_call_id = None;
                let mut is_error = false;
                let sentinel = if let Some(stripped) = msg.text.strip_prefix("\x00TOOL_CALL_ERROR:") {
                    is_error = true;
                    Some(stripped)
                } else {
                    msg.text.strip_prefix("\x00TOOL_CALL_ID:")
                };
                if let Some(stripped) = sentinel {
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
                    if is_error {
                        message.insert("is_error".to_string(), json!(true));
                    }
                }

                openai_messages.push(json!(message));
            }
        }

        serde_json::to_string(&openai_messages).unwrap_or_else(|_| "[]".to_string())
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

        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        // Add user prompt
        messages.push(Generation {
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });
        self.record_history(crate::history::HistoryEntry::User { text: prompt });

        // We'll set a maximum number of iterations to avoid infinite loops.
        let max_iterations = 10;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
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
                self.record_assistant(&generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);

                    // Settings deny rules (BOOT-3 A7): deny wins over
                    // auto/acceptEdits/manual/dontAsk prompt decisions.
                    // BypassPermissions keeps its existing semantics (no deny enforcement).
                    if !matches!(self.settings.permissions.mode, PermissionMode::BypassPermissions) {
                        let mapped = oh_my_moda_hooks::claude_tool_name(&tool_call.name);
                        let arg = main_tool_arg(&tool_call.name, &tool_call.args);
                        if let Some(rule) = oh_my_moda_config::permission_rules::deny_rule_violation(
                            &self.settings.permissions.deny,
                            &mapped,
                            arg.as_deref(),
                        ) {
                            let shown = match &arg {
                                Some(a) => format!("{mapped}({a})"),
                                None => mapped.clone(),
                            };
                            let deny_msg = format!("permission denied by settings: {shown} 命中 deny 規則 \"{rule}\"");
                            messages.push(tool_result_message(&tool_call_id, deny_msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &deny_msg);
                            tool_results.push(deny_msg);
                            continue;
                        }
                    }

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
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg);
                                tool_results.push(denied_msg);
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                    }

                    // If we're in plan mode, don't execute
                    if matches!(self.settings.permissions.mode, PermissionMode::Plan) {
                        let plan_msg = format!("Tool {} execution planned (not executed due to plan mode)", tool_call.name);
                        messages.push(tool_result_message(&tool_call_id, plan_msg.clone(), false));
                        self.record_tool_result(&tool_call_id, &plan_msg);
                        tool_results.push(plan_msg);
                        continue;
                    }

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

                    // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
                    let hook_cwd = std::env::current_dir()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match self.hooks.run_pre_tool_use(&tool_call.name, &merged_args, &self.session_id, &hook_cwd).await {
                        PreToolUseDecision::Allow => {}
                        PreToolUseDecision::Deny(reason) => {
                            let deny_msg = format!("Hook denied tool {}: {}", tool_call.name, reason);
                            messages.push(tool_result_message(&tool_call_id, deny_msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &deny_msg);
                            tool_results.push(deny_msg);
                            continue;
                        }
                    }

                    if let Some(tool) = self.tools.get(&tool_call.name) {
                        // Execute the tool
                        let (result, is_error) = match tool.invoke(merged_args).await {
                            Ok(res) => (res, false),
                            Err(e) => (json!({"error": format!("{:#}", e)}), true),
                        };

                        // Add tool result as a tool message
                        let result_string = result.to_string();
                        messages.push(tool_result_message(&tool_call_id, result_string.clone(), is_error));
                        self.record_tool_result(&tool_call_id, &result_string);
                        tool_results.push(format!("Tool {} executed", tool_call.name));
                    } else {
                        // Add error as a tool message
                        let error_msg = format!("Tool {} not found", tool_call.name);
                        messages.push(tool_result_message(&tool_call_id, error_msg.clone(), true));
                        self.record_tool_result(&tool_call_id, &error_msg);
                        tool_results.push(error_msg);
                    }
                }
            } else {
                // No tool calls, we assume the model has returned a final answer.
                let hook_cwd = std::env::current_dir()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match self.hooks.run_stop(&self.session_id, &hook_cwd).await {
                    StopDecision::Block(reason) => {
                        if stop_blocks >= 2 {
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
                            self.record_assistant(&generation);
                            return Ok(generation.text);
                        }
                        stop_blocks += 1;
                        messages.push(Generation {
                            text: reason,
                            tool_calls: Vec::new(),
                        });
                        continue;
                    }
                    StopDecision::Allow => {
                        self.record_assistant(&generation);
                        return Ok(generation.text);
                    }
                }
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

        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        // Add user prompt
        messages.push(Generation {
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });
        self.record_history(crate::history::HistoryEntry::User { text: prompt.clone() });

        // We'll set a maximum number of iterations to avoid infinite loops.
        let max_iterations = 10;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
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
                callback(generation.text.clone()).await;
            }

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                // Add the assistant's message with tool calls
                messages.push(Generation {
                    text: generation.text.clone(),
                    tool_calls: generation.tool_calls.clone(),
                });
                self.record_assistant(&generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);

                    // Settings deny rules (BOOT-3 A7): deny wins over
                    // auto/acceptEdits/manual/dontAsk prompt decisions.
                    // BypassPermissions keeps its existing semantics (no deny enforcement).
                    if !matches!(self.settings.permissions.mode, PermissionMode::BypassPermissions) {
                        let mapped = oh_my_moda_hooks::claude_tool_name(&tool_call.name);
                        let arg = main_tool_arg(&tool_call.name, &tool_call.args);
                        if let Some(rule) = oh_my_moda_config::permission_rules::deny_rule_violation(
                            &self.settings.permissions.deny,
                            &mapped,
                            arg.as_deref(),
                        ) {
                            let shown = match &arg {
                                Some(a) => format!("{mapped}({a})"),
                                None => mapped.clone(),
                            };
                            let deny_msg = format!("permission denied by settings: {shown} 命中 deny 規則 \"{rule}\"");
                            messages.push(tool_result_message(&tool_call_id, deny_msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &deny_msg);
                            tool_results.push(deny_msg);
                            continue;
                        }
                    }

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
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                    }

                    // If we're in plan mode, don't execute
                    if matches!(self.settings.permissions.mode, PermissionMode::Plan) {
                        let plan_msg = format!("Tool {} execution planned (not executed due to plan mode)", tool_call.name);
                        messages.push(tool_result_message(&tool_call_id, plan_msg.clone(), false));
                        self.record_tool_result(&tool_call_id, &plan_msg);
                        tool_results.push(plan_msg.clone());
                        callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg)).await;
                        continue;
                    }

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

                    // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
                    let hook_cwd = std::env::current_dir()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match self.hooks.run_pre_tool_use(&tool_call.name, &merged_args, &self.session_id, &hook_cwd).await {
                        PreToolUseDecision::Allow => {}
                        PreToolUseDecision::Deny(reason) => {
                            let deny_msg = format!("Hook denied tool {}: {}", tool_call.name, reason);
                            messages.push(tool_result_message(&tool_call_id, deny_msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &deny_msg);
                            tool_results.push(deny_msg.clone());
                            callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, deny_msg)).await;
                            continue;
                        }
                    }

                    if let Some(tool) = self.tools.get(&tool_call.name) {
                        // Execute the tool
                        let (result, is_error) = match tool.invoke(merged_args).await {
                            Ok(res) => (res, false),
                            Err(e) => (json!({"error": format!("{:#}", e)}), true),
                        };

                        // Add tool result as a tool message
                        let result_str = result.to_string();
                        let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
                        messages.push(tool_result_message(&tool_call_id, result_str.clone(), is_error));
                        self.record_tool_result(&tool_call_id, &result_str);
                        tool_results.push(format!("Tool {} executed", tool_call.name));
                        callback(format!("{}{}\n{}", prefix, tool_call_id, result_str)).await;
                    } else {
                        // Add error as a tool message
                        let error_msg = format!("Tool {} not found", tool_call.name);
                        messages.push(tool_result_message(&tool_call_id, error_msg.clone(), true));
                        self.record_tool_result(&tool_call_id, &error_msg);
                        tool_results.push(error_msg.clone());
                        callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, error_msg)).await;
                    }
                }
            } else {
                // No tool calls, we assume the model has returned a final answer.
                let mut full_output = String::with_capacity(prompt.len() + generation.text.len() + 1);
                full_output.push_str(&prompt);
                full_output.push('\n');
                full_output.push_str(&generation.text);
                let hook_cwd = std::env::current_dir()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match self.hooks.run_stop(&self.session_id, &hook_cwd).await {
                    StopDecision::Block(reason) => {
                        if stop_blocks >= 2 {
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
                            self.record_assistant(&generation);
                            return Ok(full_output);
                        }
                        stop_blocks += 1;
                        messages.push(Generation {
                            text: reason,
                            tool_calls: Vec::new(),
                        });
                        continue;
                    }
                    StopDecision::Allow => {
                        self.record_assistant(&generation);
                        return Ok(full_output);
                    }
                }
            }
        }

        Err(anyhow::anyhow!("Agentic loop exceeded maximum iterations"))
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
    use std::any::Any;
    use std::sync::atomic::{AtomicUsize, Ordering};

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

    // --- Hook integration tests (BOOT-3) ---

    fn hook_settings(event: &str, matcher: &str, command: &str) -> Settings {
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::DontAsk;
        settings.permissions.prompts = PermissionPrompts::Deny;
        settings.hooks.hooks.insert(
            event.to_string(),
            vec![oh_my_moda_config::settings::HookMatcher {
                matcher: matcher.to_string(),
                hooks: vec![oh_my_moda_config::settings::HookCommand {
                    kind: "command".to_string(),
                    command: command.to_string(),
                }],
            }],
        );
        settings
    }

    /// Test tool standing in for `bash`: counts invocations, takes a `command` arg.
    struct CountingTool {
        calls: std::sync::Arc<AtomicUsize>,
    }

    #[async_trait]
    impl Tool for CountingTool {
        fn name(&self) -> &'static str { "bash" }
        fn description(&self) -> &'static str { "Counts invocations" }
        fn input_schema(&self) -> Value {
            json!({ "type": "object", "properties": { "command": { "type": "string" } }, "required": ["command"] })
        }
        async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(json!({ "ok": true }))
        }
        fn as_any(&self) -> &(dyn Any + 'static) { self }
    }

    fn counting_tool_setup() -> (HashMap<String, Arc<dyn Tool>>, std::sync::Arc<AtomicUsize>) {
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let mut tools = HashMap::new();
        tools.insert(
            "bash".to_string(),
            Arc::new(CountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
        );
        (tools, calls)
    }

    fn tool_call_model(tool_name: &str, args: Value) -> MockModel {
        MockModel {
            responses: vec![
                Generation {
                    text: "calling the tool".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: tool_name.to_string(),
                        args,
                    }],
                },
                Generation {
                    text: "done".to_string(),
                    tool_calls: Vec::new(),
                },
            ],
            call_count: AtomicUsize::new(0),
        }
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_allow_executes_tool() {
        let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 0"));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 1, "tool must execute when the hook allows");
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_deny_blocks_tool_execution() {
        // exit 2 -> fail-closed deny; tool must NOT execute; loop continues.
        let settings = Arc::new(hook_settings("PreToolUse", "*", "echo '已攔截' >&2; exit 2"));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok(), "loop continues after deny: {result:?}");
        assert_eq!(calls.load(Ordering::SeqCst), 0, "denied tool must not execute");
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_unexpected_failure_fails_closed() {
        // exit 1 -> treated as deny (fail-closed), not as allow.
        let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 1"));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0, "failing hook must fail closed");
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_stdout_deny_json_blocks_tool() {
        let settings = Arc::new(hook_settings(
            "PreToolUse",
            "Bash",
            r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'"#,
        ));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn test_settings_deny_rule_blocks_tool() {
        // Settings deny rule (BOOT-3 A7): exact pattern match on the command arg
        let mut base = hook_settings("PreToolUse", "*", "exit 0");
        base.permissions.deny = vec!["Bash(git stash)".to_string()];
        let settings = Arc::new(base);
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must block the tool");
    }

    #[tokio::test]
    async fn test_settings_deny_rule_wins_over_auto_prompts() {
        // A7: deny wins even when permission prompts are auto.
        let mut base = hook_settings("PreToolUse", "*", "exit 0");
        base.permissions.prompts = PermissionPrompts::Auto;
        base.permissions.deny = vec!["Bash(git stash)".to_string()];
        let settings = Arc::new(base);
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must win over auto prompts");
    }

    #[tokio::test]
    async fn test_tool_invoke_failure_continues_loop() {
        // Tool invocation failure is reported to the model as an error tool_result; the loop continues.
        struct FailingTool;
        #[async_trait]
        impl Tool for FailingTool {
            fn name(&self) -> &'static str { "failing_tool" }
            fn description(&self) -> &'static str { "A tool that always fails" }
            fn input_schema(&self) -> Value {
                json!({ "type": "object", "properties": {}, "required": [] })
            }
            async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
                Err(anyhow::anyhow!("Tool failed intentionally"))
            }
            fn as_any(&self) -> &(dyn Any + 'static) { self }
        }

        let mut tools = HashMap::new();
        tools.insert("failing_tool".to_string(), Arc::new(FailingTool) as Arc<dyn Tool>);
        let settings = Arc::new(Settings::default());
        let mock_model = tool_call_model("failing_tool", json!({}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_unknown_tool_continues_loop() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = tool_call_model("non_existent_tool", json!({}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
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
