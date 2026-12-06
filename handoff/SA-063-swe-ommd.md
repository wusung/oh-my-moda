**Task ID:** SA-063
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-063 `claude plugin`（別名 `claude plugins`）子命令提供完整的外掛（plugin）生命週期管理：安裝、更新、移除、啟用／停用、列舉、驗證、設定、建立 scaffold、市場（marketplace）管理，以及外掛自帶的測試與評估（eval）執行。與 `--plugin-dir`／`--plugin-url`（單次會話載入，見 REQ-044-plugin-dir、REQ-045-plugin-url）不同，`plugin` 子命令管理的是**持久安裝**的外掛。
**Acceptance Criteria:** 參考 REQ-063 檔案內容（oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md）逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-ommd/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md
2. Edit 檔案：依 REQ-063 實作功能（主要涉及相關程式碼）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-063:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。
