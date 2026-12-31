**Task ID:** D-428
**PR:** #1169 https://github.com/wusung/oh-my-moda/pull/1169
**分支：** D-428-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-428-swe-20262775
**Head：** 0e66a068788fa7994e7bd6e350f1a9c4607e67e6
**標題：** 偽造的 .git 檔不能再存取別的專案的記憶
**開立：** task_pr.py 2027-01-01 06:44:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-428
**分支:** D-428-swe-20262775

修正安全問題：資料夾附帶偽造的 `.git` 檔時，可以讀取、寫入或刪除別的專案的自動記憶。

- **修正前：** `ommd` 只照 `.git` 檔的內容決定記憶屬於哪個專案。在解壓縮或複製來的資料夾裡執行，就可能用到別的專案的記憶。
- **現在：** 只有主 checkout 確實登記了這個 worktree，兩者才共用記憶。用 `git worktree add` 建立的 worktree 不受影響。

**行為變更：** bare repo 的 worktree、用 `--separate-git-dir` 建立的 repo，以及 submodule 底下的 linked worktree，改以自己的資料夾決定專案，不再共用記憶。原有記憶檔仍在舊位置，可用 `ommd memory --project` 讀取。

兩個既有單元測試的假 worktree 補上反向指標，成為合法結構；斷言沒有改。

Commit `41742db48`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1724 項通過（run 53019600187）
- oh-my-moda-cli `d428_`：4 項通過（run 53020301606）
- oh-my-moda-cli `sa178_`：8 項通過（run 53023596470）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
