**Task ID:** D-249
**PR:** #766 https://github.com/wusung/oh-my-moda/pull/766
**分支：** D-249-swe-20262371
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-249-swe-20262371
**Head：** ce65590c8fe604c1c41f337c2146b19489e083b8
**標題：** D-249: ExitWorktree 可選擇保留或移除
**開立：** task_pr.py 2026-12-24 12:53:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`ExitWorktree` 改為必須指定 `action`（`keep`／`remove`），對齊 Claude Code（REQ-189 FR-189-26）。

**不相容：** 沒有 `action` 的呼叫一律回錯誤，不做任何動作。

## 行為
- `keep`：回到原目錄，worktree 與分支都保留。以 `path` 進入的 worktree 只能 `keep`。
- `remove`：移除 worktree，並刪除 ommd 為它建立的分支。目前不在該分支上，或 git 拒絕刪除時，保留分支並說明。
- 有未提交的檔案、新的 commit、執行中的背景命令，或 git 無法判斷時，`remove` 會拒絕。要捨棄須加 `discard_changes: true`，並經一般核准流程；原本的 `[y/N]` 詢問已移除。
- 核准後、移除前重新檢查一次，內容不同就不移除。
- 修正 `exitreeworktree` 錯字，`ExitWorktree` 的允許與拒絕規則因此生效。

## 審查重點
- `tool/loss.rs`、`loop_/pre_tool_hook.rs`：工具可回報「這次呼叫的損失」，有損失才需要權限。沒有損失的 `ExitWorktree` 因此免權限，包括 plan 模式的非串流路徑（由讀碼得出，沒有實測）。
- `worktree.baseRef` 為 `fresh` 且本機 main 落後 `origin/main` 時，git 會拒絕刪除分支，同名仍無法再進入。已寫入 `docs/usage.md`。
- 以 `setsid` 脫離的背景命令偵測不到。

## 測試
- 完整測試 3885 通過、0 失敗、7 忽略；`cargo check --workspace --tests` 與 module lint 通過。
- 新增 `d249_exit_worktree.rs`（20 項）、`d249_exit_approval.rs`（7 項）。
- 無 bwrap 環境只跑了 d249、d149、d251、d235_worktree_state，全部通過；其中沙箱唯讀一項為 SKIPPED。
- 上次併入 main 之後的新 commit 沒有一起測試，合併檢查無衝突。
- 既有測試的改動與條文依據列在交接單 `handoff/D-249-swe-20262371.md`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
