**Task ID:** SA-219
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-215 ommd instance subcommand (instance；REQ-215)：ommd instance 子命令用於管理 Herdr agent 實例，包括列出、啟動、停止、重啟及查看日誌等操作。此功能使得使用者能透過 ommd CLI 直接控制 Herdr agent 實例，包括列出、啟動、停止、重啟及查看日誌等操作。（根據 REQ-215-instance.md）
**Acceptance Criteria:** 參考 REQ-215 檔案內容（oh-my-moda/docs/requirements/sa/REQ-215-instance.md）逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-219-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-219-swe-ommd/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-215-instance.md
2. Edit 檔案：依 REQ-215 實作功能（主要涉及相關程式碼）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-219-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-219:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。
