**Task ID:** T-007-swe-7-model
**From:** lead-2
**To:** swe
**Assignee:** swe-7
**Background:** The M1 requirement (工具呼叫可用) has defects in tool calling implementation. Specifically:
- The model crate (`crates/oh-my-omda-model/src/moda.rs`) reads `tool_calls.function.args` but OpenAI uses `function.arguments` (a JSON string that needs parsing).
**Scope:** Update the model to parse the OpenAI tool calls format correctly: extract `call["function"]["arguments"]` as a JSON string and parse it with `serde_json::from_str`. Also adjust the conversation message handling to properly distinguish assistant, user, and tool messages. Do not modify any other files.
**Acceptance Criteria:**
- The workspace builds successfully: `cargo build --workspace` passes.
- The workspace tests pass: `cargo test --workspace` passes.
**Artifact Location:** crates/oh-my-omda-model/src/moda.rs
**Notes:**
- Before making changes, back up the specified file to `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/T-007-swe-7-model/`.
- We are not to change any other files.
- We are to use the herdr mechanism to assign this to swe-7.
