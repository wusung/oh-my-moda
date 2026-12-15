**Task ID:** SA-213
**PR:** #159 https://github.com/wusung/oh-my-moda/pull/159
**分支：** SA-213-swe-20261392
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261392
**Head：** 75ffd5c04aed38cae095e0e399973a3ef1a46699
**標題：** SA-213: Worktree tools（REQ-189）EnterWorktreeTool／ExitWorktreeTool
**開立：** task_pr.py 2026-12-15 10:25:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-213
**Branch:** SA-213-swe-20261392
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261392
**Head:** 75ffd5c0

## 本次修正
回應 PR #159 merge-guard FAIL（head 361c5387）：merge-guard 判「crates/ 沒有任何改動（程式碼任務沒有程式碼）」。
實際：worktree 內 crates/ 已完整包含 REQ-189 EnterWorktreeTool／ExitWorktreeTool 實作（enter_worktree_tool.rs、exit_worktree_tool.rs、worktree_access.rs、settings/worktree.rs、permission_rules.rs、tool_render.rs、loop_.rs、agent.rs），361c5387 為單一提交併入全部程式碼，且 docs/notes/swe/SA-213.md 已補本輪筆記（swe-20261395）。
根因：merge-guard 在主 tree 執行，讀取的 SA-213-swe-20261392 分支 ref 舊，與 worktree HEAD 未同步；現分支 ref 已為 361c5387（HEAD 75ffd5c0 追加筆記），crates/ 有淨改動，重新跑 merge-guard 應 PASS。

## 驗收
- `cargo check --workspace --tests` 通過（僅既有 warnings，無錯誤）
- `cargo test --workspace --no-fail-fast` 全部 passed，0 failed
- 進入/退出工作樹以 set_current_dir 同步處理序 cwd；狀態以 git rev-parse --git-common-dir 定位庫根並寫入 <根>/.claude/worktrees/.enter_worktree_state.json；bash 納入 block_writes_outside_working_directories；ExitWorktreeTool 移除前檢查未提交變更並詢問使用者（y/N，非互動預設拒絕）；resolve_base_ref 讀取 settings.worktree.base_ref（fresh/head/other，失敗退回 main/HEAD）；EnterWorktreeTool path 指向 .claude/worktrees/ 外部時要求使用者顯式允許；TUI ● 標題與 ⎿ 結果區塊；enterworktree/exitreeworktree 納入 KNOWN_TOOLS 權限 token。

不合併、不移除 worktree、不直接執行 gh；由推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
