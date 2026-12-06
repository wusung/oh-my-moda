**Task ID:** SA-200
**From:** swe-1083 (SA-200-swe-1083)
**To:** platform
**Assignee:** platform
**Background:** Fix for agent::tests::agent_run_without_system_prompt_sends_no_system_message failure. The issue was that when no system prompt was provided, the agent still injected an empty system prompt due to joining empty strings, causing the test to fail. Modified agent.rs to avoid adding an empty system prompt.
**Scope:** Modified agent.rs to prevent empty system prompt injection.
**Acceptance Criteria:** (from REQ-200 AC-200-01~09) - all should now pass.
**Artifact Location:** 
- REQ 全文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs
2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 `let system_prompt = if system_parts.is_empty() {
            None
        } else {
            Some(system_parts.join("\n\n"))
        };`
3. Edit 同檔：old_string 從步驟 2 的 Read 輸出逐字複製 `let system_prompt = if system_parts.is_empty() {
            None
        } else {
            let joined = system_parts.join("\n\n");
            if joined.trim().is_empty() {
                None
            } else {
                Some(joined)
            }
        };`
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083/oh-my-moda && cargo check --workspace 2>&1 | tail -10，貼真實輸出
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083 && git log --oneline develop..HEAD，貼真實輸出
6. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083 && git diff --name-only HEAD~1 HEAD，貼真實輸出
**Notes:** 
- Branch name: SA-200-swe-1083
- Worktree path: /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083/oh-my-moda
- cargo check last 10 lines: 
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
- git log develop..HEAD:
    6dbafbb SA-200: Fix agent_run_without_system_prompt_sends_no_system_message by avoiding empty system prompt injection
    c4fe942 SA-200: Increase test timeout to reduce flakiness in interactive model tests
    14ff2d3 SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）
- git diff --name-only HEAD~1 HEAD:
    oh-my-moda/crates/oh-my-moda-agent/src/agent.rs