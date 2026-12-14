**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 325b2656f01786c73a970b0421b84944737f5fc1
**標題：** 修正 worktree 狀態檔定位與 Enter/Exit 進出防護（REQ-189）
**開立：** task_pr.py 2026-12-14 17:38:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-213
**分支:** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261333.md

## 本次修正與原因

PR #113 於 head 36ca7249 重驗仍 review agent FAIL（退回檔 handoff/SA-213-verify-fail.md 第三段）：EnterWorktreeTool 將 `.enter_worktree_state.json` 寫入進入 worktree 前的處理序 cwd 下的 `.claude/worktrees/`；進入後 cwd 已切換，`ExitWorktreeTool::load_state()` 與 `worktree_access::current_worktree_root()` 依新 cwd 定位，找不到狀態，回報「No active worktree session」，且 worktree 內的存取隔離因 `current_worktree_root()` 回傳 `None` 而一律放行（AC-189-02/03/08 不成立）。

本輪修正（僅本任務問題）：

1. `worktree_access.rs`：新增 `state_dir()`，以 `git rev-parse --git-common-dir` 定位 git 庫根（linked worktree 內執行仍回主庫 `.git`），state 檔統一置於 `<庫根>/.claude/worktrees/.enter_worktree_state.json`，與處理序 cwd 無關；非 git 目錄退回 cwd。
2. `enter_worktree_tool.rs` / `exit_worktree_tool.rs`：讀寫 state 改用 `state_dir()`，讓進入與退出定位同一檔案。
3. `docs/notes/swe/SA-213.md`：補 2026-12-14 swe-20261333 輪次筆記（結果、根因、教訓）。

## 修正提交（`git log --oneline main..HEAD`）

325b2656 SA-213: 以 git 庫根定位 worktree 狀態檔，修正進入/退出後找不到 state 的缺陷（REQ-189）

## 驗收條件（REQ-189 AC-189-01~11）

- AC-189-02：ExitWorktreeTool 回原目錄並移除 worktree（state 可在進入 worktree 後持續定位，不再回報「No active worktree session」）
- AC-189-03：worktree 內存取主工作樹外檔案被拒絕（state 定位正確後，worktree 隔離檢查可運作）
- AC-189-08：`blockWritesOutsideWorkingDirectories=true` 封鎖寫入工作樹外（同上）

其餘 AC（01/04/05/06/07/09/10/11）於 SA-213 先前輪次已實作，本輪未退回，不重覆實作。

本機已跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過（0 failed）；`module_lint.py` 其餘違規為 pre-existing（loop_.rs/settings.rs 未動、worktree_access 內嵌測試於 HEAD 即 67 行），與本次 diff 無關，不在此任務範圍內變動。CI 仍為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
