**Task ID:** SA-039
**From:** lead
**To:** swe-1035
**Assignee:** swe-1035 (wD:p9C)
**Background:** Your changes from main tree have been moved back to your worktree. Continue implementation of forward subagent text forwarding.
**Scope:** Implement actual subagent execution and output forwarding in forward_subagent() method.
**Acceptance Criteria:** 
1. forward_subagent() actually executes the subagent (calls Agent::run())
2. Implements output forwarding per metadata.forward_to (stdout/file)
3. Returns subagent's final output/text rather than just queued status
**Artifact Location:** N/A
**Steps:**
1. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1035/oh-my-moda && pwd
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1035/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs forward_subagent() method (lines 97-143)
3. Edit 同檔：old_string 從步驟 2 的 Read 輸出逐字複製 1～3 行（具體看後續）
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1035/oh-my-moda && cargo test -p oh-my-moda-agent --quiet 2>&1 | tail -10
**Notes:** 
- 每個 Bash 指令前先 pwd 確認在 worktree
- Edit 前必先 Read：old_string 只能從同一輪 Read 輸出逐字複製（不含行號），取 1～3 行唯一片段
- 宣稱「已完成」時，同一回覆必須附對應 tool 的真實輸出（git log -1、git diff --stat、herdr agent prompt 回傳的 JSON、ls）