# SA-083-swe-ommd 試跑交接單

**Task ID:** SA-083
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，SA-083，Pending，Medium，lead (flow line)）
**REQ:** docs/requirements/sa/REQ-063-plugin-command.md
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-ommd/oh-my-moda
**Branch:** SA-083-swe-ommd (from main)
**派工原因:** OMMD-WATCH 閒置處理（SA-081 Fork session/resume 試跑閒置 ≥10 分鐘，deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）
**派工時間:** 2026-12-16 23:02
**原任務:** SA-081（Fork session/resume，試跑完成，閒置）

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 驗收條件（參考 REQ-063）
- AC-063-01：執行 `ommd plugin list`，退出碼 0，輸出包含已安裝外掛清單（空清單亦須正常輸出而非報錯）。
- AC-063-02：執行 `ommd plugin install <測試用 marketplace 外掛>` 成功後，`ommd plugin list` 顯示該外掛為 enabled；執行 `ommd plugin disable <name>` 後狀態變為 disabled；`enable` 後復原。
- AC-063-03：對一個含語法錯誤的 marketplace.json 執行 `ommd plugin validate <path>`，輸出錯誤位置並以非零退出碼結束。
- AC-063-04：執行 `ommd plugin init my-test-plugin` 後，目錄 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest，下次啟動可被識別。
- AC-063-05：`ommd plugin uninstall <name>` 完成後，`ommd plugin list` 不再列出該外掛，且其 skills 不再被載入。