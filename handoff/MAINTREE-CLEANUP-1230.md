**Task ID:** MAINTREE-CLEANUP-1230
**From:** coordinator（使用者 2026-12-06：「通知他們處理」）
**To:** sa、platform、swe-1081、swe-1082、swe-ommd 監控 pane（各做自己那一項）
**Background:** 主 working tree（/home/ubuntu/Workspace/oh-my-moda）有以下未提交檔案，依對話紀錄判定各自的產生者。只處理自己那一項，不要動別人的檔案。主 tree commit 一律 `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<msg>" -- <檔案>`（新檔先 `git add <該檔>`；git-guard 會擋未指定路徑的 commit）。
**Steps:**
- **sa（wD:p18）**：`oh-my-moda/docs/requirements/sa/REQ-205-remote-development.md` 未 commit。確認內容完成後 `git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/requirements/sa/REQ-205-remote-development.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA: REQ-205 remote development" -- oh-my-moda/docs/requirements/sa/REQ-205-remote-development.md`，貼 `git log -1 --oneline`；未完成就在回覆說明，不 commit。
- **platform（wD:pZ）**：`docs/qa/SA-200.md`、`docs/test-reports/SA-200.md` 寫在主 tree，未進批次分支。依 AGENTS.md Git Worktree §4，測試報告與 QA 應 commit 到批次分支再 ff 合入 develop。請判斷 SA-200 屬於哪一輪批次：該批次仍在進行 → 移到該批次 worktree commit；已結束 → 在下一輪批次一併處理。處理後刪掉主 tree 的這兩個檔（`rm <檔案>`，不要用 git restore／checkout 目錄）。手上的批次 1106 優先，做完再處理。
- **swe-1081（wD:pDJ）**：`handoff/INTEGRATE-a41b55d-merge-platform.md.backup` 是你改合併單前留的備份，確認不再需要後 `rm /home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-a41b55d-merge-platform.md.backup`，貼 `ls` 結果。
- **swe-1082（wD:pDV）**：主 tree 根目錄 `test_ac1.rs` 是你驗收時留下的測試片段，不屬於任何 crate。`rm /home/ubuntu/Workspace/oh-my-moda/test_ac1.rs`，貼 `ls` 結果。
- **swe-ommd 監控 pane**：`.gitignore` 多一行 `.monitor_job_id`（你的排程暫存檔）。`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "gitignore: .monitor_job_id" -- .gitignore`，貼 `git log -1 --oneline`。
**Notes:** 不要載入任何 skill；不送 coordinator（推進器以 git status 核對）。
