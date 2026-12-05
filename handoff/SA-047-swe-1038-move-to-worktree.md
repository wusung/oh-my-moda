**Task ID:** SA-047
**From:** coordinator
**To:** swe-1038
**Assignee:** swe-1038 (wD:p9V)
**Background:** swe-1038 is currently working in the main tree in violation of AGENTS.md Git Worktree §1. Needs to move to its assigned worktree.
**Scope:** Change working directory to swe-1038's assigned worktree and verify location.
**Acceptance Criteria:**
1. Current working directory is /home/ubuntu/Workspace/oh-my-moda-wt/SA-047-swe-1038/oh-my-moda
2. Agent confirms location with pwd command
**Artifact Location:** N/A
**Steps:**
1. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-047-swe-1038/oh-my-moda && pwd
   Evidence: prints "/home/ubuntu/Workspace/oh-my-moda-wt/SA-047-swe-1038/oh-my-moda"
**Notes:**
- 每個 Bash 指令前先 pwd 確認在 worktree（除非在 main tree）
- Edit 前必先 Read：old_string 只能從同一輪 Read 輸出逐字複製（不含行號），取 1～3 行唯一片段。
- 宣稱「已完成」時，同一回覆必須附對應 tool 的真實輸出（git log -1、git diff --stat、herdr agent prompt 回傳的 JSON、ls）。