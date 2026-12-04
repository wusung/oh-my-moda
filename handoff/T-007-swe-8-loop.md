**Task ID:** T-007-swe-8-loop
**From:** lead-2
**To:** swe
**Assignee:** swe-8
**Background:** The M1 requirement (工具呼叫可用) has defects in tool calling implementation. Specifically:
- The loop in `crates/oh-my-moda-agent/src/loop_.rs` calls `model.generate(&prompt, None)` without passing tool definitions.
- The conversation messages are being flattened into a single user string, losing the assistant/tool roles and tool_call_id.
**Scope:** Modify the loop to:
1. Collect tool definitions for the model (including name, description, parameters from Tool::input_schema) and pass them to `model.generate`.
2. Format messages into a proper OpenAI-compatible JSON array (assistant messages with tool_calls, user messages, tool messages with role=tool and tool_call_id).
3. Execute tools when the model returns tool calls and add the results as tool messages.
4. Ensure the loop can iterate until a final answer is returned.
Do not modify any other files.
**Acceptance Criteria:**
- The workspace builds successfully: `cargo build --workspace` passes.
- The workspace tests pass: `cargo test --workspace` passes.
- There exists a unit test (using a mock model) that demonstrates:
  a. The agent can call a tool (via the Tool trait) when the model requests it.
  b. The tool is executed and the result is returned to the model as a tool message (with role=tool and the correct tool_call_id).
  c. The model then incorporates the tool result and produces a final answer.
**Artifact Location:** crates/oh-my-moda-agent/src/loop_.rs
**Notes:**
- Before making changes, back up the specified file to `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/T-007-swe-8-loop/`.
- We are not to change any other files.
- We are to use the herdr mechanism to assign this to swe-8.
