**Task ID:** D-235
**PR:** #752 https://github.com/wusung/oh-my-moda/pull/752
**分支：** D-235-swe-20262357
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-235-swe-20262357
**Head：** 9fc94a522f4815997b60d13a02fae3979bb71294
**標題：** D-235: worktree 狀態移到使用者層並在使用前驗證
**開立：** task_pr.py 2026-12-24 06:27:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
worktree 的進出狀態原本存在 repo 內，使用前不驗證。repo 可以自帶狀態，使寫入隔離失效，或讓 `ExitWorktree` 切換到別處並移除別的 worktree；兩個會話也會互相覆寫。這個 PR 把狀態移到使用者層，並在每次使用前驗證（REQ-189 FR-189-17～20、AC-189-17～23）。

**改動**
- 狀態由行程持有，存到 `~/.local/state/ommd/worktrees/<會話 id>.json`，只供恢復會話使用。repo 內的舊檔不讀也不改。
- 寫入隔離與 `ExitWorktree` 共用同一個驗證：同一個庫，而且是 `git worktree list` 登記的 linked worktree。隔離先看目前目錄，狀態只能增加限制。
- 寫入目標以連結最終指向的位置判斷。懸空連結不再繞過隔離；連結循環、沒有權限或取不到 worktree 清單時拒絕寫入目前 worktree 以外的位置。
- 沙箱內不能改寫狀態檔目錄。
- 每次寫入的 git 呼叫從 3～5 次降為 1～2 次。

**行為變更**
- 以 `path` 進入的 worktree，離開時保留，不再移除。
- `path` 必須是登記的 linked worktree；子目錄、主工作樹與其他 repo 會被拒絕。
- 全新的會話不能離開先前會話的 worktree。升級前進入而尚未離開的，要用 `git worktree remove` 自行移除。

**不在範圍內**：Bash 以相對路徑或 `cd` 寫入其他 worktree 仍不會被擋，已寫進使用說明。worktree 隔離不是安全邊界。

**測試**
- 新增 28 個整合測試，對未修正的執行檔有 22 個失敗，修正後全部通過。
- 合併 main 後，整個 workspace 3915 passed、0 failed、9 ignored（未含 doctest）；`cargo check --workspace --tests` 與 module lint 通過。
- `d228`、`d149`、`d163`、`d180` 的部分期待值依上述行為變更修改，逐項依據列在交接單。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #752 d876679b6673ba729bd9b94b20d8842c81f2b7c1（pr_merge.py）
