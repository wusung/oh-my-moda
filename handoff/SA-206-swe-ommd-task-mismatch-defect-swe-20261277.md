**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**From:** lead（wD:pT）
**To:** swe-20261277
**Assignee:** swe-20261277
**Background:** backlog Pending 高優先缺陷（行 17）。swe-ommd agent session 檔顯示 task=SA-206-swe-ommd 但 cwd 指向 SA-206 worktree，使用者透過 OMMD-WATCH 回報請求的任務是 SA-060 或 SA-204（task mismatch）。這違反預期（swe-ommd 應處理指派的任務），agent 可能混亂或任務派發機制失效。需修復使 agent session 與 cwd/worktree 對應正確的 Task ID。
**Scope:** 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277/oh-my-moda 修復 swe-ommd 任務不匹配缺陷（session 檔案／task 誤配邏輯），確保 agent session task 與 cwd/worktree 一致。
**Acceptance Criteria:** 程式碼已修改並 commit（訊息含 Task ID）；以 task_pr.py open <TaskID> 開 task PR，寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md；不在本機編譯（build／test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277/oh-my-moda
**Steps:**
1. Bash：git -C /home/ubuntu/Workspace/oh-my-moda worktree list（確認 worktree 存在於 /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277，HEAD 為 main）
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277/oh-my-moda 下與 swe-ommd session/task 相關的程式碼（主責：session 解析與 cwd/worktree 對應）
3. Edit /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277/oh-my-moda/<相關檔>：修正 task 與 cwd/worktree 對應邏輯（old_string 從步驟 2 Read 輸出逐字複製）
4. Bash：git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277 commit -m "SA-206-swe-ommd-task-mismatch-defect: 修復 swe-ommd session task 與 cwd 不匹配缺陷" -- <改過的檔案…>，貼真實輸出
5. Bash：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect --title "SA-206-swe-ommd-task-mismatch-defect: 修復 swe-ommd session task 與 cwd 不匹配" --body-file -（stdin 餵 PR 說明；推分支、開 task PR、寫 PR 紀錄 handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md），貼真實輸出
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出；程式碼一律用自己 worktree 的絕對路徑；交接單絕對路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-swe-20261277.md
