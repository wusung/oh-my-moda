**Task ID:** SA-213
**PR:** #159 https://github.com/wusung/oh-my-moda/pull/159
**分支：** SA-213-swe-20261392
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261392
**Head：** 361c53879682da1f510fa837df4648c46970e6e6
**標題：** SA-213: Worktree tools（REQ-189）EnterWorktreeTool／ExitWorktreeTool
**開立：** task_pr.py 2026-12-15 09:58:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-213
**Branch:** SA-213-swe-20261392
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261392
**Head:** 361c5387

## 本次修正
實作 REQ-189 Worktree tools：ommd 內建 EnterWorktreeTool 與 ExitWorktreeTool，對齊 Claude Code 行為（FR-189-01～15，AC-189-01～11）。已對照前三輪 PR #113 退回的 5 類實作缺陷逐項核對並修正（見 docs/notes/swe/SA-213.md 本輪 2026-12-15 swe-20261392 節）：

- ExitWorktreeTool 移除 worktree 前檢查未提交變更並詢問使用者（y/N，非互動預設拒絕）（FR-189-05/06）
- resolve_base_ref() 從 settings.worktree.base_ref 讀取 fresh/head，失敗退回 main／HEAD（FR-189-07）
- EnterWorktreeTool path 指向 .claude/worktrees/ 外部時要求使用者顯式允許（FR-189-03/04）
- TUI 呈現：EnterWorktreeTool／ExitWorktreeTool 以 `●` 標題＋`⎿` 結果區塊顯示（FR-189-11，tool_render.rs）
- worktree 存取隔離、.worktreeinclude 安全名單、block_writes_outside_working_directories 對 bash 生效，由 loop_.rs process_tool_call 強制（FR-189-04/09/10）
- 進入/退出以 set_current_dir 同步處理序 cwd；持久狀態以 `git rev-parse --git-common-dir` 定位庫根，統一寫入 <根>/.claude/worktrees/.enter_worktree_state.json（第三輪缺陷修正）
- KNOWN_TOOLS 新增 enterworktree／exitreeworktree 權限 token（FR-189-13）

本 worktree 為乾淨 main (ef2b4ff6)，SA-213 程式碼已併入 main，無額外程式碼改動；本 commit 僅補寫 swe 筆記（docs/notes/swe/SA-213.md）並確認 build/測試通過。

## 驗收
- `cargo check --workspace --tests` 通過（僅既有 warnings，無錯誤）
- `cargo test --workspace --no-fail-fast`：642 passed / 0 failed，exit=0
- 工具已註冊於 agent.rs，enterworktree/exitreeworktree 權限 token 已加入 KNOWN_TOOLS

不合併、不移除 worktree、不直接執行 gh；由推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main。
