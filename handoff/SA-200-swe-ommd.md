**Task ID:** SA-200-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-200-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (previous task was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-200-interactive-tool-rendering.md：工具呼叫單行標頭 `● <工具名>(<摘要>)`（指令首行、≤80 字元截斷）；⎿ 結果摘要（前 3 行＋`… +N lines`；is_error 前 5 行）；模型說明文字照 REQ-154 顯示、與工具渲�時間序交錯；spinner＋經過時間（非 TTY 不印）；auto/accept/dontAsk 自動放行不逐條權限行；本 REQ 新增/更動字串全英文；`-p` 輸出不受影響。
**Acceptance Criteria:** 
- Follow the requirements in REQ-200-interactive-tool-rendering.md.
- Implement interactive tool rendering support and related logic.
- Ensure compatibility with existing ommd functionality.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add interactive tool rendering support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-200-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.