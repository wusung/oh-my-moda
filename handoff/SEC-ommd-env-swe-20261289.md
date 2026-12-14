**Task ID:** SEC-ommd-env
**From:** lead（wD:pT）
**To:** SEC-ommd-env
**Assignee:** SEC-ommd-env
**Background:** backlog 行 328，SEC-ommd-env「ommd 的 bash 工具與 hook 子程序繼承完整環境變數，導致 API 憑證可能洩漏；需在啟動時移除敏感變數並設定 session 目錄權限為 700」，Status=Pending，Priority=High，Work Stream=lead。2026-12-07 登錄（coordinator 2026-12-07 安全審查）。來源：coordinator 2026-12-07 安全審查。ommd-moda 以環境變數 OMMD_AUTH_TOKEN 把 litellm master key 交給 ommd；ommd 的 bash 工具與 hook 子程序都繼承完整環境，模型或任務程式碼執行 SHELL=/bin/bash。產品原則：對標 Claude Code，ommd 與 Claude Code 行為不一致時一律以 Claude Code 為目標。實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。憑證規則：不讀取、不印出、不傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*；程式碼、測試、log 不得含金鑰。
**Scope:** 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda 修正環境變數洩漏缺陷：(1) 在 ommd 啟動時移除敏感環境變數（特別是 OMMD_AUTH_TOKEN / master key 相關變數），避免 bash 工具與 hook 子程序繼承；(2) 設定 session 目錄權限為 700；(3) 確認模型或任務程式碼執行時不會將敏感變數傳遞給子行程；(4) 不改變對外 CLI 行為，僅修正安全邊界缺陷。
**Acceptance Criteria:** 程式碼已修改並 commit（訊息含 Task ID SEC-ommd-env）；以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SEC-ommd-env --title "<摘要>" --body-file -` 開 task PR，寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-merge-platform.md；不在本機編譯（build／test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda
**Steps:**
1. Bash：git -C /home/ubuntu/Workspace/oh-my-moda worktree list（確認 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289 存在於 main，HEAD 與 main 一致）
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda/crates/ 中與 bash 工具、hook 子程序、環境變數繼承相關的檔案（old_string 從同一輪 Read 輸出逐字複製，不含行號）；用 rg 搜尋 OMMD_AUTH_TOKEN、environ、inherit、session 目錄權限相關程式碼
3. Edit 相關 crates 檔案：在啟動時移除敏感環境變數、設定 session 目錄權限為 700（old_string 從對應 Read 輸出逐字複製）
4. Bash：git -C /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda commit -m "SEC-ommd-env: 修正 bash 工具與 hook 子程序環境變數洩漏，移除敏感變數並設定 session 目錄權限 700" -- <改過的檔案…>，貼真實輸出
5. Bash：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SEC-ommd-env --title "SEC-ommd-env: 修正 bash 工具與 hook 子程序環境變數洩漏" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 handoff/SEC-ommd-env-merge-platform.md），貼真實輸出，最後一行應為 TASKPR OPEN
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出；程式碼一律用自己 worktree 的絕對路徑；交接單絕對路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-swe-20261289.md；不在本機編譯，build／test 由 GitHub Actions 判定；不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree；commit 訊息必含 Task ID SEC-ommd-env；Steps 每步寫「tool＋絕對路徑＋動作＋證據」；程式碼、測試、log 不得含金鑰，不讀取/不印出/不傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
