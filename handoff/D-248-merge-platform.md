**Task ID:** D-248
**PR:** #771 https://github.com/wusung/oh-my-moda/pull/771
**分支：** D-248-swe-20262372
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-248-swe-20262372
**Head：** 06eff857bc4129a8aba59a70365cc04c32454484
**標題：** D-248: 背景工作在 worktree 中正常執行
**開立：** task_pr.py 2026-12-24 15:16:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正 `ommd --background --worktree`：指定名稱時工作沒有執行卻顯示已啟動；沒有名稱時在巢狀的第二個 worktree 內執行。

**根因：** worker 與 `respawn` 都以原參數重新執行 `ommd`，`--worktree` 因此再建立一次。

## 行為
- worktree 只由前景建立一次，狀態存進背景工作階段紀錄；worker 與 `respawn` 沿用它。
- 沒有新增環境變數，也不改寫使用者的參數。目前目錄與紀錄相同，並與 `git worktree list` 相符時才沿用；使用者自行設定既有的 `OMMD_BG_*` 而不符時，照常建立。
- worktree 已不能使用時，`respawn` 在終止舊行程之前報錯，結束碼 1，不另外建立。
- 恢復背景會話後，`ExitWorktree` 可以離開並回到執行命令時的目錄（REQ-189 FR-189-17、18）。
- 升級前以 `--worktree` 啟動的背景工作階段沒有 worktree 紀錄，`respawn` 會報錯並請使用者重新啟動。

## 審查重點
- `commands/background/worktree.rs`：何時沿用、何時建立。
- `respawn.rs` 的順序：確認目錄 → 判定信任 → git 核對 → 終止舊行程。
- 自行設定 `OMMD_BG_RESPAWN` 並使用 `--background` 時，現在會另開新的工作階段，不再改用該紀錄。

## 已知限制
- 相對路徑的 `--add-dir` 在兩個旗標併用時仍以 worktree 解析（實測），已寫入 `docs/usage.md`。
- worker 在開始工作前因其他原因結束時，前景不會得知；要得知就必須新增等待。

## 測試
- 併入含 #766 的 main 後，完整測試 4186 通過、0 失敗、10 忽略（分組執行）；`cargo check --workspace --tests` 與 module lint 通過。
- 新增 `d248_background_worktree.rs` 20 項，沒有 bwrap 的環境也通過。最初的 17 項在修正前有 15 項失敗；另外 2 項是對照與防退步。
- 沒有修改既有測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #771 58da76684b47a640765aec135bd534a01562af3b（pr_merge.py）
