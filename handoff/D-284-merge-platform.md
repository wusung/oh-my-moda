**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** 2556936c559ab1d07fa6d7b6769792fe22e22a11
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 13:14:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（本次僅新增 +56 行，無刪除）

**Task ID：** D-284
**分支：** D-284-swe-20262418
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**退回來源：** handoff/D-284-verify-fail.md 最後一段「重驗：PR #813 review agent FAIL（head 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9）」（兩項）

## 本次修正（第 5 輪，review agent）
1. **statusLine 子行程未設 current_dir**：`oh-my-moda-cli/src/statusline/exec.rs` 的 `run_command` 以 `exec_cwd::current()` 設定 `sh -c` 的工作目錄；EnterWorktree 後 statusLine 的 stdin `cwd` 與實際執行目錄一致。
2. **ExitWorktree remove 後行程目錄指向已刪除目錄**：`oh-my-moda-agent/src/tool/exit_worktree_tool.rs` 新增 `repair_process_dir`，僅當 worktree 已不存在且行程目錄落在其內（`ommd --worktree` 啟動情形）時，`set_current_dir` 到原目錄或主工作樹；worktree 仍存在（keep、removal_failed 未刪除）時不動行程目錄。
- 新增測試：`statusline::tests::exec_runs_in_the_execution_unit_directory`、`tool::worktree_access::tests::test_remove_moves_process_dir_out_of_deleted_worktree`。
- 筆記：docs/notes/swe/D-284.md 新增 `## 2026-12-25 swe-20262437` 節。

## 本地驗證
- `cargo check --workspace --tests` → Finished（僅既有 warning）
- `cargo test --workspace --no-fail-fast` → 338 個 test result 行，passed=4642、failed=0
- `python3 -I scripts/py/module_lint.py --base main`（於 worktree 根目錄）→ `MODULE-LINT OK 1031`

## 未做項目（逐條說明）
- `oh-my-modda-agent` 內 `code_conventions/prompt.rs:141` 等仍讀行程目錄的每回合系統提示來源：不在退回檔範圍，本 PR 不修；需另開任務。（沿用前幾輪說明）
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR，不實作。（沿用前幾輪說明）
- 退回檔中未列為本任務的項目：無。

## 本分支提交（`git log --oneline main..HEAD`）
```
2556936c5 D-284: statusLine 與 ExitWorktree 修正（執行單元目錄）
0107ebb7b D-284: Interrupt hook 的 cwd 改讀執行單元目錄（turn_interrupt::for_session 改用 exec_cwd::current）；補測試與筆記
7a2b70f12 D-284: 與 main 同步後修正 module_lint：run_streaming 工具事件顯示判斷抽成 tool_events_visible，基準檔依實測下修
3396d0c45 Merge branch 'main' into D-284-swe-20262418
554d48721 D-284: 子代理沿用的 worktree 降為 Existing，不得移除主 session 建立的 worktree
40c83b834 D-284: hook 子行程與 /code-review 改讀執行單元目錄
baef5d32d D-284: 環境區塊的 cwd／branch／dirty 改讀執行單元目錄
243916fe9 D-285: 壓縮兩個函式的行數，通過 module_lint（loop_.rs::run、process_tool_call）
5f8280b28 Merge branch 'main' into D-284-swe-20262418
748663283 D-285: 子代理的工具呼叫與結果在互動模式顯示於主 TUI
293903f52 D-284: 主 session 目錄以 exec_cwd 為準，已刪除的 worktree 走離開流程
899cdbddd D-284: 子代理的 EnterWorktree 不改行程目錄，工作目錄依執行單元保存
```

## 驗收條件
- 依 handoff/D-284-merge-platform.md 原 PR 說明與 handoff/D-284-verify-fail.md 各輪退回項目；本輪對應 review agent 兩項（statusLine cwd、ExitWorktree 行程目錄）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
