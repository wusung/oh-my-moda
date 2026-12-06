**Task ID:** SA-200
**Branch name:** SA-200-swe-1121
**Worktree path:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1121/oh-my-moda
**Original handoff file path:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-1121.md
**cargo check last 5 lines:**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
**Git log from develop to HEAD:**
5bbfa25 SA-200: 改善工具呼叫顯示格式，實現單行標頭和結果摘要
**Changed files and reasons:**
- crates/oh-my-moda-agent/src/loop_.rs: Removed unused parameters and variables, fixed clone calls, and updated function signatures to remove unused parameters.
- crates/oh-my-moda-agent/src/tool_render.rs: Fixed unused variable warnings by removing unnecessary mut and renaming unused variables with underscore.
- crates/oh-my-moda-agent/src/tool/sendmessage.rs: Removed unused imports and dead code.
- crates/oh-my-moda-agent/src/slash_commands.rs: Renamed unused variable to underscore.
**Acceptance criteria:** (from the original handoff)
1. 工具呼叫時顯示單行標頭 `● <工具名>(<摘要>)`，摘要截斷至 ≤80 字元
2. 工具結果顯示前 3 行，如果有更多行則顯示 `… +N lines`
3. 如果是錯誤結果（is_error=true），顯示前 5 行
4. 模型說明文字按照 REQ-154 顯示，與工具渲染時間序交錯顯示
5. spinner + 經過時間顯示（非 TTY 時不印）
6. auto/accept/dontAsk 自動放行時不印逐條權限行
7. 本 REQ 新增/更動的字串必須全英文
8. `-p` 輸出不受影響