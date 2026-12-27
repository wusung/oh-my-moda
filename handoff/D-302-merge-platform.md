**Task ID:** D-302
**PR:** #875 https://github.com/wusung/oh-my-moda/pull/875
**分支：** D-302-swe-20262499
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-302-swe-20262499
**Head：** 2f000561be2b7a2ca9817d49fdd627d40f2d9761
**標題：** todowrite create 缺 content 參數 schema 與實作不一致
**開立：** task_pr.py 2026-12-27 03:54:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-302
**分支:** D-302-swe-20262499
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-302-swe-20262499/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-302-swe-20262499.md
**git log --oneline main..HEAD:**
2f000561b D-302: todowrite create 缺 content 參數 schema 與實作不一致

**改了哪些檔與原因:**
- crates/oh-my-moda-agent/src/tool/todo.rs：將 todowrite input_schema 的 required 從 ["operation"] 改為 ["content", "operation"]，讓 create 時 content 為必填，與 Claude Code TodoWrite 對齊，並與 invoke() 的實作一致（缺 content 回 Err("todowrite: create 需要 content 參數")）。
- crates/oh-my-moda-agent/src/tool/todo/tests.rs：新增 create_schema_requires_content（驗證 schema required 含 content）與 create_without_content_returns_error（驗證缺 content 回明確錯誤，不重複失敗卡住）。

**驗收條件:**
- AC-302-1：create 操作的 content 為必填，schema required 現已含 content。
- AC-302-2：以第一種（content 必填）對齊 Claude Code。
- AC-302-3：缺 content 時回明確錯誤，不重複失敗卡住。
- AC-302-4：cargo check --workspace --tests、cargo test --workspace --no-fail-fast、module_lint.py 皆通過（已本機驗證）。

**已合入：** PR #875 90fea7bb42ff0786dff758c0e8f393d4ed98d726（pr_merge.py）
