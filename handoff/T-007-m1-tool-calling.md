**Task ID:** T-007-m1-tool-calling
**From:** lead-2
**To:** swe-2
**Assignee:** swe-2
**Background:** The M1 requirement (工具呼叫可用) has defects in tool calling implementation. Specifically:
- The loop in `crates/oh-my-moda-agent/src/loop_.rs` calls `model.generate(&prompt, None)` without passing tool definitions.
- The Tool trait in `crates/oh-my-moda-agent/src/tool/mod.rs` lacks a method for JSON Schema, so we cannot generate OpenAI tools definitions.
- The model crate (`crates/oh-my-moda-model/src/moda.rs`) reads `tool_calls.function.args` but OpenAI uses `function.arguments` (a JSON string that needs parsing).
- The conversation messages are being flattened into a single user string, losing the assistant/tool roles and tool_call_id.
**Scope:** Modify the agent and model crates to support OpenAI-compatible tool calling, including:
- Updating the Tool trait to include a method for JSON Schema (or a way to describe the tool's parameters).
- Updating the loop to collect and pass tool definitions to the model.
- Updating the model to parse the OpenAI tool calls format (with `function.arguments` as a JSON string) and to handle the tool role in messages.
- Ensuring the agent loop can execute tools and feed the results back as tool messages.
**Acceptance Criteria:**
- The workspace builds successfully: `cargo build --workspace` passes.
- The workspace tests pass: `cargo test --workspace` passes.
- There exists a unit test (using a mock model) that demonstrates:
  a. The agent can call a tool (via the Tool trait) when the model requests it.
  b. The tool is executed and the result is returned to the model as a tool message (with role=tool and the correct tool_call_id).
  c. The model then incorporates the tool result and produces a final answer.
**Artifact Location:**
- crates/oh-my-moda-agent/src/loop_.rs
- crates/oh-my-moda-agent/src/tool/mod.rs
- crates/oh-my-moda-model/src/moda.rs
**Notes:**
- Before making changes, back up the specified files to `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/T-007/`.
- We are not to change any other files.
- We are to use the herdr mechanism to assign this to swe-2.