**Task ID:** SA-060-swe-ommd-regex-defect
**From:** lead（wD:pT）
**To:** SA-060-swe-ommd-regex-defect
**Assignee:** SA-060-swe-ommd-regex-defect
**Background:** backlog 行 113，SA-060-swe-ommd-regex-defect「ommd 內部 grep 命令正則表達式錯誤導致解析失敗：regex parse error: unclosed counted repetition for pattern 'Ultrareview {'」，Status=Pending，Priority=High，Work Stream=lead。2026-12-07 登錄。這是 ommd 內部 grep 與 Ultrareview（SA-060）相關的正則表達式缺陷，需修正 crates 中的 grep/正則處理程式碼，使 pattern 'Ultrareview {...}' 能正確解析。產品原則：對標 Claude Code，ommd 與 Claude Code 行為不一致時一律以 Claude Code 為目標。實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。
**Scope:** 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288/oh-my-moda 修正 ommd 內部 grep 命令正則表達式錯誤：(1) 定位產生 "unclosed counted repetition for pattern 'Ultrareview {'" 的 grep/正則建構程式碼；(2) 修正正則 pattern 轉義或建構方式，使大括號 counted repetition 與 literal '{' 能正確解析；(3) 確認與 SA-060 Ultrareview 功能的整合不回歸；(4) 不改變對外 CLI 行為，僅修正內部解析缺陷。
**Acceptance Criteria:** 程式碼已修改並 commit（訊息含 Task ID SA-060-swe-ommd-regex-defect）；以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060-swe-ommd-regex-defect --title "<摘要>" --body-file -` 開 task PR，寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-regex-defect-merge-platform.md；不在本機編譯（build／test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288/oh-my-moda
**Steps:**
1. Bash：git -C /home/ubuntu/Workspace/oh-my-moda worktree list（確認 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288 存在於 main，HEAD 與 main 一致）
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288/oh-my-moda/crates/ 中與 grep/正則表達式建構相關的檔案（old_string 從同一輪 Read 輸出逐字複製，不含行號）；用 rg 搜尋 "Ultrareview" 與 counted repetition 相關程式碼
3. Edit 相關 crates 檔案：修正正則 pattern 建構，使 'Ultrareview {...}' 能正確解析（old_string 從對應 Read 輸出逐字複製）
4. Bash：git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288/oh-my-moda commit -m "SA-060-swe-ommd-regex-defect: 修正 ommd 內部 grep 正則表達式錯誤（Ultrareview counted repetition 未閉合）" -- <改過的檔案…>，貼真實輸出
5. Bash：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060-swe-ommd-regex-defect --title "SA-060-swe-ommd-regex-defect: 修正 ommd 內部 grep 正則表達式錯誤" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md），貼真實輸出，最後一行應為 TASKPR OPEN
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出；程式碼一律用自己 worktree 的絕對路徑；交接單絕對路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-regex-defect-swe-20261288.md；不在本機編譯，build／test 由 GitHub Actions 判定；不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree；commit 訊息必含 Task ID SA-060-swe-ommd-regex-defect；Steps 每步寫「tool＋絕對路徑＋動作＋證據」。
