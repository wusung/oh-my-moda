**Task ID:** D-249
**PR:** #766 https://github.com/wusung/oh-my-moda/pull/766
**分支：** D-249-swe-20262371
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-249-swe-20262371
**Head：** da7d1702ef4003fcb90c849270606c390cea3dbe
**標題：** D-249: ExitWorktree 可選擇保留或移除
**開立：** task_pr.py 2026-12-24 14:23:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`ExitWorktree` 改為必須指定 `action`（`keep`／`remove`），對齊 Claude Code（REQ-189 FR-189-26）。

**不相容：** 沒有 `action` 的呼叫一律回錯誤，不做任何動作。

## 行為
- `keep`：回到原目錄，worktree 與分支都保留。以 `path` 進入的 worktree 只能 `keep`。
- `remove`：移除 worktree，並刪除 ommd 為它建立的分支。
- 有未提交的檔案、新的 commit、執行中的背景命令，或 git 無法判斷時，`remove` 會拒絕。要捨棄須加 `discard_changes: true`，並經一般核准流程；原本的 `[y/N]` 詢問已移除。
- 核准後、移除前重新檢查一次，檔案清單、commit 或背景命令不同就不移除（不比對檔案內容）。
- 修正 `exitreeworktree` 錯字，`ExitWorktree` 的允許與拒絕規則因此生效。

## 修正輪 1（上次審查之後的改動）
- **分支刪除：** `git branch -d` 比對主工作樹的 HEAD，本機 main 落後 `origin/main` 時一律拒絕，同名無法再進入。改用 `git update-ref -d <分支> <檢查時的 commit>`，比對與刪除一次完成。
- 分支已移到其他 commit、在其他 worktree 使用中（含 rebase、bisect）或 git 失敗時，保留並說明。原本核准後的 `-D` 會刪掉檢查後才移過去的 commit，一併修正。
- **權限模式的測試：** plan、dontAsk、auto 都不會未經核准就捨棄變更；涵蓋 `-p`（text、stream-json）、互動模式，以及 loop 層的 `run`、`run_streaming`。這部分沒有改實作。

## 審查重點
- `tool/exit_worktree_tool/branch.rs`：使用中的判斷與設定區段的清除。
- `repo_git.rs`：`update-ref` 加入未受信任 repo 可執行的 git 子命令，已列入 `d114_git_matrix`。
- 沒有損失的 `ExitWorktree` 免權限，plan 模式也一樣（FR-189-13）。
- 以 `setsid` 脫離的背景命令偵測不到。

## 測試
- 第一次併入 main 後的完整測試：3922 通過、0 失敗、7 忽略。
- 再併入 D-194 後：cli 以外的全部測試 2043 通過；cli 只重跑相關的 11 個測試檔，131 通過。其餘 cli 測試以 CI 為準。
- `cargo check --workspace --tests` 與 module lint 通過。
- 無 bwrap 環境只跑了 d249、d251、d235_worktree_state，69 通過，其中沙箱唯讀一項為 SKIPPED。
- 修正前的失敗紀錄與驗收對應表在交接單 `handoff/D-249-swe-20262371.md`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #766 262893ba4724065deddecab9ad6a9b3b7b77f097（pr_merge.py）
